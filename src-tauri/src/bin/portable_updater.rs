// The helper runs unattended while the overlay restarts; a console-subsystem
// build would open a terminal window on every portable update.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::Duration,
};

const BRIDGES: [&str; 2] = ["claude-usage-bridge.exe", "antigravity-usage-bridge.exe"];

struct StagedUpdate<'a> {
    directory: &'a Path,
    staged_app: &'a Path,
    install_directory: &'a Path,
}

impl<'a> StagedUpdate<'a> {
    fn new(staged_app: &'a Path, current_app: &'a Path) -> io::Result<Self> {
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid portable staging directory",
            )
        };
        let directory = staged_app.parent().ok_or_else(invalid)?;
        let install_directory = current_app.parent().ok_or_else(invalid)?;
        let id = directory
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_prefix(".quota-maestro-update-"));
        if directory.parent() != Some(install_directory)
            || staged_app.file_name().and_then(|name| name.to_str())
                != Some("CodexUsageOverlay.exe")
            || !id
                .is_some_and(|id| id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit()))
        {
            return Err(invalid());
        }
        Ok(Self {
            directory,
            staged_app,
            install_directory,
        })
    }

    fn install_bridges(&self) {
        for bridge in BRIDGES {
            // A missing entry or a bridge in use leaves the old copy intact.
            let _ = fs::rename(
                self.directory.join(bridge),
                self.install_directory.join(bridge),
            );
        }
    }
}

impl Drop for StagedUpdate<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.staged_app);
        for bridge in BRIDGES {
            let _ = fs::remove_file(self.directory.join(bridge));
        }
        let _ = fs::remove_dir(self.directory);
    }
}

#[cfg(windows)]
fn wait_for_process(pid: u32) -> Result<(), Box<dyn Error>> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE,
    };

    let process = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid)? };
    unsafe {
        WaitForSingleObject(process, INFINITE);
        let _ = CloseHandle(process);
    }
    Ok(())
}

#[cfg(not(windows))]
fn wait_for_process(_pid: u32) -> Result<(), Box<dyn Error>> {
    Err("The portable updater helper is only supported on Windows".into())
}

fn restore_backup(current: &Path, backup: &Path, cause: &dyn std::fmt::Display) -> io::Result<()> {
    fs::rename(backup, current).map_err(|error| {
        io::Error::other(format!("{cause}; could not restore {backup:?}: {error}"))
    })
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let missing =
        || std::io::Error::new(std::io::ErrorKind::InvalidInput, "missing updater argument");
    let pid = args
        .next()
        .ok_or_else(missing)?
        .to_string_lossy()
        .parse::<u32>()?;
    let current = PathBuf::from(args.next().ok_or_else(missing)?);
    let staged = PathBuf::from(args.next().ok_or_else(missing)?);
    let helper_target = PathBuf::from(args.next().ok_or_else(missing)?);
    let (restart, staging) = match args.next().ok_or_else(missing)?.to_string_lossy().as_ref() {
        // Published clients pass these modes when running the new package's helper.
        "--restart" => (true, None),
        "--no-restart" => (false, None),
        "--restart-staged" => (true, Some(StagedUpdate::new(&staged, &current)?)),
        "--no-restart-staged" => (false, Some(StagedUpdate::new(&staged, &current)?)),
        _ => return Err("invalid updater restart mode".into()),
    };
    let restart_args: Vec<_> = args.collect();
    wait_for_process(pid)?;
    install_update(
        &current,
        &staged,
        &helper_target,
        restart.then_some(&restart_args),
        staging.as_ref(),
    )
}

