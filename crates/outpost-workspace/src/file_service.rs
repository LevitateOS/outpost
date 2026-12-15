use std::{
    collections::{HashSet, VecDeque},
    env, fs, io,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Component, Path, PathBuf},
    process::Command,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use outpost_platform::FolderShare;

pub const MAX_DIRECTORY_ENTRIES: usize = 256;
pub const MAX_SEARCH_RESULTS: usize = 96;
pub const MAX_SEARCH_VISITS: usize = 20_000;
pub const MAX_SEARCH_DEPTH: usize = 8;
pub const MAX_QUERY_DURATION: Duration = Duration::from_millis(750);
pub const MAX_RESPONSE_BYTES: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FileQueryKind {
    Locations,
    List,
    Search,
    Copy,
    Move,
    BookmarkAdd,
    BookmarkRemove,
    Trash,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileQuery {
    pub kind: FileQueryKind,
    pub value: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryKind {
    Directory,
    File,
    Symlink,
    Other,
}

impl EntryKind {
    const fn label(self) -> &'static str {
        match self {
            Self::Directory => "directory",
            Self::File => "file",
            Self::Symlink => "symlink",
            Self::Other => "other",
        }
    }
}

impl FileQueryKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Locations => "locations",
            Self::List => "list",
            Self::Search => "search",
            Self::Copy => "copy",
            Self::Move => "move",
            Self::BookmarkAdd => "bookmark-add",
            Self::BookmarkRemove => "bookmark-remove",
            Self::Trash => "trash",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "locations" => Some(Self::Locations),
            "list" => Some(Self::List),
            "search" => Some(Self::Search),
            "copy" => Some(Self::Copy),
            "move" => Some(Self::Move),
            "bookmark-add" => Some(Self::BookmarkAdd),
            "bookmark-remove" => Some(Self::BookmarkRemove),
            "trash" => Some(Self::Trash),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileEntry {
    pub kind: EntryKind,
    pub path: PathBuf,
    pub name: Vec<u8>,
    pub size: u64,
    pub modified_seconds: u64,
    pub accessed_seconds: u64,
    pub mode: u32,
    pub content_type: String,
}

#[derive(Clone, Debug)]
pub struct FileScope {
    home: PathBuf,
    browse_roots: Vec<PathBuf>,
    roots: Vec<(String, PathBuf)>,
}

impl FileScope {
    pub fn from_environment(shares: &[FolderShare]) -> io::Result<Self> {
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME is not set"))?;
        let mut scope = Self::new(home, shares)?;
        scope.browse_roots.insert(0, PathBuf::from("/"));
        fs::create_dir_all(scope.home.join("Downloads"))?;
        fs::create_dir_all(scope.home.join(".local/share/Trash/files"))?;
        fs::create_dir_all(scope.home.join(".local/share/Trash/info"))?;
        Ok(scope)
    }

    pub fn new(home: PathBuf, shares: &[FolderShare]) -> io::Result<Self> {
        let home = canonical_directory(&home)?;
        let mut roots = vec![("Home".to_owned(), home.clone())];
        for share in shares {
            let path = canonical_directory(share.workspace_path())?;
            if roots.iter().any(|(_, root)| root == &path) {
                continue;
            }
            let label = path
                .file_name()
                .filter(|name| !name.is_empty())
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Shared".to_owned());
            roots.push((label, path));
        }
        let browse_roots = vec![home.clone()];
        Ok(Self {
            home,
            browse_roots,
            roots,
        })
    }

    pub fn locations(&self) -> Vec<(String, PathBuf, bool, bool)> {
        let home_label = env::var("USER").unwrap_or_else(|_| "Home".to_owned());
        let mut locations = vec![(home_label, self.home.clone(), false, true)];
        if self.browse_roots.iter().any(|root| root == Path::new("/")) {
            locations.push(("Computer".to_owned(), PathBuf::from("/"), false, true));
        }
        let documents = self.home.join("Documents");
        if documents.is_dir() {
            locations.push(("Documents".to_owned(), documents, false, true));
        }
        // Downloads is a stable desktop place even before the directory has
        // received its first file. Do not make the rail link appear/disappear
        // based on incidental directory creation.
        locations.push((
            "Downloads".to_owned(),
            self.home.join("Downloads"),
            false,
            true,
        ));
        let projects = self.home.join("Projects");
        if projects.is_dir() {
            locations.push(("Projects".to_owned(), projects, false, true));
        }
        locations.push((
            "Trash".to_owned(),
            self.home.join(".local/share/Trash/files"),
            false,
            true,
        ));
        locations.extend(
            self.roots
                .iter()
                .skip(1)
                .cloned()
                .map(|(label, path)| (label, path, false, true)),
        );
        locations.extend(self.bookmarks().into_iter().map(|path| {
            let label = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .filter(|name| !name.is_empty())
                .unwrap_or_else(|| path.to_string_lossy().into_owned());
            let directory = path.is_dir();
            (label, path, true, directory)
        }));
        locations
    }

    fn bookmark_file(&self) -> PathBuf {
        self.home.join(".config/outpost/file-bookmarks-v1")
    }

    fn bookmarks(&self) -> Vec<PathBuf> {
        fs::read(self.bookmark_file())
            .ok()
            .map(|contents| {
                contents
                    .split(|byte| *byte == b'\n')
                    .filter(|line| !line.is_empty())
                    .filter_map(|line| std::str::from_utf8(line).ok())
                    .filter_map(|line| decode_hex(line, 4096))
                    .map(|path| PathBuf::from(std::ffi::OsString::from_vec(path)))
                    .filter(|path| self.authorize(path).is_ok())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn write_bookmarks(&self, bookmarks: &[PathBuf]) -> io::Result<()> {
        let file = self.bookmark_file();
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut contents = Vec::new();
        for path in bookmarks {
            contents.extend_from_slice(encode_hex(path.as_os_str().as_bytes()).as_bytes());
            contents.push(b'\n');
        }
        fs::write(file, contents)
    }

    pub fn add_bookmark(&self, requested: &Path) -> io::Result<()> {
        let path = self.authorize(requested)?;
        let mut bookmarks = self.bookmarks();
        if !bookmarks.contains(&path) {
            bookmarks.push(path);
        }
        self.write_bookmarks(&bookmarks)
    }

    pub fn remove_bookmark(&self, requested: &Path) -> io::Result<()> {
        let path = self.authorize(requested)?;
        let mut bookmarks = self.bookmarks();
        bookmarks.retain(|bookmark| bookmark != &path);
        self.write_bookmarks(&bookmarks)
    }

    pub fn move_into(&self, source: &Path, destination: &Path) -> io::Result<()> {
        let source = self.authorize(source)?;
        let destination = self.authorize(destination)?;
        if !destination.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the move destination is not a directory",
            ));
        }
        let name = source.file_name().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "the source cannot be moved")
        })?;
        let target = destination.join(name);
        if target.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "an item with that name already exists",
            ));
        }
        match fs::rename(&source, &target) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::CrossesDevices => {
                if let Err(copy_error) = copy_path(&source, &target) {
                    let _ = remove_path(&target);
                    return Err(copy_error);
                }
                remove_path(&source)
            }
            Err(error) => Err(error),
        }
    }

    pub fn copy_into(&self, source: &Path, destination: &Path) -> io::Result<()> {
        let source = self.authorize(source)?;
        let destination = self.authorize(destination)?;
        if !destination.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the copy destination is not a directory",
            ));
        }
        let name = source.file_name().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "the source cannot be copied")
        })?;
        let target = destination.join(name);
        if target.exists() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "an item with that name already exists",
            ));
        }
        copy_path(&source, &target)
    }

    pub fn trash(&self, requested: &Path) -> io::Result<()> {
        let path = self.authorize(requested)?;
        let status = Command::new("gio").arg("trash").arg(&path).status()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other("the item could not be moved to Trash"))
        }
    }

    pub fn authorize(&self, requested: &Path) -> io::Result<PathBuf> {
        if !requested.is_absolute()
            || requested
                .components()
                .any(|component| matches!(component, Component::ParentDir))
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the path is outside the Workspace file scope",
            ));
        }
        let canonical = fs::canonicalize(requested)?;
        if self
            .browse_roots
            .iter()
            .any(|root| canonical == *root || canonical.starts_with(root))
        {
            Ok(canonical)
        } else {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "the path is outside the Workspace file scope",
            ))
        }
    }

    pub fn list(&self, requested: &Path) -> io::Result<Vec<FileEntry>> {
        let directory = self.authorize(requested)?;
        if !directory.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the requested path is not a directory",
            ));
        }
        let mut entries = Vec::new();
        for entry in fs::read_dir(directory)?.take(MAX_DIRECTORY_ENTRIES + 1) {
            if entries.len() == MAX_DIRECTORY_ENTRIES {
                break;
            }
            let entry = entry?;
            if entry.file_name().as_bytes().starts_with(b".") {
                continue;
            }
            entries.push(file_entry(entry.path())?);
        }
        sort_entries(&mut entries);
        enrich_content_types(&mut entries);
        Ok(entries)
    }

    pub fn search(&self, query: &[u8]) -> io::Result<Vec<FileEntry>> {
        let query = ascii_lowercase(query);
        if query.is_empty() {
            return Ok(Vec::new());
        }
        let deadline = Instant::now() + MAX_QUERY_DURATION;
        let mut queue = VecDeque::new();
        let mut visited_roots = HashSet::new();
        let mut visited_directories = HashSet::new();
        for (_, root) in &self.roots {
            if visited_roots.insert(root.clone()) {
                queue.push_back((root.clone(), 0_usize));
            }
        }
        let mut visits = 0_usize;
        let mut results = Vec::new();
        while let Some((directory, depth)) = queue.pop_front() {
            if visits >= MAX_SEARCH_VISITS
                || results.len() >= MAX_SEARCH_RESULTS
                || Instant::now() >= deadline
            {
                break;
            }
            let canonical = match fs::canonicalize(&directory) {
                Ok(canonical) => canonical,
                Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                Err(error) if error.kind() == io::ErrorKind::PermissionDenied => continue,
                Err(error) => return Err(error),
            };
            if !visited_directories.insert(canonical) {
                continue;
            }
            let read_dir = match fs::read_dir(directory) {
                Ok(read_dir) => read_dir,
                Err(error) if error.kind() == io::ErrorKind::PermissionDenied => continue,
                Err(error) => return Err(error),
            };
            for entry in read_dir {
                if visits >= MAX_SEARCH_VISITS
                    || results.len() >= MAX_SEARCH_RESULTS
                    || Instant::now() >= deadline
                {
                    break;
                }
                visits += 1;
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(error) if error.kind() == io::ErrorKind::PermissionDenied => continue,
                    Err(error) => return Err(error),
                };
                let name = entry.file_name();
                let name_bytes = name.as_bytes();
                if name_bytes.starts_with(b".") {
                    continue;
                }
                let item = match file_entry(entry.path()) {
                    Ok(item) => item,
                    Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                    Err(error) if error.kind() == io::ErrorKind::PermissionDenied => continue,
                    Err(error) => return Err(error),
                };
                if ascii_lowercase(name_bytes)
                    .windows(query.len())
                    .any(|window| window == query)
                {
                    results.push(item.clone());
                }
                if item.kind == EntryKind::Directory && depth < MAX_SEARCH_DEPTH {
                    queue.push_back((item.path, depth + 1));
                }
            }
        }
        sort_entries(&mut results);
        enrich_content_types(&mut results);
        Ok(results)
    }
}

