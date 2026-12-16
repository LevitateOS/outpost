use std::{
    collections::HashSet,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

pub const MAX_ENTRIES_PER_CONTEXT: usize = 100;
pub const MAX_ENTRY_BYTES: usize = 10 * 1024 * 1024;
pub const MAX_TOTAL_BYTES: u64 = 250 * 1024 * 1024;

const MAGIC: &[u8; 8] = b"OPCLIP1\n";
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ClipboardContext {
    Host,
    Disposable(usize),
}

impl ClipboardContext {
    fn directory(self) -> String {
        match self {
            Self::Host => "host".into(),
            Self::Disposable(workspace) => format!("workspace-{}", workspace + 1),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClipboardRepresentation {
    pub mime_type: String,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClipboardEntry {
    pub id: String,
    pub created_millis: u64,
    pub origin_workspace: usize,
    pub representations: Vec<ClipboardRepresentation>,
}

impl ClipboardEntry {
    pub fn new(
        origin_workspace: usize,
        representations: Vec<ClipboardRepresentation>,
    ) -> io::Result<Self> {
        validate_representations(&representations)?;
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?;
        let created_millis = elapsed
            .as_millis()
            .try_into()
            .map_err(|_| io::Error::other("clipboard timestamp overflow"))?;
        let serial = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        Ok(Self {
            id: format!(
                "{:032}-{:010}-{serial:016x}",
                elapsed.as_nanos(),
                std::process::id()
            ),
            created_millis,
            origin_workspace,
            representations,
        })
    }
}

pub struct ClipboardCache {
    root: PathBuf,
}

impl ClipboardCache {
    pub fn open(root: PathBuf) -> io::Result<Self> {
        ensure_private_directory(&root)?;
        let cache = Self { root };
        cache.purge_all_disposable()?;
        Ok(cache)
    }

    pub fn store(&self, context: ClipboardContext, entry: &ClipboardEntry) -> io::Result<()> {
        validate_representations(&entry.representations)?;
        let directory = self.context_directory(context);
        ensure_private_directory(&directory)?;
        let final_path = directory.join(format!("{}.clip", entry.id));
        let temporary_path = directory.join(format!(".{}.tmp", entry.id));
        let result = (|| {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&temporary_path)?;
            write_entry(&mut file, entry)?;
            file.sync_all()?;
            fs::rename(&temporary_path, &final_path)?;
            File::open(&directory)?.sync_all()?;
            self.prune()?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary_path);
        }
        result
    }

    pub fn entries(&self, context: ClipboardContext) -> io::Result<Vec<ClipboardEntry>> {
        let mut paths = entry_paths(&self.context_directory(context))?;
        paths.sort();
        paths.reverse();
        paths.into_iter().map(|path| read_entry(&path)).collect()
    }

    pub fn clear(&self, context: ClipboardContext) -> io::Result<()> {
        remove_context_directory(&self.context_directory(context))
    }

    pub fn delete(&self, context: ClipboardContext, id: &str) -> io::Result<()> {
        if !valid_entry_id(id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid clipboard entry identifier",
            ));
        }
        let directory = self.context_directory(context);
        fs::remove_file(directory.join(format!("{id}.clip")))?;
        File::open(directory)?.sync_all()
    }

    pub fn select(&self, context: ClipboardContext, id: &str) -> io::Result<ClipboardEntry> {
        if !valid_entry_id(id) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid clipboard entry identifier",
            ));
        }
        read_entry(&self.context_directory(context).join(format!("{id}.clip")))
    }

    pub fn purge_disposable(&self, workspace: usize) -> io::Result<()> {
        self.clear(ClipboardContext::Disposable(workspace))
    }

    fn purge_all_disposable(&self) -> io::Result<()> {
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            if entry.file_type()?.is_dir()
                && entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("workspace-")
            {
                remove_context_directory(&entry.path())?;
            }
        }
        Ok(())
    }

    fn prune(&self) -> io::Result<()> {
        let mut all = Vec::new();
        for context in fs::read_dir(&self.root)? {
            let context = context?;
            if !context.file_type()?.is_dir() {
                continue;
            }
            let mut paths = entry_paths(&context.path())?;
            paths.sort();
            while paths.len() > MAX_ENTRIES_PER_CONTEXT {
                fs::remove_file(paths.remove(0))?;
            }
            all.extend(paths);
        }
        all.sort_by(|left, right| left.file_name().cmp(&right.file_name()));
        let mut total = all.iter().try_fold(0_u64, |total, path| {
            fs::metadata(path).map(|metadata| total.saturating_add(metadata.len()))
        })?;
        for path in all {
            if total <= MAX_TOTAL_BYTES {
                break;
            }
            let size = fs::metadata(&path)?.len();
            fs::remove_file(path)?;
            total = total.saturating_sub(size);
        }
        Ok(())
    }

    fn context_directory(&self, context: ClipboardContext) -> PathBuf {
        self.root.join(context.directory())
    }
}

