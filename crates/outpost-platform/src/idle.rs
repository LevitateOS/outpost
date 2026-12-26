//! Shared, bounded global idle and hot-corner preferences.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CornerAction {
    #[default]
    None,
    Lock,
    Saver,
    InhibitSaver,
    InhibitSleep,
    InhibitAll,
    Overview,
    Settings,
}
impl CornerAction {
    pub const ALL: [Self; 8] = [
        Self::None,
        Self::Lock,
        Self::Saver,
        Self::InhibitSaver,
        Self::InhibitSleep,
        Self::InhibitAll,
        Self::Overview,
        Self::Settings,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Lock => "lock",
            Self::Saver => "screensaver",
            Self::InhibitSaver => "inhibit-saver-lock",
            Self::InhibitSleep => "inhibit-sleep",
            Self::InhibitAll => "inhibit-all",
            Self::Overview => "overview",
            Self::Settings => "settings",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "No action",
            Self::Lock => "Lock screen",
            Self::Saver => "Activate screen saver",
            Self::InhibitSaver => "Disable screen saver and automatic lock",
            Self::InhibitSleep => "Disable sleep",
            Self::InhibitAll => "Disable screen saver, lock and sleep",
            Self::Overview => "Show Overview",
            Self::Settings => "Open Global Settings",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.id() == s)
    }
    pub fn inhibits_saver(self) -> bool {
        matches!(self, Self::InhibitSaver | Self::InhibitAll)
    }
    pub fn inhibits_sleep(self) -> bool {
        matches!(self, Self::InhibitSleep | Self::InhibitAll)
    }
}
pub const CORNERS: [(&str, &str); 4] = [
    ("top-left", "Top left"),
    ("top-right", "Top right"),
    ("bottom-left", "Bottom left"),
    ("bottom-right", "Bottom right"),
];
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Settings {
    pub corners: [CornerAction; 4],
    pub dwell_seconds: u32,
    pub display_sleep_seconds: Option<u32>,
    pub sleep_ac_seconds: Option<u32>,
    pub sleep_battery_seconds: Option<u32>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            corners: [CornerAction::None; 4],
            dwell_seconds: 2,
            display_sleep_seconds: Some(1800),
            sleep_ac_seconds: None,
            sleep_battery_seconds: Some(600),
        }
    }
}
pub fn timeout(s: &str) -> Option<Option<u32>> {
    if s == "never" {
        return Some(None);
    }
    s.parse::<u32>()
        .ok()
        .filter(|n| (60..=14400).contains(n))
        .map(Some)
}
pub fn timeout_label(n: Option<u32>) -> String {
    n.map_or_else(|| "never".into(), |n| n.to_string())
}
impl Settings {
    pub fn parse(text: &str) -> Self {
        let mut result = Self::default();
        for line in text.lines() {
            if let Some((key, value)) = line.split_once('=') {
                let _ = result.set(key.trim(), value.trim());
            }
        }
        result
    }
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), &'static str> {
        match key {
            "hot-corner-dwell-seconds" => {
                self.dwell_seconds = value
                    .parse::<u32>()
                    .ok()
                    .filter(|n| (0..=30).contains(n))
                    .ok_or("Choose a dwell time from 0 to 30 seconds.")?
            }
            "display-sleep-seconds" => {
                self.display_sleep_seconds = timeout(value).ok_or("Invalid display timeout.")?
            }
            "sleep-ac-seconds" => {
                self.sleep_ac_seconds = timeout(value).ok_or("Invalid sleep timeout.")?
            }
            "sleep-battery-seconds" => {
                self.sleep_battery_seconds = timeout(value).ok_or("Invalid sleep timeout.")?
            }
            _ => {
                let corner = key
                    .strip_prefix("hot-corner.")
                    .and_then(|id| CORNERS.iter().position(|(c, _)| *c == id))
                    .ok_or("Unknown idle setting.")?;
                self.corners[corner] =
                    CornerAction::parse(value).ok_or("Unknown corner action.")?;
            }
        }
        Ok(())
    }
    pub fn serialize(&self) -> String {
        let mut text = format!(
            "hot-corner-dwell-seconds={}\ndisplay-sleep-seconds={}\nsleep-ac-seconds={}\nsleep-battery-seconds={}\n",
            self.dwell_seconds,
            timeout_label(self.display_sleep_seconds),
            timeout_label(self.sleep_ac_seconds),
            timeout_label(self.sleep_battery_seconds)
        );
        for ((id, _), action) in CORNERS.iter().zip(self.corners) {
            text.push_str(&format!("hot-corner.{id}={}\n", action.id()));
        }
        text
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_bounds_and_roundtrip() {
        let mut s = Settings::default();
        assert_eq!(s.dwell_seconds, 2);
        assert_eq!(s.display_sleep_seconds, Some(1800));
        assert_eq!(s.sleep_ac_seconds, None);
        assert_eq!(s.sleep_battery_seconds, Some(600));
        s.set("hot-corner.top-left", "inhibit-sleep").unwrap();
        s.set("hot-corner.bottom-right", "lock").unwrap();
        s.set("hot-corner-dwell-seconds", "5").unwrap();
        s.set("sleep-battery-seconds", "never").unwrap();
        assert_eq!(Settings::parse(&s.serialize()), s);
        s.set("hot-corner-dwell-seconds", "0").unwrap();
        assert_eq!(s.dwell_seconds, 0);
        assert_eq!(Settings::parse(&s.serialize()), s);
        for (key, val) in [
            ("hot-corner-dwell-seconds", "31"),
            ("hot-corner-dwell-seconds", "-1"),
            ("sleep-ac-seconds", "-1"),
            ("sleep-ac-seconds", "14401"),
            ("hot-corner.top-left", "unlock"),
        ] {
            let before = s.clone();
            assert!(s.set(key, val).is_err());
            assert_eq!(s, before);
        }
    }
}
