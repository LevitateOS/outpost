//! Shared semantic design tokens for every production Outpost surface.

#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

impl Color {
    pub fn css(self) -> String {
        if self.3 == 255 {
            format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
        } else {
            format!(
                "rgba({}, {}, {}, {:.3})",
                self.0,
                self.1,
                self.2,
                f64::from(self.3) / 255.0
            )
        }
    }

    pub const fn as_srgba_f32(self) -> [f32; 4] {
        [
            self.0 as f32 / 255.0,
            self.1 as f32 / 255.0,
            self.2 as f32 / 255.0,
            self.3 as f32 / 255.0,
        ]
    }
}

pub const CANVAS: Color = Color(14, 16, 20, 255);
pub const SURFACE: Color = Color(21, 24, 30, 255);
pub const SURFACE_RAISED: Color = Color(30, 34, 41, 255);
pub const TEXT: Color = Color(244, 241, 234, 255);
pub const TEXT_MUTED: Color = Color(176, 181, 190, 255);
pub const BORDER: Color = Color(79, 86, 97, 255);
pub const ACCENT: Color = Color(237, 169, 86, 255);
pub const ACCENT_SOFT: Color = Color(94, 68, 42, 255);
pub const FOCUS: Color = Color(255, 211, 133, 255);

pub const RADIUS_SMALL: i32 = 8;
pub const SPACE_2: i32 = 8;
pub const SPACE_3: i32 = 12;
pub const RAIL_WIDTH: i32 = 72;
pub const CONTROL_TARGET: i32 = 44;
pub const STROKE_SELECTION: i32 = 2;

pub fn shell_stylesheet() -> String {
    format!(
        "window {{ background: {}; color: {}; }}\n\
         .outpost-rail {{ background: {}; padding: {}px; }}\n\
         .outpost-mark {{ color: {}; font-size: 20px; font-weight: 700; }}\n\
         button, checkbutton {{ min-width: {}px; min-height: {}px; padding: 0; border-radius: {}px; }}\n\
         .outpost-rail button, .outpost-rail button:hover, .outpost-rail button:focus, .outpost-rail button:focus-visible, .outpost-rail button:active, .outpost-rail button:checked {{ border: none; outline: none; box-shadow: none; }}\n\
         button.active, checkbutton:checked {{ background: {}; color: {}; }}\n\
         checkbutton:focus {{ outline: {}px solid {}; }}\n\
         .outpost-empty {{ background: {}; }}\n\
         .outpost-empty-mark {{ color: {}; font-size: 46px; }}\n\
         .outpost-empty-title {{ color: {}; font-size: 24px; font-weight: 700; }}\n\
         .outpost-status {{ color: {}; font-size: 11px; }}",
        CANVAS.css(),
        TEXT.css(),
        SURFACE.css(),
        SPACE_2,
        ACCENT.css(),
        CONTROL_TARGET,
        CONTROL_TARGET,
        RADIUS_SMALL,
        ACCENT_SOFT.css(),
        TEXT.css(),
        STROKE_SELECTION,
        FOCUS.css(),
        CANVAS.css(),
        ACCENT.css(),
        TEXT.css(),
        TEXT_MUTED.css(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stylesheet_resolves_semantic_tokens() {
        let css = shell_stylesheet();
        assert!(css.contains(&SURFACE.css()));
        assert!(css.contains(&ACCENT.css()));
        assert!(!css.contains("var("));
    }

    #[test]
    fn rail_buttons_never_draw_focus_or_state_borders() {
        let css = shell_stylesheet();
        assert!(css.contains(".outpost-rail button:focus-visible"));
        assert!(css.contains("border: none; outline: none; box-shadow: none"));
        assert!(!css.contains("button:focus, checkbutton:focus"));
    }
}