fn valid_entry_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 80
        && id
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
}

fn validate_representations(representations: &[ClipboardRepresentation]) -> io::Result<()> {
    if representations.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "empty clipboard entry",
        ));
    }
    let mut mime_types = HashSet::new();
    let mut total = 0_usize;
    for representation in representations {
        if representation.mime_type.is_empty()
            || representation.mime_type.len() > 4096
            || representation.mime_type.contains(['\n', '\0'])
            || !mime_types.insert(&representation.mime_type)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid clipboard MIME type",
            ));
        }
        total = total
            .checked_add(representation.data.len())
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "clipboard entry too large")
            })?;
    }
    if total > MAX_ENTRY_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "clipboard entry too large",
        ));
    }
    Ok(())
}

fn ensure_private_directory(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "clipboard cache path is not a private directory",
            ));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    fs::create_dir_all(path)?;
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "clipboard cache path is not a private directory",
        ));
    }
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
}

fn entry_paths(directory: &Path) -> io::Result<Vec<PathBuf>> {
    if !directory.exists() {
        return Ok(Vec::new());
    }
    fs::read_dir(directory)?
        .filter_map(|entry| match entry {
            Ok(entry)
                if entry.file_type().is_ok_and(|kind| kind.is_file())
                    && entry
                        .path()
                        .extension()
                        .is_some_and(|extension| extension == "clip") =>
            {
                Some(Ok(entry.path()))
            }
            Ok(_) => None,
            Err(error) => Some(Err(error)),
        })
        .collect()
}

fn remove_context_directory(path: &Path) -> io::Result<()> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn write_entry(mut writer: impl Write, entry: &ClipboardEntry) -> io::Result<()> {
    writer.write_all(MAGIC)?;
    writer.write_all(&entry.created_millis.to_le_bytes())?;
    writer.write_all(&(entry.origin_workspace as u64).to_le_bytes())?;
    writer.write_all(&(entry.representations.len() as u32).to_le_bytes())?;
    for representation in &entry.representations {
        writer.write_all(&(representation.mime_type.len() as u32).to_le_bytes())?;
        writer.write_all(&(representation.data.len() as u64).to_le_bytes())?;
        writer.write_all(representation.mime_type.as_bytes())?;
        writer.write_all(&representation.data)?;
    }
    Ok(())
}

fn read_entry(path: &Path) -> io::Result<ClipboardEntry> {
    let mut reader = File::open(path)?;
    let mut magic = [0_u8; 8];
    reader.read_exact(&mut magic)?;
    if &magic != MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid clipboard cache entry",
        ));
    }
    let created_millis = read_u64(&mut reader)?;
    let origin_workspace = usize::try_from(read_u64(&mut reader)?)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid Workspace index"))?;
    let count = read_u32(&mut reader)? as usize;
    if count == 0 || count > 256 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid representation count",
        ));
    }
    let mut representations = Vec::with_capacity(count);
    let mut total = 0_usize;
    for _ in 0..count {
        let mime_len = read_u32(&mut reader)? as usize;
        let data_len = usize::try_from(read_u64(&mut reader)?)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid clipboard size"))?;
        total = total.checked_add(data_len).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "clipboard entry too large")
        })?;
        if mime_len == 0 || mime_len > 4096 || total > MAX_ENTRY_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "clipboard entry exceeds bounds",
            ));
        }
        let mut mime = vec![0; mime_len];
        let mut data = vec![0; data_len];
        reader.read_exact(&mut mime)?;
        reader.read_exact(&mut data)?;
        representations.push(ClipboardRepresentation {
            mime_type: String::from_utf8(mime)
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid MIME encoding"))?,
            data,
        });
    }
    validate_representations(&representations)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let id = path
        .file_stem()
        .and_then(|name| name.to_str())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid clipboard entry name"))?
        .to_owned();
    Ok(ClipboardEntry {
        id,
        created_millis,
        origin_workspace,
        representations,
    })
}

fn read_u64(reader: &mut impl Read) -> io::Result<u64> {
    let mut bytes = [0; 8];
    reader.read_exact(&mut bytes)?;
    Ok(u64::from_le_bytes(bytes))
}

