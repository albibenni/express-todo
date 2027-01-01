use anyhow::{Context, Result};
use fs2::FileExt;
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    os::unix::{
        fs::{OpenOptionsExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

pub enum Instance {
    Primary(Primary),
    Secondary,
}
pub struct Primary {
    pub listener: UnixListener,
    _lock: File,
    socket: PathBuf,
}
impl Drop for Primary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.socket);
    }
}

/// Send an outside-click dismissal without launching a new dialog or creating files.
pub fn dismiss(directory: &Path) -> Result<bool> {
    match UnixStream::connect(directory.join("dialog.sock")) {
        Ok(mut stream) => {
            stream.set_write_timeout(Some(Duration::from_millis(200)))?;
            stream.write_all(b"D")?;
            Ok(true)
        }
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
            ) =>
        {
            Ok(false)
        }
        Err(error) => Err(error).context("Cannot contact the existing Express Todo dialog."),
    }
}

pub fn acquire(directory: &Path) -> Result<Instance> {
    fs::create_dir_all(directory).context("Cannot create the application runtime directory.")?;
    anyhow::ensure!(
        !fs::symlink_metadata(directory)?.file_type().is_symlink(),
        "The runtime directory must not be a symlink."
    );
    fs::set_permissions(directory, fs::Permissions::from_mode(0o700))?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(directory.join("instance.lock"))?;
    let socket = directory.join("dialog.sock");
    match lock.try_lock_exclusive() {
        Ok(()) => {
            match fs::remove_file(&socket) {
                Ok(()) => (),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                Err(error) => return Err(error.into()),
            }
            let listener =
                UnixListener::bind(&socket).context("Cannot create the dialog toggle socket.")?;
            fs::set_permissions(&socket, fs::Permissions::from_mode(0o600))?;
            Ok(Instance::Primary(Primary {
                listener,
                _lock: lock,
                socket,
            }))
        }
        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
            let deadline = Instant::now() + Duration::from_millis(500);
            loop {
                match UnixStream::connect(&socket) {
                    Ok(mut stream) => {
                        stream.set_write_timeout(Some(Duration::from_millis(200)))?;
                        stream.write_all(b"T")?;
                        return Ok(Instance::Secondary);
                    }
                    Err(_) if Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(10))
                    }
                    Err(_) => {
                        anyhow::bail!("Express Todo is still starting. Try the shortcut again.")
                    }
                }
            }
        }
        Err(error) => Err(error).context("Cannot lock the application runtime directory."),
    }
}
