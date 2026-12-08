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
pub const RADIUS_PANEL: i32 = 18;
pub const SPACE_2: i32 = 8;
pub const SPACE_3: i32 = 12;
pub const SPACE_4: i32 = 16;
pub const SPACE_6: i32 = 24;
pub const RAIL_WIDTH: i32 = 56;
pub const CONTROL_TARGET: i32 = 44;
pub const PANEL_WIDTH: i32 = 760;
pub const PANEL_HEIGHT: i32 = 700;
pub const STROKE_SELECTION: i32 = 2;

pub fn shell_stylesheet() -> String {
    format!(
        "window {{ background: {}; color: {}; }}\n\
         .outpost-rail {{ background: {}; padding: {}px 6px; }}\n\
         button, checkbutton {{ min-width: {}px; min-height: {}px; padding: 0; border-radius: {}px; }}\n\
         .outpost-rail button, .outpost-rail button:hover, .outpost-rail button:focus, .outpost-rail button:focus-visible, .outpost-rail button:active, .outpost-rail button:checked {{ border: none; outline: none; box-shadow: none; }}\n\
         .outpost-rail button {{ background: transparent; color: {}; }}\n\
         .outpost-rail button:hover {{ background: {}; }}\n\
         button.active, checkbutton:checked {{ background: {}; color: {}; }}\n\
         checkbutton:focus {{ outline: {}px solid {}; }}\n\
         popover.outpost-panel > contents {{ background: {}; border: 1px solid {}; border-radius: {}px; padding: 0; box-shadow: 0 18px 50px rgba(0, 0, 0, 0.48); }}\n\
         .outpost-panel-content {{ padding: {}px; }}\n\
         .outpost-panel-title {{ color: {}; font-size: 32px; font-weight: 700; }}\n\
         .outpost-panel-subtitle {{ color: {}; font-size: 13px; }}\n\
         .outpost-section-title {{ color: {}; font-size: 16px; font-weight: 700; }}\n\
         .outpost-card {{ background: {}; border: 1px solid {}; border-radius: {}px; padding: {}px; }}\n\
         .outpost-card:hover {{ background: {}; border-color: {}; }}\n\
         .outpost-card-title {{ color: {}; font-size: 15px; font-weight: 600; }}\n\
         .outpost-card-detail {{ color: {}; font-size: 12px; }}\n\
         .outpost-divider {{ background: {}; min-height: 1px; }}\n\
         .outpost-empty {{ background: {}; }}\n\
         .outpost-empty-mark {{ color: {}; font-size: 46px; }}\n\
         .outpost-empty-title {{ color: {}; font-size: 24px; font-weight: 700; }}\n\
         .outpost-status {{ color: {}; font-size: 11px; }}",
        CANVAS.css(),
        TEXT.css(),
        SURFACE.css(),
        SPACE_2,
        CONTROL_TARGET,
        CONTROL_TARGET,
        RADIUS_SMALL,
        TEXT.css(),
        SURFACE_RAISED.css(),
        ACCENT_SOFT.css(),
        TEXT.css(),
        STROKE_SELECTION,
        FOCUS.css(),
        SURFACE.css(),
        BORDER.css(),
        RADIUS_PANEL,
        SPACE_6,
        TEXT.css(),
        TEXT_MUTED.css(),
        TEXT.css(),
        SURFACE_RAISED.css(),
        BORDER.css(),
        RADIUS_SMALL,
        SPACE_4,
        ACCENT_SOFT.css(),
        ACCENT.css(),
        TEXT.css(),
        TEXT_MUTED.css(),
        BORDER.css(),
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
