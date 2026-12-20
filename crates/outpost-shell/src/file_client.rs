use std::{
    ffi::{OsStr, OsString},
    io::{Read, Write},
    net::Shutdown,
    os::unix::{
        ffi::{OsStrExt, OsStringExt},
        net::UnixStream,
    },
    path::PathBuf,
    time::Duration,
};

const CONTROL_SOCKET_FILE: &str = "outpost-shell-v1.sock";
const MAX_RESPONSE_BYTES: u64 = 256 * 1024 + 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryKind {
    Directory,
    File,
    Symlink,
    Other,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Location {
    pub label: String,
    pub path: PathBuf,
    pub custom: bool,
    pub directory: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    pub kind: EntryKind,
    pub path: PathBuf,
    pub name: OsString,
    pub size: u64,
    pub modified_seconds: u64,
    pub accessed_seconds: u64,
    pub mode: u32,
    pub content_type: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Response {
    Locations(Vec<Location>),
    Entries(Vec<Entry>),
}

pub fn locations(workspace: usize) -> Result<Response, String> {
    query(workspace, "locations", &[])
}

pub fn list(workspace: usize, path: &OsStr) -> Result<Response, String> {
    query(workspace, "list", path.as_bytes())
}

pub fn search(workspace: usize, value: &str) -> Result<Response, String> {
    query(workspace, "search", value.as_bytes())
}

pub fn move_into(workspace: usize, source: &OsStr, destination: &OsStr) -> Result<(), String> {
    let mut value = source.as_bytes().to_vec();
    value.push(0);
    value.extend_from_slice(destination.as_bytes());
    query(workspace, "move", &value).map(|_| ())
}

pub fn copy_into(workspace: usize, source: &OsStr, destination: &OsStr) -> Result<(), String> {
    let mut value = source.as_bytes().to_vec();
    value.push(0);
    value.extend_from_slice(destination.as_bytes());
    query(workspace, "copy", &value).map(|_| ())
}

pub fn add_bookmark(workspace: usize, path: &OsStr) -> Result<(), String> {
    query(workspace, "bookmark-add", path.as_bytes()).map(|_| ())
}

pub fn remove_bookmark(workspace: usize, path: &OsStr) -> Result<(), String> {
    query(workspace, "bookmark-remove", path.as_bytes()).map(|_| ())
}

pub fn trash(workspace: usize, path: &OsStr) -> Result<(), String> {
    query(workspace, "trash", path.as_bytes()).map(|_| ())
}

pub fn drag_token(path: &OsStr) -> String {
    encode_hex(path.as_bytes())
}

pub fn path_from_drag_token(token: &str) -> Option<PathBuf> {
    decode_hex(token, 4096)
        .map(OsString::from_vec)
        .map(PathBuf::from)
}

pub fn open(workspace: usize, path: &OsStr) -> Result<(), String> {
    let command = format!("v1 open-path {workspace} {}\n", encode_hex(path.as_bytes()));
    crate::send_command(&command)
}

pub fn open_with(workspace: usize, application: &str, path: &OsStr) -> Result<(), String> {
    let command = format!(
        "v1 open-path-with {workspace} {application} {}\n",
        encode_hex(path.as_bytes())
    );
    crate::send_command(&command)
}

pub fn open_using(workspace: usize, application_id: &str, path: &OsStr) -> Result<(), String> {
    if application_id.is_empty()
        || application_id.len() > 255
        || !application_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return Err("That application is not available.".to_owned());
    }
    let command = format!(
        "v1 open-path-using {workspace} {application_id} {}\n",
        encode_hex(path.as_bytes())
    );
    crate::send_command(&command)
}

fn query(workspace: usize, kind: &str, value: &[u8]) -> Result<Response, String> {
    let encoded = if value.is_empty() {
        "00".to_owned()
    } else {
        encode_hex(value)
    };
    let command = format!("v1 file-query {workspace} {kind} {encoded}\n");
    let mut stream = UnixStream::connect(outpost_tokens::runtime_path(CONTROL_SOCKET_FILE))
        .map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .map_err(|error| error.to_string())?;
    stream
        .write_all(command.as_bytes())
        .map_err(|error| error.to_string())?;
    stream
        .shutdown(Shutdown::Write)
        .map_err(|error| error.to_string())?;
    let mut response = Vec::new();
    stream
        .take(MAX_RESPONSE_BYTES)
        .read_to_end(&mut response)
        .map_err(|error| error.to_string())?;
    if response.len() >= MAX_RESPONSE_BYTES as usize {
        return Err("The Workspace file response was too large.".to_owned());
    }
    parse_response(kind, &response)
}

fn parse_response(kind: &str, response: &[u8]) -> Result<Response, String> {
    let text = std::str::from_utf8(response)
        .map_err(|_| "The Workspace file response was invalid.".to_owned())?;
    let mut lines = text.lines();
    match lines.next() {
        Some("ok") => {}
        Some(error) if error.starts_with("error\t") => {
            let fields = error.split('\t').collect::<Vec<_>>();
            let message = fields
                .get(2)
                .and_then(|message| decode_hex(message, 4096))
                .map(|message| String::from_utf8_lossy(&message).into_owned())
                .unwrap_or_else(|| "The Workspace file request failed.".to_owned());
            return Err(message);
        }
        _ => return Err("The Workspace file service returned an invalid response.".to_owned()),
    }
    if kind == "locations" {
        let mut locations = Vec::new();
        for line in lines {
            let fields = line.split('\t').collect::<Vec<_>>();
            let ["location", label, path, source, kind] = fields.as_slice() else {
                return Err("The Workspace locations response was invalid.".to_owned());
            };
            let label = decode_hex(label, 4096)
                .map(|label| String::from_utf8_lossy(&label).into_owned())
                .ok_or_else(|| "The Workspace location label was invalid.".to_owned())?;
            let path = decode_path(path)?;
            let custom = match *source {
                "system" => false,
                "custom" => true,
                _ => return Err("The Workspace location type was invalid.".to_owned()),
            };
            let directory = match *kind {
                "directory" => true,
                "file" => false,
                _ => return Err("The Workspace location kind was invalid.".to_owned()),
            };
            locations.push(Location {
                label,
                path,
                custom,
                directory,
            });
        }
        return Ok(Response::Locations(locations));
    }
    let mut entries = Vec::new();
    for line in lines {
        let fields = line.split('\t').collect::<Vec<_>>();
        let [
            "entry",
            kind,
            path,
            name,
            size,
            modified,
            accessed,
            mode,
            content_type,
        ] = fields.as_slice()
        else {
            return Err("The Workspace file entry was invalid.".to_owned());
        };
        let kind = match *kind {
            "directory" => EntryKind::Directory,
            "file" => EntryKind::File,
            "symlink" => EntryKind::Symlink,
            "other" => EntryKind::Other,
            _ => return Err("The Workspace file type was invalid.".to_owned()),
        };
        entries.push(Entry {
            kind,
            path: decode_path(path)?,
            name: OsString::from_vec(
                decode_hex(name, 4096)
                    .ok_or_else(|| "The Workspace file name was invalid.".to_owned())?,
            ),
            size: size
                .parse()
                .map_err(|_| "The Workspace file size was invalid.".to_owned())?,
            modified_seconds: modified
                .parse()
                .map_err(|_| "The Workspace file date was invalid.".to_owned())?,
            accessed_seconds: accessed
                .parse()
                .map_err(|_| "The Workspace file access date was invalid.".to_owned())?,
            mode: mode
                .parse()
                .map_err(|_| "The Workspace file permissions were invalid.".to_owned())?,
            content_type: decode_hex(content_type, 4096)
                .map(|value| String::from_utf8_lossy(&value).into_owned())
                .ok_or_else(|| "The Workspace content type was invalid.".to_owned())?,
        });
    }
    Ok(Response::Entries(entries))
}

fn decode_path(value: &str) -> Result<PathBuf, String> {
    decode_hex(value, 4096)
        .map(OsString::from_vec)
        .map(PathBuf::from)
        .ok_or_else(|| "The Workspace file path was invalid.".to_owned())
}

fn encode_hex(value: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(value.len() * 2);
    for byte in value {
        encoded.push(HEX[usize::from(byte >> 4)] as char);
        encoded.push(HEX[usize::from(byte & 0x0f)] as char);
    }
    encoded
}

fn decode_hex(value: &str, maximum_bytes: usize) -> Option<Vec<u8>> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_locations_and_non_utf8_entries_without_path_loss() {
        let locations = parse_response(
            "locations",
            b"ok\nlocation\t486f6d65\t2f686f6d652f6f7574706f7374\tsystem\tdirectory\n",
        )
        .unwrap();
        assert_eq!(
            locations,
            Response::Locations(vec![Location {
                label: "Home".to_owned(),
                path: PathBuf::from("/home/outpost"),
                custom: false,
                directory: true,
            }])
        );
        let entries = parse_response(
            "list",
            b"ok\nentry\tfile\t2f746d702fff\tff\t12\t99\t88\t416\t746578742f706c61696e\n",
        )
        .unwrap();
        let Response::Entries(entries) = entries else {
            panic!("entry response");
        };
        assert_eq!(entries[0].name.as_bytes(), b"\xff");
        assert_eq!(entries[0].path.as_os_str().as_bytes(), b"/tmp/\xff");
        assert_eq!(entries[0].accessed_seconds, 88);
        assert_eq!(entries[0].mode, 0o640);
        assert_eq!(entries[0].content_type, "text/plain");
    }

    #[test]
    fn parses_bounded_errors_and_rejects_malformed_records() {
        assert_eq!(
            parse_response("list", b"error\tdenied\t6e6f7420616c6c6f776564\n"),
            Err("not allowed".to_owned())
        );
        assert!(parse_response("list", b"ok\nentry\tfile\n").is_err());
        assert!(decode_hex("0", 2).is_none());
        assert!(decode_hex("0000", 1).is_none());
    }
}
