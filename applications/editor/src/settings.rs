use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
};

use crate::editing::{IndentSettings, IndentStyle};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EditorSettings {
    pub indent: IndentSettings,
}

impl EditorSettings {
    pub fn parse(source: &str) -> Self {
        let mut settings = Self::default();
        for line in source.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match (key.trim(), value.trim()) {
                ("indent-style", "tabs") => settings.indent.style = IndentStyle::Tabs,
                ("indent-style", "spaces") => settings.indent.style = IndentStyle::Spaces,
                ("indent-width", value) => {
                    if let Ok(width) = value.parse::<u8>() {
                        settings.indent.width = width.clamp(1, 8);
                    }
                }
                _ => {}
            }
        }
        settings
    }

    pub fn serialize(self) -> String {
        let style = match self.indent.style {
            IndentStyle::Spaces => "spaces",
            IndentStyle::Tabs => "tabs",
        };
        format!(
            "format-version=1\nindent-style={style}\nindent-width={}\n",
            self.indent.width.clamp(1, 8)
        )
    }

    pub fn load() -> Self {
        config_path()
            .and_then(|path| fs::read_to_string(path).ok())
            .map_or_else(Self::default, |source| Self::parse(&source))
    }

    pub fn save(self) -> io::Result<()> {
        let path = config_path().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "no user configuration directory")
        })?;
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::other("configuration path has no parent"))?;
        fs::create_dir_all(parent)?;
        let temporary = path.with_extension(format!("tmp-{}", std::process::id()));
        let mut file = fs::File::create(&temporary)?;
        file.write_all(self.serialize().as_bytes())?;
        file.sync_all()?;
        fs::rename(temporary, path)
    }
}

fn config_path() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .map(|root| root.join("outpost/editor.conf"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_round_trip_tabs_and_width() {
        let settings = EditorSettings {
            indent: IndentSettings {
                style: IndentStyle::Tabs,
                width: 7,
            },
        };
        assert_eq!(EditorSettings::parse(&settings.serialize()), settings);
    }

    #[test]
    fn malformed_values_fall_back_and_width_is_bounded() {
        let settings =
            EditorSettings::parse("indent-style=unknown\nindent-width=99\nunrelated=value\n");
        assert_eq!(settings.indent.style, IndentStyle::Spaces);
        assert_eq!(settings.indent.width, 8);
    }
}
