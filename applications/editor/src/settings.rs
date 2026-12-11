use std::{fs, io};

use crate::{
    editing::{IndentSettings, IndentStyle},
    storage::{config_path, save_atomic},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EditorSettings {
    pub indent: IndentSettings,
    pub auto_indent: bool,
    pub line_wrapping: bool,
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            indent: IndentSettings::default(),
            auto_indent: true,
            line_wrapping: true,
        }
    }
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
                ("auto-indent", "true") => settings.auto_indent = true,
                ("auto-indent", "false") => settings.auto_indent = false,
                ("line-wrapping", "true") => settings.line_wrapping = true,
                ("line-wrapping", "false") => settings.line_wrapping = false,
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
            "format-version=1\nauto-indent={}\nline-wrapping={}\nindent-style={style}\nindent-width={}\n",
            self.auto_indent,
            self.line_wrapping,
            self.indent.width.clamp(1, 8),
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
        save_atomic(&path, &self.serialize())
    }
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
            auto_indent: false,
            line_wrapping: false,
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