fn read_u32(reader: &mut impl Read) -> io::Result<u32> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "outpost-clipboard-{name}-{}-{}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn entry(workspace: usize, text: &str) -> ClipboardEntry {
        ClipboardEntry::new(
            workspace,
            vec![ClipboardRepresentation {
                mime_type: "text/plain;charset=utf-8".into(),
                data: text.as_bytes().to_vec(),
            }],
        )
        .unwrap()
    }

    #[test]
    fn round_trips_private_atomic_entries() {
        let root = temporary_root("round-trip");
        let cache = ClipboardCache::open(root.clone()).unwrap();
        let expected = entry(0, "Outpost clipboard");
        cache.store(ClipboardContext::Host, &expected).unwrap();
        assert_eq!(
            cache.entries(ClipboardContext::Host).unwrap(),
            vec![expected]
        );
        let paths = entry_paths(&root.join("host")).unwrap();
        let mode = fs::metadata(&paths[0]).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        assert!(fs::read_dir(root.join("host")).unwrap().all(|item| {
            !item
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp")
        }));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn rejects_oversized_and_duplicate_representations() {
        let oversized = ClipboardEntry::new(
            0,
            vec![ClipboardRepresentation {
                mime_type: "text/plain".into(),
                data: vec![0; MAX_ENTRY_BYTES + 1],
            }],
        );
        assert_eq!(oversized.unwrap_err().kind(), io::ErrorKind::InvalidInput);
        let duplicate = ClipboardEntry::new(
            0,
            vec![
                ClipboardRepresentation {
                    mime_type: "text/plain".into(),
                    data: vec![1],
                },
                ClipboardRepresentation {
                    mime_type: "text/plain".into(),
                    data: vec![2],
                },
            ],
        );
        assert_eq!(duplicate.unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn prunes_oldest_entries_per_context() {
        let root = temporary_root("prune");
        let cache = ClipboardCache::open(root.clone()).unwrap();
        for index in 0..=MAX_ENTRIES_PER_CONTEXT {
            cache
                .store(ClipboardContext::Host, &entry(0, &index.to_string()))
                .unwrap();
        }
        let entries = cache.entries(ClipboardContext::Host).unwrap();
        assert_eq!(entries.len(), MAX_ENTRIES_PER_CONTEXT);
        assert_eq!(
            entries[0].representations[0].data,
            MAX_ENTRIES_PER_CONTEXT.to_string().as_bytes()
        );
        assert_eq!(entries.last().unwrap().representations[0].data, b"1");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn disposable_contexts_are_separate_and_purged() {
        let root = temporary_root("disposable");
        let cache = ClipboardCache::open(root.clone()).unwrap();
        cache
            .store(ClipboardContext::Host, &entry(0, "host"))
            .unwrap();
        cache
            .store(ClipboardContext::Disposable(1), &entry(1, "private"))
            .unwrap();
        cache.purge_disposable(1).unwrap();
        assert!(
            cache
                .entries(ClipboardContext::Disposable(1))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            cache.entries(ClipboardContext::Host).unwrap()[0].representations[0].data,
            b"host"
        );
        cache
            .store(ClipboardContext::Disposable(2), &entry(2, "stale"))
            .unwrap();
        let reopened = ClipboardCache::open(root.clone()).unwrap();
        assert!(
            reopened
                .entries(ClipboardContext::Disposable(2))
                .unwrap()
                .is_empty()
        );
        assert_eq!(reopened.entries(ClipboardContext::Host).unwrap().len(), 1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn selection_rejects_paths_and_returns_only_the_requested_context() {
        let root = temporary_root("selection");
        let cache = ClipboardCache::open(root.clone()).unwrap();
        let expected = entry(0, "host");
        cache.store(ClipboardContext::Host, &expected).unwrap();
        assert_eq!(
            cache.select(ClipboardContext::Host, &expected.id).unwrap(),
            expected
        );
        assert!(cache.select(ClipboardContext::Host, "../host").is_err());
        assert!(
            cache
                .select(ClipboardContext::Disposable(0), &expected.id)
                .is_err()
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn deletes_only_the_requested_entry_and_rejects_paths() {
        let root = temporary_root("delete");
        let cache = ClipboardCache::open(root.clone()).unwrap();
        let removed = entry(0, "remove me");
        let retained = entry(0, "keep me");
        cache.store(ClipboardContext::Host, &removed).unwrap();
        cache.store(ClipboardContext::Host, &retained).unwrap();

        cache.delete(ClipboardContext::Host, &removed.id).unwrap();
        assert!(cache.select(ClipboardContext::Host, &removed.id).is_err());
        assert_eq!(
            cache.select(ClipboardContext::Host, &retained.id).unwrap(),
            retained
        );
        assert!(cache.delete(ClipboardContext::Host, "../host").is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