pub fn encode_response(scope: &FileScope, query: &FileQuery) -> Vec<u8> {
    let result = match query.kind {
        FileQueryKind::Locations => Ok(scope
            .locations()
            .into_iter()
            .map(|(label, path, custom, directory)| {
                format!(
                    "location\t{}\t{}\t{}\t{}\n",
                    encode_hex(label.as_bytes()),
                    encode_hex(path.as_os_str().as_bytes()),
                    if custom { "custom" } else { "system" },
                    if directory { "directory" } else { "file" }
                )
            })
            .collect::<String>()),
        FileQueryKind::List => {
            let path = PathBuf::from(std::ffi::OsString::from_vec(query.value.clone()));
            scope.list(&path).map(|entries| encode_entries(&entries))
        }
        FileQueryKind::Search => scope
            .search(&query.value)
            .map(|entries| encode_entries(&entries)),
        FileQueryKind::Copy => split_pair(&query.value)
            .and_then(|(source, destination)| scope.copy_into(&source, &destination))
            .map(|()| String::new()),
        FileQueryKind::Move => split_pair(&query.value)
            .and_then(|(source, destination)| scope.move_into(&source, &destination))
            .map(|()| String::new()),
        FileQueryKind::BookmarkAdd => {
            let path = PathBuf::from(std::ffi::OsString::from_vec(query.value.clone()));
            scope.add_bookmark(&path).map(|()| String::new())
        }
        FileQueryKind::BookmarkRemove => {
            let path = PathBuf::from(std::ffi::OsString::from_vec(query.value.clone()));
            scope.remove_bookmark(&path).map(|()| String::new())
        }
        FileQueryKind::Trash => {
            let path = PathBuf::from(std::ffi::OsString::from_vec(query.value.clone()));
            scope.trash(&path).map(|()| String::new())
        }
    };
    match result {
        Ok(records) => format!("ok\n{records}").into_bytes(),
        Err(error) => format!(
            "error\t{}\t{}\n",
            error_kind(error.kind()),
            encode_hex(error.to_string().as_bytes())
        )
        .into_bytes(),
    }
}

