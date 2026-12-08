#![allow(dead_code)]

use gtk::cairo::Context;

#[derive(Clone, Copy)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

impl Color {
    pub fn set(self, context: &Context) {
        context.set_source_rgba(
            self.0 as f64 / 255.0,
            self.1 as f64 / 255.0,
            self.2 as f64 / 255.0,
            self.3 as f64 / 255.0,
        );
    }

    fn css(self) -> String {
        if self.3 == 255 {
            format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
        } else {
            format!(
                "rgba({}, {}, {}, {:.3})",
                self.0,
                self.1,
                self.2,
                self.3 as f64 / 255.0
            )
        }
    }
}

pub const CANVAS: Color = Color(14, 16, 20, 255);
pub const SURFACE: Color = Color(21, 24, 30, 255);
pub const SURFACE_RAISED: Color = Color(30, 34, 41, 255);
pub const SURFACE_SOFT: Color = Color(40, 44, 52, 255);
pub const TEXT: Color = Color(244, 241, 234, 255);
pub const TEXT_MUTED: Color = Color(176, 181, 190, 255);
pub const BORDER: Color = Color(79, 86, 97, 255);
pub const ACCENT: Color = Color(237, 169, 86, 255);
pub const ACCENT_SOFT: Color = Color(94, 68, 42, 255);
pub const SUCCESS: Color = Color(101, 202, 151, 255);
pub const WARNING: Color = Color(246, 190, 82, 255);
pub const ERROR: Color = Color(236, 103, 103, 255);
pub const SCRIM: Color = Color(4, 5, 6, 184);
pub const FOCUS: Color = Color(255, 211, 133, 255);

pub const RADIUS_SMALL: f64 = 8.0;
pub const RADIUS_MEDIUM: f64 = 14.0;
pub const SPACE_1: f64 = 4.0;
pub const SPACE_2: f64 = 8.0;
pub const SPACE_3: f64 = 12.0;
pub const SPACE_4: f64 = 16.0;
pub const SPACE_6: f64 = 24.0;
pub const SPACE_8: f64 = 32.0;
pub const RAIL_WIDTH: i32 = 72;
pub const CONTROL_TARGET: i32 = 44;
pub const STROKE_HAIRLINE: f64 = 1.0;
pub const STROKE_SELECTION: f64 = 2.0;
pub const STROKE_FOCUS: f64 = 3.0;

pub const TYPE_CAPTION: f64 = 14.0;
pub const TYPE_BODY_SMALL: f64 = 15.0;
pub const TYPE_BODY: f64 = 16.0;
pub const TYPE_LABEL: f64 = 17.0;
pub const TYPE_LABEL_STRONG: f64 = 18.0;
pub const TYPE_HEADING: f64 = 19.0;
pub const TYPE_TITLE: f64 = 20.0;
pub const TYPE_SECTION: f64 = 22.0;
pub const TYPE_HEADLINE: f64 = 24.0;
pub const TYPE_DIALOG_TITLE: f64 = 25.0;
pub const TYPE_DISPLAY: f64 = 34.0;
pub const TYPE_HERO: f64 = 46.0;

pub const MOTION_REDUCED_MS: u64 = 80;
pub const MOTION_CONTROL_MS: u64 = 120;
pub const MOTION_STATUS_MS: u64 = 140;
pub const MOTION_EXIT_MS: u64 = 160;
pub const MOTION_ENTER_MS: u64 = 180;

pub fn stylesheet() -> String {
    format!(
        "window {{ background: {}; color: {}; }}\n\
         .outpost-toolbar {{ background: {}; padding: {}px {}px; }}\n\
         button, checkbutton {{ min-height: {}px; border-radius: {}px; }}\n\
         button.suggested-action {{ background: {}; color: {}; }}\n\
         button:focus, checkbutton:focus, dropdown:focus {{ outline: {}px solid {}; }}\n\
         .outpost-caption {{ color: {}; }}",
        CANVAS.css(),
        TEXT.css(),
        SURFACE.css(),
        SPACE_2,
        SPACE_3,
        CONTROL_TARGET,
        RADIUS_SMALL,
        ACCENT.css(),
        CANVAS.css(),
        STROKE_SELECTION,
        FOCUS.css(),
        TEXT_MUTED.css(),
    )
}