fn install_update(
    current: &Path,
    staged: &Path,
    helper_target: &Path,
    restart_args: Option<&[std::ffi::OsString]>,
    staging: Option<&StagedUpdate<'_>>,
) -> Result<(), Box<dyn Error>> {
    let backup = current.with_extension("exe.previous");
    fs::rename(current, &backup)?;
    if let Err(error) = fs::rename(staged, current) {
        restore_backup(current, &backup, &error)?;
        return Err(error.into());
    }

    if let Some(restart_args) = restart_args {
        let mut updated_app = match Command::new(current).args(restart_args).spawn() {
            Ok(child) => child,
            Err(error) => {
                restore_backup(current, &backup, &error)?;
                return Err(error.into());
            }
        };

        for _ in 0..30 {
            if let Some(status) = updated_app.try_wait()? {
                if !status.success() {
                    let error = format!("Updated application exited with {status}");
                    restore_backup(current, &backup, &error)?;
                    let _ = Command::new(current).args(restart_args).spawn();
                    return Err(error.into());
                }
                break;
            }
            thread::sleep(Duration::from_secs(1));
        }
    }

    // Leave both old bridges available throughout restart and any rollback.
    if let Some(staging) = staging {
        staging.install_bridges();
    }

    let _ = fs::copy(env::current_exe()?, helper_target);
    let _ = fs::remove_file(backup);
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Portable update failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> (Self, PathBuf, PathBuf) {
            let id = uuid::Uuid::new_v4().simple().to_string();
            let root = env::temp_dir().join(format!("portable-updater-test-{id}"));
            let staging = root.join(format!(".quota-maestro-update-{id}"));
            fs::create_dir_all(&staging).unwrap();
            let current = root.join("CustomOverlay.exe");
            let staged = staging.join("CodexUsageOverlay.exe");
            fs::write(&current, b"old executable").unwrap();
            for bridge in BRIDGES {
                fs::write(root.join(bridge), b"old bridge").unwrap();
                fs::write(staging.join(bridge), b"new bridge").unwrap();
            }
            (Self(root), current, staged)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn commits_available_bridges_after_replacing_the_app_without_restart() {
        let (fixture, current, staged) = Fixture::new();
        let staging = StagedUpdate::new(&staged, &current).unwrap();
        fs::write(&staged, b"new executable").unwrap();
        fs::remove_file(staging.directory.join(BRIDGES[1])).unwrap();
        let helper = fixture.0.join("CodexUsageUpdater.exe");

        install_update(&current, &staged, &helper, None, Some(&staging)).unwrap();
        drop(staging);

        assert_eq!(fs::read(&current).unwrap(), b"new executable");
        assert_eq!(fs::read(fixture.0.join(BRIDGES[0])).unwrap(), b"new bridge");
        assert_eq!(fs::read(fixture.0.join(BRIDGES[1])).unwrap(), b"old bridge");
        assert!(helper.is_file());
        assert!(!current.with_extension("exe.previous").exists());
        assert!(!staged.parent().unwrap().exists());
    }

    #[test]
    fn keeps_both_bridges_and_restores_the_app_after_a_failed_restart() {
        let (fixture, current, staged) = Fixture::new();
        let staging = StagedUpdate::new(&staged, &current).unwrap();
        let cmd = PathBuf::from(env::var_os("SystemRoot").unwrap()).join("System32/cmd.exe");
        fs::copy(cmd, &staged).unwrap();
        let helper = fixture.0.join("CodexUsageUpdater.exe");
        fs::write(&helper, b"old updater").unwrap();
        let args = ["/D".into(), "/C".into(), "exit 59".into()];

        let error =
            install_update(&current, &staged, &helper, Some(&args), Some(&staging)).unwrap_err();
        drop(staging);

        assert!(
            error.to_string().contains("Updated application exited"),
            "{error}"
        );
        assert_eq!(fs::read(&current).unwrap(), b"old executable");
        for bridge in BRIDGES {
            assert_eq!(fs::read(fixture.0.join(bridge)).unwrap(), b"old bridge");
        }
        assert_eq!(fs::read(helper).unwrap(), b"old updater");
        assert!(!current.with_extension("exe.previous").exists());
        assert!(!staged.parent().unwrap().exists());
    }
}