fn copy_path(source: &Path, target: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(source)?;
    if metadata.is_file() {
        fs::copy(source, target).map(|_| ())
    } else if metadata.is_dir() {
        fs::create_dir(target)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            copy_path(&entry.path(), &target.join(entry.file_name()))?;
        }
        Ok(())
    } else if metadata.file_type().is_symlink() {
        std::os::unix::fs::symlink(fs::read_link(source)?, target)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "special files cannot be copied",
        ))
    }
}

fn remove_path(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

fn split_pair(value: &[u8]) -> io::Result<(PathBuf, PathBuf)> {
    let Some(separator) = value.iter().position(|byte| *byte == 0) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid move request",
        ));
    };
    let (source, destination) = value.split_at(separator);
    let destination = &destination[1..];
    if source.is_empty() || destination.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid move request",
        ));
    }
    Ok((
        PathBuf::from(std::ffi::OsString::from_vec(source.to_vec())),
        PathBuf::from(std::ffi::OsString::from_vec(destination.to_vec())),
    ))
}

fn canonical_directory(path: &Path) -> io::Result<PathBuf> {
    let path = fs::canonicalize(path)?;
    if path.is_dir() {
        Ok(path)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "file scope root is not a directory",
        ))
    }
}

fn file_entry(path: PathBuf) -> io::Result<FileEntry> {
    let metadata = fs::symlink_metadata(&path)?;
    let file_type = metadata.file_type();
    let kind = if file_type.is_symlink() {
        EntryKind::Symlink
    } else if file_type.is_dir() {
        EntryKind::Directory
    } else if file_type.is_file() {
        EntryKind::File
    } else {
        EntryKind::Other
    };
    let name = path
        .file_name()
        .map(|name| name.as_bytes().to_vec())
        .unwrap_or_default();
    let modified_seconds = metadata
        .modified()
        .unwrap_or(SystemTime::UNIX_EPOCH)
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let accessed_seconds = metadata
        .accessed()
        .unwrap_or(SystemTime::UNIX_EPOCH)
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    use std::os::unix::fs::MetadataExt;
    Ok(FileEntry {
        kind,
        path,
        name,
        size: metadata.len(),
        modified_seconds,
        accessed_seconds,
        mode: metadata.mode() & 0o7777,
        content_type: String::new(),
    })
}

