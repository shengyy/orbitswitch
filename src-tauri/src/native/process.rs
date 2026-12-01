//! Process changes are called only by confirmed account/process commands.
use super::install::Install;
use crate::{
    error::{Error, Result},
    model::{ProcessKind, RelatedProcess},
    process_path,
    provider::Provider,
};
use std::path::Path;
use std::time::{Duration, Instant};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
fn system() -> System {
    let mut s = System::new();
    s.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet),
    );
    s
}
fn is_main(install: &Install, exe: &Path) -> bool {
    install
        .executable
        .as_ref()
        .is_some_and(|main| process_path::matches(main, exe))
}
fn kind(_provider: Provider, install: &Install, exe: &Path) -> Option<ProcessKind> {
    if is_main(install, exe) {
        return Some(ProcessKind::App);
    }
    if install
        .app
        .as_ref()
        .is_some_and(|root| process_path::within(root, exe))
    {
        return Some(ProcessKind::Helper);
    }
    if install.cli.as_ref().is_some_and(|cli| cli.matches_exe(exe)) {
        return Some(ProcessKind::Cli);
    }
    None
}
pub fn scan(provider: Provider, install: &Install) -> Vec<RelatedProcess> {
    system()
        .processes()
        .iter()
        .filter_map(|(pid, p)| {
            kind(provider, install, p.exe()?).map(|kind| RelatedProcess {
                pid: pid.as_u32(),
                kind,
            })
        })
        .collect()
}
pub fn is_running(provider: Provider, install: &Install) -> bool {
    !scan(provider, install).is_empty()
}
pub async fn stop(provider: Provider, install: &Install) -> Result<()> {
    let s = system();
    for p in s.processes().values().filter(|p| {
        p.exe()
            .is_some_and(|e| kind(provider, install, e).is_some())
    }) {
        #[cfg(unix)]
        {
            p.kill_with(sysinfo::Signal::Term);
        }
        #[cfg(windows)]
        {
            let _ = std::process::Command::new("taskkill")
                .args(["/PID", &p.pid().as_u32().to_string(), "/T"])
                .status();
        }
    }
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        if scan(provider, install).is_empty() {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    // Do not force-kill a coding agent whose work may not be saved.
    Err(Error::ProcessStuck(scan(provider, install).len()))
}
pub async fn launch(install: &Install) -> Result<()> {
    let Some(app) = &install.app else {
        return Ok(());
    };
    #[cfg(target_os = "macos")]
    {
        let status = tokio::process::Command::new("/usr/bin/open")
            .arg(app)
            .status()
            .await
            .map_err(|_| Error::Launch("could not open the client".into()))?;
        if !status.success() {
            return Err(Error::Launch(
                "the system rejected opening the client".into(),
            ));
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        tokio::process::Command::new(install.executable.as_ref().unwrap_or(app))
            .spawn()
            .map_err(|_| Error::Launch("could not open the client".into()))?;
    }
    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        if system()
            .processes()
            .values()
            .any(|p| p.exe().is_some_and(|exe| is_main(install, exe)))
        {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    Err(Error::Launch("the main process did not appear".into()))
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::native::install::Cli;
    use std::fs;

    #[test]
    fn matches_desktop_helpers_and_canonical_cli_paths_on_windows() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("claude");
        fs::create_dir(&root).unwrap();
        let app = root.join("CLAUDE.EXE");
        let helper = root.join("helper.exe");
        let cli = temp.path().join("claude-cli.exe");
        for exe in [&app, &helper, &cli] {
            fs::write(exe, []).unwrap();
        }
        let discovered = temp.path().join("Claude");
        let install = Install {
            executable: Some(discovered.join("Claude.exe")),
            app: Some(discovered),
            cli: Some(Cli {
                program: temp.path().join("shim.exe"),
                canonical: cli.canonicalize().unwrap(),
                path_env: Default::default(),
            }),
        };
        assert!(is_main(&install, &app));
        assert_eq!(
            kind(Provider::Claude, &install, &helper),
            Some(ProcessKind::Helper)
        );
        assert_eq!(
            kind(Provider::Claude, &install, &cli),
            Some(ProcessKind::Cli)
        );
    }
}
