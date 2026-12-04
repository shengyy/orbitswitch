//! SMAppService recognizes the login item across updates by its code identifier.
//! The macOS bundle must be ad-hoc signed with the stable bundle ID.

use auto_launch::{AutoLaunch, AutoLaunchBuilder};

use crate::error::{Error, Result};

fn launcher() -> Result<AutoLaunch> {
    let mut builder = AutoLaunchBuilder::new();
    #[cfg(target_os = "macos")]
    builder.set_macos_launch_mode(auto_launch::MacOSLaunchMode::SMAppService);
    #[cfg(not(target_os = "macos"))]
    {
        let exe = std::env::current_exe()?;
        builder
            .set_app_name("OrbitSwitch")
            .set_app_path(&exe.to_string_lossy())
            .set_args(&[crate::shell::BACKGROUND_ARG]);
    }
    builder
        .build()
        .map_err(|err| Error::Invalid(err.to_string()))
}

pub fn is_enabled() -> Result<bool> {
    launcher()?
        .is_enabled()
        .map_err(|err| Error::Invalid(err.to_string()))
}

pub fn set_enabled(enabled: bool) -> Result<()> {
    let launcher = launcher()?;
    let result = if enabled {
        launcher.enable()
    } else {
        launcher.disable()
    };
    result.map_err(|err| Error::Invalid(err.to_string()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn macos_bundles_keep_the_login_item_signing_identity() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(config["bundle"]["macOS"]["signingIdentity"], "-");
    }
}