fn enrich_content_types(entries: &mut [FileEntry]) {
    for chunk in entries.chunks_mut(32) {
        let mut command = Command::new("gio");
        command.args(["info", "--attributes=standard::content-type"]);
        for entry in chunk.iter() {
            command.arg(&entry.path);
        }
        let Ok(output) = command.output() else {
            continue;
        };
        if !output.status.success() {
            continue;
        }
        let types = String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| line.trim().strip_prefix("standard::content-type:"))
            .map(str::trim)
            .map(str::to_owned)
            .collect::<Vec<_>>();
        if types.len() == chunk.len() {
            for (entry, content_type) in chunk.iter_mut().zip(types) {
                entry.content_type = content_type;
            }
        }
    }
    for entry in entries {
        if entry.content_type.is_empty() {
            entry.content_type = match entry.kind {
                EntryKind::Directory => "inode/directory",
                EntryKind::Symlink => "inode/symlink",
                EntryKind::File => "application/octet-stream",
                EntryKind::Other => "inode/unknown",
            }
            .to_owned();
        }
    }
}

fn sort_entries(entries: &mut [FileEntry]) {
    entries.sort_by(|left, right| {
        let left_group = usize::from(left.kind != EntryKind::Directory);
        let right_group = usize::from(right.kind != EntryKind::Directory);
        left_group
            .cmp(&right_group)
            .then_with(|| ascii_lowercase(&left.name).cmp(&ascii_lowercase(&right.name)))
            .then_with(|| left.name.cmp(&right.name))
    });
}

