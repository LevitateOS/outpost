//! Rendering only. Invalid overrides fall back to the packaged theme.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Theme {
    pub steel: u32,
    pub rim: u32,
    pub bed: u32,
    pub power: u32,
    pub idle: u32,
    pub segments: u32,
    pub highlight: u32,
}
impl Theme {
    pub fn load() -> Self {
        let mut base = Self {
            steel: 0,
            rim: 0,
            bed: 0,
            power: 0,
            idle: 0,
            segments: 8,
            highlight: 14,
        };
        base.apply(include_str!("../data/reactor.theme"))
            .expect("invalid bundled reactor theme");
        if let Some(path) = std::env::var_os("OUTPOST_PINBALL_REACTOR_THEME") {
            let mut custom = base.clone();
            if let Ok(text) = std::fs::read_to_string(path)
                && custom.apply(&text).is_some()
            {
                return custom;
            }
            eprintln!("Cannot read bumper theme or invalid setting, using defaults");
        }
        base
    }
    fn apply(&mut self, text: &str) -> Option<()> {
        for line in text
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('#'))
        {
            let (key, value) = line.split_once('=')?;
            let v = value.trim();
            let rgb = || {
                if v.len() == 6 {
                    u32::from_str_radix(v, 16).ok()
                } else {
                    None
                }
            };
            match key.trim() {
                "steel" => self.steel = rgb()?,
                "rim" => self.rim = rgb()?,
                "bed" => self.bed = rgb()?,
                "power" => self.power = rgb()?,
                "idle" => self.idle = rgb()?,
                "segments" | "blades" => {
                    self.segments = v.parse().ok().filter(|n| (3..=16).contains(n))?
                }
                "highlight" | "glass" => self.highlight = v.parse().ok().filter(|n| *n <= 60)?,
                _ => return None,
            }
        }
        Some(())
    }
}
#[test]
fn reactor_palette_overrides() {
    let mut t = Theme::load();
    t.apply("rim=ff33aa\nsegments=6\nhighlight=20").unwrap();
    assert_eq!((t.rim, t.segments, t.highlight), (0xff33aa, 6, 20));
    for bad in ["segments=0", "highlight=98", "bed=zzzzzz", "radius=40"] {
        assert!(t.apply(bad).is_none());
    }
}
