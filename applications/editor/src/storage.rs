use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

pub fn load_utf8(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

pub fn save_atomic(path: &Path, contents: &str) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "file name is not valid UTF-8")
        })?;
    let existing_permissions = fs::metadata(path)
        .ok()
        .map(|metadata| metadata.permissions());

    let mut temporary = None;
    for attempt in 0..100u8 {
        let candidate = parent.join(format!(
            ".{file_name}.outpost-{}-{attempt}.tmp",
            std::process::id()
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => {
                temporary = Some((candidate, file));
                break;
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    let (temporary_path, mut file) = temporary.ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not allocate an atomic-save file",
        )
    })?;

    let result = (|| {
        if let Some(permissions) = existing_permissions {
            file.set_permissions(permissions)?;
        }
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary_path, path)?;
        if let Ok(directory) = fs::File::open(parent) {
            directory.sync_all()?;
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary_path);
    }
    result
}

pub fn resolve_working_path(requested: &Path, working_directory: &Path) -> PathBuf {
    if requested.is_absolute() {
        return requested.to_path_buf();
    }
    working_directory.join(requested)
}

pub fn starting_directory(current: Option<&Path>, home: &Path) -> PathBuf {
    current
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(home)
        .to_path_buf()
}

pub fn config_path() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .map(|root| root.join("outpost/editor.conf"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(1);

    fn test_directory() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "outpost-editor-storage-{}-{}",
            std::process::id(),
            NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        path
    }

    #[test]
    fn atomic_save_replaces_complete_utf8_content() {
        let directory = test_directory();
        let path = directory.join("notes.md");
        fs::write(&path, "old").unwrap();
        save_atomic(&path, "**new** ✓").unwrap();
        assert_eq!(load_utf8(&path).unwrap(), "**new** ✓");
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn failed_save_does_not_replace_existing_document() {
        let directory = test_directory();
        let path = directory.join("notes.md");
        fs::write(&path, "original").unwrap();
        let missing = directory.join("missing/notes.md");
        assert!(save_atomic(&missing, "replacement").is_err());
        assert_eq!(load_utf8(&path).unwrap(), "original");
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn relative_command_paths_use_the_starting_directory() {
        let working_directory = Path::new("/home/outpost/foobar");
        assert_eq!(
            resolve_working_path(Path::new("testfile"), working_directory),
            PathBuf::from("/home/outpost/foobar/testfile")
        );
        assert_eq!(
            resolve_working_path(Path::new("/tmp/absolute.md"), working_directory),
            PathBuf::from("/tmp/absolute.md")
        );
    }

    #[test]
    fn captures_the_current_directory_and_only_falls_back_when_missing() {
        let home = Path::new("/home/outpost");
        assert_eq!(
            starting_directory(Some(Path::new("/home/outpost/foobar")), home),
            PathBuf::from("/home/outpost/foobar")
        );
        assert_eq!(
            starting_directory(Some(Path::new("/")), home),
            Path::new("/")
        );
        assert_eq!(starting_directory(None, home), home);
    }
}
