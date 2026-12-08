#![allow(dead_code)]

use gtk::cairo::Context;

#[derive(Clone, Copy)]
pub struct Color(pub f64, pub f64, pub f64, pub f64);

impl Color {
    pub fn set(self, context: &Context) {
        context.set_source_rgba(self.0, self.1, self.2, self.3);
    }
}

pub const CANVAS: Color = Color(0.055, 0.063, 0.078, 1.0);
pub const SURFACE: Color = Color(0.082, 0.094, 0.116, 1.0);
pub const SURFACE_RAISED: Color = Color(0.118, 0.133, 0.160, 1.0);
pub const SURFACE_SOFT: Color = Color(0.155, 0.172, 0.202, 1.0);
pub const TEXT: Color = Color(0.957, 0.945, 0.918, 1.0);
pub const TEXT_MUTED: Color = Color(0.690, 0.710, 0.745, 1.0);
pub const BORDER: Color = Color(0.310, 0.337, 0.380, 1.0);
pub const ACCENT: Color = Color(0.929, 0.663, 0.337, 1.0);
pub const ACCENT_SOFT: Color = Color(0.370, 0.267, 0.165, 1.0);
pub const SUCCESS: Color = Color(0.397, 0.792, 0.594, 1.0);
pub const WARNING: Color = Color(0.965, 0.746, 0.322, 1.0);
pub const ERROR: Color = Color(0.925, 0.404, 0.404, 1.0);
pub const SCRIM: Color = Color(0.015, 0.018, 0.024, 0.72);
pub const FOCUS: Color = Color(1.0, 0.828, 0.520, 1.0);

pub const RADIUS_SMALL: f64 = 8.0;
pub const RADIUS_MEDIUM: f64 = 14.0;
pub const SPACE_1: f64 = 4.0;
pub const SPACE_2: f64 = 8.0;
pub const SPACE_3: f64 = 12.0;
pub const SPACE_4: f64 = 16.0;
pub const SPACE_6: f64 = 24.0;
pub const SPACE_8: f64 = 32.0;
pub const RAIL_WIDTH: i32 = 72;

pub fn stylesheet() -> String {
    String::from(
        "window { background: #0e1014; color: #f4f1ea; }\n\
         .outpost-toolbar { background: #15181e; padding: 8px 12px; }\n\
         button, checkbutton { min-height: 34px; border-radius: 8px; }\n\
         button.suggested-action { background: #edaa56; color: #17130d; }\n\
         button:focus, checkbutton:focus, dropdown:focus { outline: 2px solid #ffd485; }\n\
         .outpost-caption { color: #b0b5be; }",
    )
}
