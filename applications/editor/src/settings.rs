use std::{fs, io};

use crate::{
    editing::{IndentSettings, IndentStyle},
    storage::{config_path, save_atomic},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WrapMode {
    #[default]
    Soft,
    Hard80,
    Hard100,
    Hard120,
}

impl WrapMode {
    pub const fn columns(self) -> Option<usize> {
        match self {
            Self::Soft => None,
            Self::Hard80 => Some(80),
            Self::Hard100 => Some(100),
            Self::Hard120 => Some(120),
        }
    }

    pub const fn selected(self) -> u32 {
        match self {
            Self::Soft => 0,
            Self::Hard80 => 1,
            Self::Hard100 => 2,
            Self::Hard120 => 3,
        }
    }

    pub const fn from_selected(selected: u32) -> Self {
        match selected {
            1 => Self::Hard80,
            2 => Self::Hard100,
            3 => Self::Hard120,
            _ => Self::Soft,
        }
    }

    const fn value(self) -> &'static str {
        match self {
            Self::Soft => "soft",
            Self::Hard80 => "hard-80",
            Self::Hard100 => "hard-100",
            Self::Hard120 => "hard-120",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EditorSettings {
    pub indent: IndentSettings,
    pub auto_indent: bool,
    pub wrap_mode: WrapMode,
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            indent: IndentSettings::default(),
            auto_indent: true,
            wrap_mode: WrapMode::Soft,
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
                ("wrap-mode", "soft") => settings.wrap_mode = WrapMode::Soft,
                ("wrap-mode", "hard-80") => settings.wrap_mode = WrapMode::Hard80,
                ("wrap-mode", "hard-100") => settings.wrap_mode = WrapMode::Hard100,
                ("wrap-mode", "hard-120") => settings.wrap_mode = WrapMode::Hard120,
                // Old visual-width preferences migrate to Soft so loading a
                // new build never rewrites an existing document unexpectedly.
                ("line-wrapping", _) | ("wrap-width", _) => {}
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
            "format-version=1\nauto-indent={}\nwrap-mode={}\nindent-style={style}\nindent-width={}\n",
            self.auto_indent,
            self.wrap_mode.value(),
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
            wrap_mode: WrapMode::Hard100,
        };
        assert_eq!(EditorSettings::parse(&settings.serialize()), settings);
    }

    #[test]
    fn malformed_values_fall_back_and_width_is_bounded() {
        let settings =
            EditorSettings::parse("indent-style=unknown\nindent-width=99\nunrelated=value\n");
        assert_eq!(settings.indent.style, IndentStyle::Spaces);
        assert_eq!(settings.indent.width, 8);
        assert_eq!(settings.wrap_mode, WrapMode::Soft);
    }
}
