//! Finding, stopping and launching Antigravity processes.
//!
//! Every process that may hold the signed-in credential has to exit before a
//! switch: the IDE, its helpers and language server, and the `agy` CLI. Any
//! of them could otherwise write the previous account back when it refreshes
//! its token.

use std::path::Path;
use std::time::{Duration, Instant};

use sysinfo::{Pid, Process, System};

use crate::antigravity::install::Install;
use crate::error::{Error, Result};
pub use crate::model::{ProcessKind, RelatedProcess};
use crate::process_path;

const GRACEFUL_TIMEOUT: Duration = Duration::from_secs(8);
const FORCE_TIMEOUT: Duration = Duration::from_secs(3);
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(15);
const POLL: Duration = Duration::from_millis(250);

fn classify(install: Option<&Install>, exe: &Path) -> Option<ProcessKind> {
    let file_name = exe.file_name()?.to_string_lossy().to_ascii_lowercase();
    if file_name == "agy" || file_name == "agy.exe" {
        return Some(ProcessKind::Cli);
    }
    let install = install?;
    if !process_path::within(&install.root, exe) {
        return None;
    }
    Some(if process_path::matches(&install.main_exe, exe) {
        ProcessKind::App
    } else if file_name.starts_with("language_server") {
        ProcessKind::LanguageServer
    } else {
        ProcessKind::Helper
    })
}

fn related(system: &System, install: Option<&Install>) -> Vec<(Pid, ProcessKind)> {
    system
        .processes()
        .iter()
        .filter_map(|(pid, process)| classify(install, process.exe()?).map(|kind| (*pid, kind)))
        .collect()
}

pub fn scan(system: &System, install: Option<&Install>) -> Vec<RelatedProcess> {
    related(system, install)
        .into_iter()
        .map(|(pid, kind)| RelatedProcess {
            pid: pid.as_u32(),
            kind,
        })
        .collect()
}

pub fn is_app_running(system: &System, install: Option<&Install>) -> bool {
    scan(system, install)
        .iter()
        .any(|p| p.kind == ProcessKind::App)
}

/// Asks the IDE and CLI to quit, then force-kills whatever is left.
pub async fn stop_all(install: Option<&Install>) -> Result<()> {
    let system = process_path::snapshot()?;
    for (pid, kind) in related(&system, install) {
        if matches!(kind, ProcessKind::App | ProcessKind::Cli)
            && let Some(process) = system.process(pid)
        {
            request_exit(process);
        }
    }
    let stopped = || Ok(scan(&process_path::snapshot()?, install).is_empty());
    if wait_until(GRACEFUL_TIMEOUT, stopped).await? {
        return Ok(());
    }
    let system = process_path::snapshot()?;
    let survivors = related(&system, install);
    log::warn!("force-killing {} Antigravity process(es)", survivors.len());
    for (pid, _) in &survivors {
        if let Some(process) = system.process(*pid) {
            process.kill();
        }
    }
    if wait_until(FORCE_TIMEOUT, stopped).await? {
        Ok(())
    } else {
        Err(Error::ProcessStuck(
            scan(&process_path::snapshot()?, install).len(),
        ))
    }
}

pub async fn launch(install: &Install) -> Result<()> {
    spawn_app(&install.root, &install.main_exe).map_err(|err| Error::Launch(err.to_string()))?;
    let running = wait_until(LAUNCH_TIMEOUT, || {
        Ok(is_app_running(&process_path::snapshot()?, Some(install)))
    })
    .await
    .map_err(|err| Error::Launch(err.to_string()))?;
    if running {
        Ok(())
    } else {
        Err(Error::Launch("Antigravity did not start in time".into()))
    }
}

async fn wait_until(
    timeout: Duration,
    mut done: impl FnMut() -> std::io::Result<bool>,
) -> std::io::Result<bool> {
    let deadline = Instant::now() + timeout;
    loop {
        if done()? {
            return Ok(true);
        }
        if Instant::now() >= deadline {
            return Ok(false);
        }
        tokio::time::sleep(POLL).await;
    }
}

