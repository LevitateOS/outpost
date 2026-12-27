//! Shared built-in shortcut catalog and persisted bindings. Key symbols use the
//! public XKB/GDK namespace, not device-specific scan codes. No command strings.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    VolumeUp,
    VolumeDown,
    Mute,
    MicMute,
    BrightnessUp,
    BrightnessDown,
    KeyboardUp,
    KeyboardDown,
    KeyboardToggle,
    Screenshot,
    Overview,
    Settings,
    Lock,
}
impl Action {
    pub const ALL: [Self; 13] = [
        Self::VolumeUp,
        Self::VolumeDown,
        Self::Mute,
        Self::MicMute,
        Self::BrightnessUp,
        Self::BrightnessDown,
        Self::KeyboardUp,
        Self::KeyboardDown,
        Self::KeyboardToggle,
        Self::Screenshot,
        Self::Overview,
        Self::Settings,
        Self::Lock,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::VolumeUp => "volume-up",
            Self::VolumeDown => "volume-down",
            Self::Mute => "mute",
            Self::MicMute => "mic-mute",
            Self::BrightnessUp => "brightness-up",
            Self::BrightnessDown => "brightness-down",
            Self::KeyboardUp => "keyboard-up",
            Self::KeyboardDown => "keyboard-down",
            Self::KeyboardToggle => "keyboard-toggle",
            Self::Screenshot => "screenshot",
            Self::Overview => "overview",
            Self::Settings => "settings",
            Self::Lock => "lock",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::VolumeUp => "Volume up",
            Self::VolumeDown => "Volume down",
            Self::Mute => "Mute audio",
            Self::MicMute => "Mute microphone",
            Self::BrightnessUp => "Display brightness up",
            Self::BrightnessDown => "Display brightness down",
            Self::KeyboardUp => "Keyboard light up",
            Self::KeyboardDown => "Keyboard light down",
            Self::KeyboardToggle => "Toggle keyboard light",
            Self::Screenshot => "Screenshot",
            Self::Overview => "Show Overview",
            Self::Settings => "Global Settings",
            Self::Lock => "Lock screen",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.id() == s)
    }
    pub fn default_binding(self) -> Option<Binding> {
        let (key, modifiers) = match self {
            Self::VolumeUp => (0x1008ff13, 0),
            Self::VolumeDown => (0x1008ff11, 0),
            Self::Mute => (0x1008ff12, 0),
            Self::MicMute => (0x1008ffb2, 0),
            Self::BrightnessUp => (0x1008ff02, 0),
            Self::BrightnessDown => (0x1008ff03, 0),
            Self::KeyboardToggle => (0x1008ff04, 0),
            Self::KeyboardUp => (0x1008ff05, 0),
            Self::KeyboardDown => (0x1008ff06, 0),
            Self::Screenshot => (0xff61, 0),
            Self::Overview => (0x20, 3), // Ctrl+Shift+Space, existing Outpost default.
            Self::Lock => (0x6c, 8),     // Super+L.
            Self::Settings => return None,
        };
        Some(Binding { key, modifiers })
    }
    pub fn repeats(self) -> bool {
        matches!(
            self,
            Self::VolumeUp
                | Self::VolumeDown
                | Self::BrightnessUp
                | Self::BrightnessDown
                | Self::KeyboardUp
                | Self::KeyboardDown
        )
    }
    pub fn allowed_when_locked(self) -> bool {
        matches!(
            self,
            Self::VolumeUp
                | Self::VolumeDown
                | Self::Mute
                | Self::MicMute
                | Self::BrightnessUp
                | Self::BrightnessDown
                | Self::KeyboardUp
                | Self::KeyboardDown
                | Self::KeyboardToggle
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Binding {
    pub key: u32,
    pub modifiers: u8,
}
impl Binding {
    // Shift=1, Control=2, Alt=4, Super=8; Caps/Num Lock are deliberately ignored.
    pub fn new(key: u32, modifiers: u8) -> Self {
        Self {
            key: if (65..=90).contains(&key) {
                key + 32
            } else {
                key
            },
            modifiers: modifiers & 15,
        }
    }
    pub fn encode(self) -> String {
        format!("{:x}:{}", self.key, self.modifiers)
    }
    pub fn parse(s: &str) -> Option<Self> {
        let (key, modifiers) = s.split_once(':')?;
        let key = u32::from_str_radix(key, 16).ok()?;
        let modifiers: u8 = modifiers.parse().ok()?;
        if key == 0 || modifiers > 15 {
            return None;
        }
        Some(Self::new(key, modifiers))
    }
    pub fn validate(self) -> Result<(), String> {
        if (0xffe1..=0xffee).contains(&self.key) || self.key == 0xfe03 {
            return Err("Press a key along with the modifier.".into());
        }
        if self.modifiers & 14 == 0
            && (self.key < 0xff00
                || (0x01000000..=0x0110ffff).contains(&self.key)
                || matches!(self.key, 0xff08 | 0xff09 | 0xff0d | 0xff1b | 0xffff))
        {
            return Err("Use Ctrl, Alt or Super with a typing key.".into());
        }
        // Existing Workspace selection shortcuts and VT switching stay reserved.
        if self.modifiers == 2
            && b"123456789qwertyuiop".contains(&(self.key as u8))
            && self.key < 128
        {
            return Err("That shortcut selects a Workspace.".into());
        }
        if self.modifiers & 6 == 6 && (0xffbe..=0xffc9).contains(&self.key) {
            return Err("That shortcut is reserved for virtual terminals.".into());
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shortcuts {
    overrides: BTreeMap<Action, Option<Binding>>,
}
impl Shortcuts {
    pub fn binding(&self, action: Action) -> Option<Binding> {
        self.overrides
            .get(&action)
            .copied()
            .unwrap_or_else(|| action.default_binding())
    }
    pub fn action(&self, binding: Binding) -> Option<Action> {
        Action::ALL
            .into_iter()
            .find(|a| self.binding(*a) == Some(binding))
    }
    pub fn set(&mut self, action: Action, binding: Option<Binding>) -> Result<(), String> {
        if let Some(binding) = binding {
            binding.validate()?;
            if let Some(other) = Action::ALL
                .into_iter()
                .find(|a| *a != action && self.binding(*a) == Some(binding))
            {
                return Err(format!(
                    "Already assigned to {}. Clear that binding first.",
                    other.label()
                ));
            }
        }
        self.overrides.insert(action, binding);
        Ok(())
    }
    pub fn parse(contents: &str) -> Self {
        let mut result = Self::default();
        for line in contents.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let Some(action) = key.strip_prefix("shortcut.").and_then(Action::parse) else {
                continue;
            };
            if value == "none" {
                result.overrides.insert(action, None);
            } else if let Some(binding) = Binding::parse(value).filter(|b| b.validate().is_ok()) {
                result.overrides.insert(action, Some(binding));
            }
        }
        let conflicting = Action::ALL
            .into_iter()
            .filter(|a| {
                result.binding(*a).is_some_and(|b| {
                    Action::ALL
                        .into_iter()
                        .any(|other| other != *a && result.binding(other) == Some(b))
                })
            })
            .collect::<Vec<_>>();
        for action in conflicting {
            result.overrides.insert(action, None);
        }
        result
    }
    pub fn serialize(&self) -> String {
        self.overrides
            .iter()
            .map(|(action, b)| {
                format!(
                    "shortcut.{}={}\n",
                    action.id(),
                    b.map_or_else(|| "none".into(), Binding::encode)
                )
            })
            .collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_are_unique_and_valid() {
        let defaults = Shortcuts::default();
        for action in Action::ALL {
            if let Some(b) = defaults.binding(action) {
                assert_eq!(b.validate(), Ok(()));
                assert_eq!(defaults.action(b), Some(action));
            }
        }
    }
    #[test]
    fn overrides_clear_conflict_and_roundtrip() {
        let mut shortcuts = Shortcuts::default();
        let key = Action::Mute.default_binding();
        assert!(shortcuts.set(Action::MicMute, key).is_err());
        shortcuts.set(Action::Mute, None).unwrap();
        shortcuts.set(Action::MicMute, key).unwrap();
        assert_eq!(Shortcuts::parse(&shortcuts.serialize()), shortcuts);
        assert_eq!(shortcuts.action(key.unwrap()), Some(Action::MicMute));
    }
    #[test]
    fn bad_and_duplicate_config_never_runs_two_actions() {
        let s = Shortcuts::parse("shortcut.mute=1008ff13:0\nshortcut.lock=garbage\n");
        assert_eq!(s.binding(Action::Mute), None);
        assert_eq!(s.binding(Action::VolumeUp), None);
        assert_eq!(s.binding(Action::Lock), Action::Lock.default_binding());
        assert!(Binding::new(0x61, 0).validate().is_err());
        assert!(Binding::new(0xffbe, 6).validate().is_err());
        assert_eq!(Binding::new(0x4c, 8), Binding::new(0x6c, 8));
    }
}
