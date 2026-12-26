//! Private, bounded UI navigation state. Never stores authority or pending actions.
use std::{collections::BTreeMap, fs, io::Write, os::unix::fs::OpenOptionsExt, path::PathBuf};

#[derive(Clone, Debug, Default)]
pub struct PanelState {
    pub values: BTreeMap<String, String>,
    path: PathBuf,
}

impl PanelState {
    pub fn load(workspace: usize, panel: &str) -> Self {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
            });
        Self::read(
            base.join("outpost/panels")
                .join(format!("{workspace}-{panel}.state")),
        )
    }

    fn read(path: PathBuf) -> Self {
        let values = fs::metadata(&path)
            .ok()
            .filter(|m| m.len() <= 65536)
            .and_then(|_| fs::read_to_string(&path).ok())
            .map(|text| decode(&text))
            .unwrap_or_default();
        Self { values, path }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }
    pub fn number(&self, key: &str) -> f64 {
        self.get(key)
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|v| v.is_finite() && *v >= 0.0)
            .unwrap_or(0.0)
    }
    pub fn set(&mut self, key: &str, value: impl ToString) {
        self.values.insert(key.to_owned(), value.to_string());
    }
    pub fn save(&self) {
        if let Err(error) = self.write() {
            eprintln!("outpost-shell: cannot save panel state: {error}");
        }
    }
    fn write(&self) -> std::io::Result<()> {
        let Some(parent) = self.path.parent() else {
            return Ok(());
        };
        fs::create_dir_all(parent)?;
        let temporary = self
            .path
            .with_extension(format!("{}.tmp", std::process::id()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temporary)?;
        let result = (|| {
            for (key, value) in &self.values {
                if key.len() > 128 || value.len() > 8192 {
                    continue;
                }
                write!(file, "{key}=")?;
                for byte in value.as_bytes() {
                    write!(file, "{byte:02x}")?;
                }
                writeln!(file)?;
            }
            file.flush()?;
            fs::rename(&temporary, &self.path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(temporary);
        }
        result
    }
}

fn decode(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .take(128)
        .filter_map(|line| {
            let (key, hex) = line.split_once('=')?;
            if key.len() > 128 || hex.len() > 16384 || hex.len() % 2 != 0 {
                return None;
            }
            let bytes = hex
                .as_bytes()
                .as_chunks::<2>()
                .0
                .iter()
                .map(|b| {
                    let text = std::str::from_utf8(b).ok()?;
                    u8::from_str_radix(text, 16).ok()
                })
                .collect::<Option<Vec<_>>>()?;
            Some((key.to_owned(), String::from_utf8(bytes).ok()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_round_trip_and_scope_are_independent() {
        let dir = std::env::temp_dir().join(format!("outpost-panels-{}", std::process::id()));
        let mut a = PanelState::read(dir.join("1-files"));
        a.set("folder", "/home/test/a=b\n日本");
        a.set("scroll", 124.5);
        a.write().unwrap();
        let loaded = PanelState::read(a.path.clone());
        assert_eq!(loaded.get("folder"), a.get("folder"));
        assert_eq!(loaded.number("scroll"), 124.5);
        assert!(PanelState::read(dir.join("2-files")).values.is_empty());
        assert!(PanelState::read(dir.join("0-settings")).values.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn malformed_state_is_ignored() {
        assert!(decode("bad\nx=zz\ny=0\nz=ff").is_empty());
        let mut state = PanelState::default();
        for bad in ["NaN", "inf", "-10", "invalid"] {
            state.set("scroll", bad);
            assert_eq!(state.number("scroll"), 0.0);
        }
    }
}