#[cfg(unix)]
fn request_exit(process: &Process) {
    // SIGTERM lets Electron and the CLI shut down cleanly; an Apple Event
    // quit could block on dialogs and needs Automation permission.
    process.kill_with(sysinfo::Signal::Term);
}

#[cfg(windows)]
fn request_exit(process: &Process) {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;
    // Without /F, taskkill posts WM_CLOSE so the app can close its windows.
    let _ = std::process::Command::new("taskkill")
        .args(["/PID", &process.pid().as_u32().to_string(), "/T"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

#[cfg(target_os = "macos")]
fn spawn_app(root: &Path, _main_exe: &Path) -> std::io::Result<()> {
    let status = std::process::Command::new("/usr/bin/open")
        .arg(root)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("open exited with {status}")))
    }
}

#[cfg(windows)]
fn spawn_app(root: &Path, main_exe: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS};
    std::process::Command::new(main_exe)
        .current_dir(root)
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .spawn()
        .map(drop)
}

#[cfg(not(any(target_os = "macos", windows)))]
fn spawn_app(root: &Path, main_exe: &Path) -> std::io::Result<()> {
    std::process::Command::new(main_exe)
        .current_dir(root)
        .spawn()
        .map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};

    fn installation(root: PathBuf) -> Install {
        Install {
            main_exe: root.join("Antigravity.exe"),
            bin_dir: root.join("resources/bin"),
            root,
        }
    }

    #[tokio::test]
    async fn failed_process_scan_aborts_polling() {
        let error = wait_until(Duration::ZERO, || {
            Err(std::io::ErrorKind::PermissionDenied.into())
        })
        .await
        .unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::PermissionDenied);
    }

    #[test]
    fn classifies_only_processes_from_the_installed_directory_and_the_agy_cli() {
        let temp = tempfile::tempdir().unwrap();
        let actual = installation(temp.path().join("antigravity"));
        let discovered = installation(temp.path().join("Antigravity"));
        let server = actual.bin_dir.join("language_server.exe");
        let helper = actual.root.join("helper.exe");
        let sibling = installation(temp.path().join("Antigravity Preview"));
        fs::create_dir_all(&actual.bin_dir).unwrap();
        fs::create_dir(&sibling.root).unwrap();
        for exe in [&actual.main_exe, &server, &helper, &sibling.main_exe] {
            fs::write(exe, []).unwrap();
        }

        for (exe, kind) in [
            (&actual.main_exe, ProcessKind::App),
            (&server, ProcessKind::LanguageServer),
            (&helper, ProcessKind::Helper),
        ] {
            assert_eq!(classify(Some(&actual), exe), Some(kind));
            assert_eq!(
                classify(Some(&discovered), exe),
                cfg!(windows).then_some(kind)
            );
        }
        assert_eq!(classify(Some(&discovered), &sibling.main_exe), None);
        assert_eq!(classify(None, Path::new("AGY.EXE")), Some(ProcessKind::Cli));
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn scan_recognizes_a_live_executable_in_a_lowercase_installation() {
        use std::process::{Command, Stdio};

        let temp = tempfile::tempdir().unwrap();
        let actual = installation(temp.path().join("antigravity"));
        let discovered = installation(temp.path().join("Antigravity"));
        fs::create_dir(&actual.root).unwrap();
        let system_root = PathBuf::from(std::env::var_os("SystemRoot").unwrap());
        fs::copy(system_root.join("System32/ping.exe"), &actual.main_exe).unwrap();
        let mut child = Command::new(&actual.main_exe)
            .args(["-t", "127.0.0.1"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let found = wait_until(Duration::from_secs(5), || {
            Ok(scan(&process_path::snapshot()?, Some(&discovered))
                .iter()
                .any(|p| p.pid == child.id() && p.kind == ProcessKind::App))
        })
        .await;
        let _ = child.kill();
        child.wait().unwrap();
        assert!(
            found.unwrap(),
            "the running fixture should be classified as the main app"
        );
    }
}
