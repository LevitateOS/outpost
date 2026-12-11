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

pub fn resolve_write_path(requested: &Path, document: Option<&Path>, home: &Path) -> PathBuf {
    if requested.is_absolute() {
        return requested.to_path_buf();
    }
    document
        .and_then(Path::parent)
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(home)
        .join(requested)
}

pub fn resolve_open_path(requested: &Path, home: &Path) -> PathBuf {
    if requested.is_absolute() {
        requested.to_path_buf()
    } else {
        home.join(requested)
    }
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
    fn relative_command_paths_use_document_directory_or_home() {
        let home = Path::new("/home/outpost");
        assert_eq!(
            resolve_write_path(Path::new("testfile"), None, home),
            PathBuf::from("/home/outpost/testfile")
        );
        assert_eq!(
            resolve_write_path(
                Path::new("renamed.md"),
                Some(Path::new("/home/outpost/notes/original.md")),
                home,
            ),
            PathBuf::from("/home/outpost/notes/renamed.md")
        );
        assert_eq!(
            resolve_write_path(Path::new("/tmp/absolute.md"), None, home),
            PathBuf::from("/tmp/absolute.md")
        );
    }

    #[test]
    fn relative_open_paths_stay_in_home() {
        let home = Path::new("/home/outpost");
        assert_eq!(
            resolve_open_path(Path::new("testfile"), home),
            PathBuf::from("/home/outpost/testfile")
        );
        assert_eq!(
            resolve_open_path(Path::new("/tmp/absolute.md"), home),
            PathBuf::from("/tmp/absolute.md")
        );
    }
}