fn encode_entries(entries: &[FileEntry]) -> String {
    let mut response = String::new();
    for entry in entries {
        let record = format!(
            "entry\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            entry.kind.label(),
            encode_hex(entry.path.as_os_str().as_bytes()),
            encode_hex(&entry.name),
            entry.size,
            entry.modified_seconds,
            entry.accessed_seconds,
            entry.mode,
            encode_hex(entry.content_type.as_bytes())
        );
        if response.len() + record.len() > MAX_RESPONSE_BYTES {
            break;
        }
        response.push_str(&record);
    }
    response
}

fn ascii_lowercase(value: &[u8]) -> Vec<u8> {
    value.iter().map(u8::to_ascii_lowercase).collect()
}

pub fn encode_hex(value: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(value.len() * 2);
    for byte in value {
        encoded.push(HEX[usize::from(byte >> 4)] as char);
        encoded.push(HEX[usize::from(byte & 0x0f)] as char);
    }
    encoded
}

pub fn decode_hex(value: &str, maximum_bytes: usize) -> Option<Vec<u8>> {
    if !value.len().is_multiple_of(2) || value.len() / 2 > maximum_bytes {
        return None;
    }
    value
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| {
            let high = (pair[0] as char).to_digit(16)?;
            let low = (pair[1] as char).to_digit(16)?;
            u8::try_from((high << 4) | low).ok()
        })
        .collect()
}

fn error_kind(kind: io::ErrorKind) -> &'static str {
    match kind {
        io::ErrorKind::NotFound => "not-found",
        io::ErrorKind::PermissionDenied => "denied",
        io::ErrorKind::InvalidInput => "invalid",
        _ => "unavailable",
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        os::unix::fs::symlink,
        sync::atomic::{AtomicU64, Ordering},
    };

    use super::*;

    static FIXTURE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

    fn fixture() -> PathBuf {
        let path = env::temp_dir().join(format!(
            "outpost-file-service-{}-{}",
            std::process::id(),
            FIXTURE_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("Documents/nested")).unwrap();
        fs::create_dir_all(path.join("Downloads")).unwrap();
        fs::create_dir_all(path.join("Projects")).unwrap();
        fs::write(path.join("Documents/Quarterly Report.md"), b"report").unwrap();
        fs::write(path.join("Documents/nested/research.txt"), b"notes").unwrap();
        fs::write(path.join(".secret"), b"hidden").unwrap();
        path
    }

    #[test]
    fn locations_and_listing_are_real_sorted_and_hide_dotfiles() {
        let root = fixture();
        let scope = FileScope::new(root.clone(), &[]).unwrap();
        let labels = scope
            .locations()
            .into_iter()
            .map(|(label, _, _, _)| label)
            .collect::<Vec<_>>();
        assert_eq!(
            labels.first().map(String::as_str),
            env::var("USER").ok().as_deref().or(Some("Home"))
        );
        assert_eq!(
            labels
                .iter()
                .skip(1)
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["Documents", "Downloads", "Projects", "Trash"]
        );
        fs::remove_dir(root.join("Downloads")).unwrap();
        let expected_downloads = scope.home.join("Downloads");
        assert!(
            scope
                .locations()
                .iter()
                .any(|(label, path, bookmark, directory)| {
                    label == "Downloads" && path == &expected_downloads && !bookmark && *directory
                })
        );
        let entries = scope.list(&root).unwrap();
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry.name.as_slice())
                .collect::<Vec<_>>(),
            [b"Documents".as_slice(), b"Projects"]
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn search_is_recursive_bounded_and_does_not_follow_symlinks() {
        let root = fixture();
        symlink("/", root.join("Documents/root-link")).unwrap();
        let scope = FileScope::new(root.clone(), &[]).unwrap();
        let results = scope.search(b"research").unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, b"research.txt");
        assert!(results.len() <= MAX_SEARCH_RESULTS);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn move_and_bookmarks_stay_inside_the_authorized_scope() {
        let root = fixture();
        let scope = FileScope::new(root.clone(), &[]).unwrap();
        let source = root.join("move-me.txt");
        fs::write(&source, b"move").unwrap();

        scope.move_into(&source, &root.join("Documents")).unwrap();
        assert!(!source.exists());
        assert!(root.join("Documents/move-me.txt").is_file());

        let bookmark = root.join("Documents");
        let canonical_bookmark = fs::canonicalize(&bookmark).unwrap();
        scope.add_bookmark(&bookmark).unwrap();
        let custom = scope
            .locations()
            .into_iter()
            .filter(|(_, _, custom, _)| *custom)
            .collect::<Vec<_>>();
        assert_eq!(custom.len(), 1);
        assert_eq!(custom[0].1, canonical_bookmark);
        scope.remove_bookmark(&custom[0].1).unwrap();
        assert!(
            scope
                .locations()
                .into_iter()
                .all(|(_, _, custom, _)| !custom)
        );

        assert!(scope.move_into(Path::new("/etc/hosts"), &root).is_err());
        assert!(scope.add_bookmark(Path::new("/etc")).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn copy_preserves_files_and_directories_inside_the_authorized_scope() {
        let root = fixture();
        let scope = FileScope::new(root.clone(), &[]).unwrap();
        let source = root.join("copy-me");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("nested.txt"), b"copy").unwrap();

        scope.copy_into(&source, &root.join("Documents")).unwrap();
        assert!(source.join("nested.txt").is_file());
        assert_eq!(
            fs::read(root.join("Documents/copy-me/nested.txt")).unwrap(),
            b"copy"
        );
        assert!(scope.copy_into(Path::new("/etc"), &root).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn scope_rejects_parent_escape_and_symlink_escape() {
        let root = fixture();
        let outside = root.parent().unwrap().join("outpost-file-service-outside");
        fs::create_dir_all(&outside).unwrap();
        symlink(&outside, root.join("escape")).unwrap();
        let scope = FileScope::new(root.clone(), &[]).unwrap();
        assert_eq!(
            scope
                .authorize(&root.join("../outpost-file-service-outside"))
                .unwrap_err()
                .kind(),
            io::ErrorKind::PermissionDenied
        );
        assert_eq!(
            scope.authorize(&root.join("escape")).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
        fs::remove_dir_all(root).unwrap();
        fs::remove_dir_all(outside).unwrap();
    }

    #[test]
    fn response_preserves_non_utf8_names_and_bounded_errors() {
        let root = fixture();
        let scope = FileScope::new(root.clone(), &[]).unwrap();
        let encoded = encode_entries(&[FileEntry {
            kind: EntryKind::File,
            path: PathBuf::from(std::ffi::OsString::from_vec(vec![b'/', b'n', 0xff])),
            name: vec![b'n', 0xff],
            size: 4,
            modified_seconds: 0,
            accessed_seconds: 0,
            mode: 0o640,
            content_type: "text/plain".to_owned(),
        }]);
        assert!(encoded.contains("2f6eff\t6eff\t4\t0\t0\t416\t746578742f706c61696e"));
        let denied = encode_response(
            &scope,
            &FileQuery {
                kind: FileQueryKind::List,
                value: b"/".to_vec(),
            },
        );
        assert!(
            String::from_utf8(denied)
                .unwrap()
                .starts_with("error\tdenied\t")
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn hex_round_trip_and_limits_are_exact() {
        let value = [0, 1, 127, 255];
        let encoded = encode_hex(&value);
        assert_eq!(encoded, "00017fff");
        assert_eq!(decode_hex(&encoded, value.len()).unwrap(), value);
        assert!(decode_hex(&encoded, value.len() - 1).is_none());
        assert!(decode_hex("0", 1).is_none());
    }
}
