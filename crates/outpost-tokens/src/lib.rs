//! Shared semantic design tokens for every production Outpost surface.

#![forbid(unsafe_code)]

use std::{env, ffi::OsString, path::PathBuf};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Appearance {
    Dark,
    Light,
}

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

pub const CANVAS: Color = Color(10, 15, 17, 255);
pub const RAIL: Color = Color(22, 27, 31, 246);
pub const RAIL_EDGE: Color = Color(5, 7, 8, 235);
pub const SURFACE: Color = Color(24, 31, 33, 255);
pub const SURFACE_RAISED: Color = Color(255, 255, 255, 12);
pub const TEXT: Color = Color(225, 216, 206, 255);
pub const TEXT_MUTED: Color = Color(174, 168, 161, 255);
pub const BORDER: Color = Color(255, 255, 255, 44);
pub const BORDER_STRONG: Color = Color(151, 163, 158, 196);
pub const ACCENT: Color = Color(247, 175, 71, 255);
pub const ACCENT_SUBTLE: Color = Color(247, 175, 71, 150);
pub const ACCENT_SOFT: Color = Color(81, 55, 28, 230);
pub const FOCUS: Color = Color(255, 198, 107, 255);
pub const FOCUS_BORDER: Color = Color(191, 133, 48, 255);

pub const GTK_THEME_NAME: &str = "Outpost";
pub const GTK_THEME_LIGHT_NAME: &str = "Outpost-Light";
pub fn runtime_dir() -> PathBuf {
    runtime_dir_from(env::var_os("XDG_RUNTIME_DIR"))
}

pub fn runtime_dir_from(value: Option<OsString>) -> PathBuf {
    value
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        // Compatibility for host-only tests and the temporary direct-session
        // unit. OLM always supplies the authenticated account's runtime dir.
        .unwrap_or_else(|| PathBuf::from("/run/user/1000"))
}

pub fn runtime_path(name: &str) -> PathBuf {
    runtime_dir().join(name)
}

pub fn gtk_theme_data_dir() -> PathBuf {
    runtime_path("outpost-theme")
}

pub const fn gtk_theme_name(appearance: Appearance) -> &'static str {
    match appearance {
        Appearance::Dark => GTK_THEME_NAME,
        Appearance::Light => GTK_THEME_LIGHT_NAME,
    }
}

pub const RADIUS_SMALL: i32 = 8;
pub const RADIUS_PANEL: i32 = 15;
pub const SPACE_2: i32 = 8;
pub const SPACE_3: i32 = 12;
pub const SPACE_4: i32 = 16;
pub const SPACE_6: i32 = 24;
pub const RAIL_WIDTH: i32 = 64;
pub const CONTROL_TARGET: i32 = 44;
pub const STATUS_CONTROL_TARGET: i32 = 28;
pub const STATUS_ICON_SIZE: i32 = 18;
pub const STATUS_CLUSTER_SPACING: i32 = 2;
pub const STATUS_POPUP_MIN_WIDTH: i32 = 264;
pub const PANEL_WIDTH: i32 = 853;
pub const PANEL_HEIGHT: i32 = 638;
pub const PANEL_OUTPUT_PERCENT: i32 = 80;
pub const PANEL_RAIL_GAP: i32 = 8;
pub const PANEL_PADDING: i32 = 36;
pub const STROKE_SELECTION: i32 = 2;
pub const APPLICATION_HEADER_HEIGHT: i32 = 36;
pub const APPLICATION_HEADER_CONTROL: i32 = 26;

/// Shared styling for destructive confirmation and unsaved-work alerts.
pub fn alert_stylesheet() -> String {
    format!(
        ".outpost-alert-window {{ background: transparent; }}\n\
         .outpost-alert-surface {{ min-width: 420px; padding: 24px; border: 1px solid {}; border-radius: 12px; background: {}; box-shadow: 0 16px 42px rgba(0, 0, 0, 0.42); }}\n\
         .outpost-alert-kicker {{ color: {}; font-size: 10px; font-weight: 700; letter-spacing: 1.5px; }}\n\
         .outpost-alert-title {{ color: {}; font-size: 18px; font-weight: 700; }}\n\
         .outpost-alert-detail {{ color: {}; font-size: 13px; }}\n\
         .outpost-alert-documents {{ margin-top: 2px; padding: 10px 12px; color: {}; font-size: 12px; background: rgba(255, 255, 255, 0.035); border-radius: 7px; }}\n\
         .outpost-alert-actions {{ margin-top: 8px; }}\n\
         button.outpost-alert-action {{ min-height: 34px; padding: 0 14px; border: 1px solid {}; border-radius: 8px; background: rgba(255, 255, 255, 0.045); color: {}; box-shadow: none; }}\n\
         button.outpost-alert-action:hover {{ background: rgba(255, 255, 255, 0.085); border-color: {}; }}\n\
         button.outpost-alert-action.destructive-action {{ color: #ffb4ab; }}\n\
         button.outpost-alert-action.suggested-action {{ background: {}; border-color: {}; color: #17130e; font-weight: 700; }}\n\
         button.outpost-alert-action.suggested-action:hover {{ background: {}; }}",
        BORDER.css(),
        SURFACE.css(),
        TEXT_MUTED.css(),
        TEXT.css(),
        TEXT_MUTED.css(),
        TEXT.css(),
        BORDER.css(),
        TEXT.css(),
        ACCENT_SUBTLE.css(),
        ACCENT.css(),
        ACCENT.css(),
        FOCUS.css(),
    )
}

pub const fn workflow_panel_height(output_height: i32) -> i32 {
    let output_limit = output_height.saturating_mul(PANEL_OUTPUT_PERCENT) / 100;
    let pixel_limit = PANEL_HEIGHT + 2;
    if output_limit < pixel_limit {
        if output_limit < 1 { 1 } else { output_limit }
    } else {
        pixel_limit
    }
}

pub fn shell_stylesheet() -> String {
    format!(
        "@define-color outpost_panel_surface #181f21;\n\
         @define-color outpost_panel_border rgba(255, 255, 255, 0.17);\n\
         window, window.background, window.popup, popover, popover.background {{ background: transparent; color: {}; font-family: Inter, Cantarell, sans-serif; }}\n\
         .outpost-rail {{ background: {}; padding: 14px 5px 10px 5px; }}\n\
         button, checkbutton {{ min-width: {}px; min-height: {}px; padding: 0; border-radius: {}px; }}\n\
         .outpost-rail button, .outpost-rail button:hover, .outpost-rail button:focus, .outpost-rail button:focus-visible, .outpost-rail button:active, .outpost-rail button:checked {{ border: none; outline: none; box-shadow: none; }}\n\
         .outpost-rail button {{ background: transparent; color: {}; }}\n\
         .outpost-rail image {{ -gtk-icon-size: 24px; }}\n\
         .outpost-status-cluster {{ margin-top: 0; margin-bottom: 0; }}\n\
         .outpost-status-tray {{ min-width: 36px; padding: 5px 3px; border: 1px solid rgba(255, 255, 255, 0.13); border-radius: 12px; background: rgba(255, 255, 255, 0.052); box-shadow: inset 1px 1px rgba(255, 255, 255, 0.035), inset -1px -1px rgba(0, 0, 0, 0.44); }}\n\
         .outpost-rail button.outpost-status-button {{ min-width: {}px; min-height: {}px; padding: 0; margin: 0; }}\n\
         .outpost-rail button.outpost-status-button image {{ -gtk-icon-size: {}px; }}\n\
         .outpost-rail button.outpost-power-button {{ min-width: 40px; min-height: 40px; margin-top: 6px; margin-left: 0; margin-right: 0; padding: 0; border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 20px; background: rgba(255, 255, 255, 0.075); box-shadow: inset 0 1px rgba(255, 255, 255, 0.035); }}\n\
         .outpost-rail button.outpost-power-button:hover {{ background: rgba(247, 175, 71, 0.16); border-color: rgba(247, 175, 71, 0.25); box-shadow: 0 0 10px rgba(247, 175, 71, 0.20); }}\n\
         .outpost-rail button.outpost-power-button image {{ -gtk-icon-size: 21px; }}\n\
         .outpost-rail button.outpost-date-button, .outpost-rail button.outpost-date-button:focus, .outpost-rail button.outpost-date-button:focus-visible, .outpost-rail button.outpost-date-button:active {{ background: transparent; border: none; border-radius: 8px; padding: 4px 2px; }}\n\
         .outpost-rail button.outpost-date-button:hover {{ background: rgba(255, 255, 255, 0.055); }}\n\
         .outpost-date-day {{ color: {}; font-size: 11px; font-weight: 650; }}\n\
         .outpost-date-time {{ color: {}; font-size: 14px; font-weight: 650; font-feature-settings: 'tnum'; }}\n\
         .outpost-clock-format-row {{ margin: 1px 0 4px 0; }}\n\
         .outpost-clock-format-row .outpost-segmented button {{ min-width: 62px; min-height: 26px; font-size: 11px; }}\n\
         .outpost-rail button:hover {{ background: rgba(255, 255, 255, 0.055); }}\n\
         .outpost-rail button.outpost-running-window.minimized {{ opacity: 0.46; }}\n\
         .outpost-rail button.outpost-running-window.minimized:hover {{ opacity: 0.72; }}\n\
         .outpost-rail button:checked {{ background: {}; color: {}; }}\n\
         button.active, checkbutton:checked {{ background: {}; color: {}; }}\n\
         checkbutton:focus {{ outline: {}px solid {}; }}\n\
         popover.outpost-panel > arrow {{ opacity: 0; min-width: 0; min-height: 0; border: none; }}\n\
         popover.outpost-panel > contents {{ background: transparent; border: none; border-radius: 0; padding: 0; box-shadow: none; }}\n\
         popover.outpost-status-popover > arrow {{ opacity: 0; min-width: 0; min-height: 0; border: none; }}\n\
         popover.outpost-status-popover > contents {{ background: transparent; border: none; padding: 0; box-shadow: none; }}\n\
         .outpost-status-surface {{ min-width: 316px; background-color: @outpost_panel_surface; color: {}; border: 1px solid @outpost_panel_border; border-radius: 12px; padding: 12px; }}\n\
         .outpost-status-content {{ border-spacing: 7px; }}\n\
         .outpost-status-header {{ border-spacing: 2px; }}\n\
         .outpost-status-title {{ color: {}; font-size: 14px; font-weight: 700; }}\n\
         .outpost-status-surface .outpost-panel-subtitle {{ font-size: 10px; }}\n\
         .outpost-status-value {{ color: {}; font-size: 20px; font-weight: 650; }}\n\
         .outpost-status-action {{ min-height: 32px; padding: 0 10px; border-radius: 8px; background: rgba(255, 255, 255, 0.045); border: 1px solid rgba(255, 255, 255, 0.17); box-shadow: none; }}\n\
         .outpost-status-secondary {{ min-height: 28px; padding: 0 9px; font-size: 11px; }}\n\
         .outpost-status-action:hover {{ background: rgba(247, 175, 71, 0.14); border-color: rgba(247, 175, 71, 0.58); }}\n\
         .outpost-status-action.destructive-action {{ color: #ffb4ab; }}\n\
         .outpost-clipboard-panel {{ min-width: 316px; }}\n\
         .outpost-clipboard-history {{ border-top: 1px solid rgba(255, 255, 255, 0.10); }}\n\
         .outpost-clipboard-entry {{ min-height: 44px; padding: 3px 0; background: transparent; border: none; border-bottom: 1px solid rgba(255, 255, 255, 0.10); border-radius: 0; box-shadow: none; }}\n\
         .outpost-clipboard-entry:hover {{ background: rgba(255, 255, 255, 0.045); }}\n\
         .outpost-clipboard-entry.active {{ background: rgba(247, 175, 71, 0.14); box-shadow: inset 3px 0 #f7af47; }}\n\
         .outpost-clipboard-delete {{ min-width: 30px; min-height: 30px; padding: 0; color: #ffb4ab; background: transparent; border: none; border-radius: 15px; box-shadow: none; }}\n\
         .outpost-clipboard-delete:hover {{ background: rgba(255, 180, 171, 0.12); }}\n\
         .outpost-clipboard-title {{ color: {}; font-size: 11px; font-weight: 600; }}\n\
         .outpost-clipboard-detail {{ color: {}; font-size: 9px; }}\n\
         .outpost-clipboard-check {{ min-width: 16px; color: #f7af47; }}\n\
         .outpost-clipboard-thumbnail {{ min-width: 28px; min-height: 28px; padding: 2px; background: rgba(255, 255, 255, 0.055); border-radius: 5px; }}\n\
         .outpost-status-surface calendar {{ background: transparent; color: {}; border: none; }}\n\
         .outpost-status-surface calendar button {{ min-width: 28px; min-height: 28px; padding: 0; }}\n\
         .outpost-panel-surface {{ background-color: @outpost_panel_surface; background-image: none; border: 1px solid @outpost_panel_border; border-radius: {}px; }}\n\
         .outpost-panel-content {{ color: {}; padding: 24px {}px 28px {}px; }}\n\
         .outpost-panel-content.outpost-wide-panel {{ padding-right: 28px; padding-bottom: 28px; }}\n\
         .outpost-panel-content.outpost-settings-panel {{ padding-right: 0; padding-bottom: 0; border-spacing: 14px; }}\n\
         scrolledwindow.outpost-settings-scroll undershoot, scrolledwindow.outpost-settings-scroll overshoot {{ background: none; box-shadow: none; }}\n\
         .outpost-panel-content.outpost-files-panel {{ padding: 0; border-spacing: 0; }}\n\
         .outpost-files-toolbar {{ min-height: 32px; padding: 2px 6px; background: rgba(255, 255, 255, 0.025); border-bottom: 1px solid rgba(255, 255, 255, 0.12); }}\n\
         .outpost-files-toolbar-title {{ font-size: 15px; font-weight: 700; margin-right: 2px; }}\n\
         .outpost-files-toolbar button.outpost-files-navigation {{ min-width: 26px; min-height: 26px; padding: 0; background: transparent; border: none; box-shadow: none; }}\n\
         .outpost-files-toolbar button.outpost-files-navigation image {{ -gtk-icon-size: 16px; }}\n\
         entry.outpost-path, entry.outpost-files-search, .outpost-files-search {{ min-height: 24px; padding: 0 7px; border-radius: 0; font-size: 13px; }}\n\
         popover.outpost-path-suggestions-popover > contents {{ padding: 3px; background: #181f21; border: 1px solid rgba(255, 255, 255, 0.17); border-radius: 7px; box-shadow: 0 8px 22px rgba(0, 0, 0, 0.34); }}\n\
         .outpost-path-suggestions {{ min-width: 420px; }}\n\
         button.outpost-path-suggestion {{ min-height: 26px; padding: 0 8px; background: transparent; border: none; border-radius: 4px; box-shadow: none; text-align: left; }}\n\
         button.outpost-path-suggestion:hover {{ background: rgba(247, 175, 71, 0.14); }}\n\
         .outpost-files-sidebar {{ min-width: 174px; padding: 7px 6px; background: rgba(7, 10, 11, 0.20); border-right: 1px solid rgba(255, 255, 255, 0.10); }}\n\
         .outpost-files-places-title {{ color: #a59f98; font-size: 10px; font-weight: 700; letter-spacing: 0.8px; padding: 2px 8px 5px 8px; }}\n\
         .outpost-files-list {{ background: rgba(7, 10, 11, 0.08); }}\n\
         columnview.outpost-files-column-view {{ background: rgba(7, 10, 11, 0.08); color: #f0e7dd; font-size: 13px; }}\n\
         columnview.outpost-files-column-view header button {{ min-height: 28px; padding: 0 8px; color: #c5beb5; background: rgba(255, 255, 255, 0.025); border: none; border-right: 1px solid rgba(255, 255, 255, 0.08); border-radius: 0; box-shadow: none; font-size: 12px; }}\n\
         columnview.outpost-files-column-view header button:hover {{ color: #fffaf4; background: rgba(247, 175, 71, 0.09); }}\n\
         columnview.outpost-files-column-view row {{ min-height: 34px; }}\n\
         columnview.outpost-files-column-view cell {{ padding: 0 8px; }}\n\
         .outpost-files-footer {{ min-height: 34px; padding: 2px 8px; background: rgba(255, 255, 255, 0.025); border-top: 1px solid rgba(255, 255, 255, 0.10); }}\n\
         .outpost-files-bookmark-separator {{ margin: 6px 7px 5px 7px; background: rgba(255, 255, 255, 0.13); }}\n\
         .outpost-file-drag-preview {{ min-height: 30px; padding: 3px 5px 3px 7px; color: #fffaf4; background: rgba(31, 39, 41, 0.94); border: 1px solid rgba(255, 255, 255, 0.16); border-radius: 10px; box-shadow: 0 7px 18px rgba(0, 0, 0, 0.36); opacity: 0.94; transform: scale(0.96); transition: 110ms ease-out; }}\n\
         .outpost-file-drag-preview.lifted {{ opacity: 1; transform: scale(1); }}\n\
         .outpost-file-drag-preview label {{ font-size: 11px; font-weight: 620; }}\n\
         .outpost-file-drag-preview image {{ color: #f7af47; }}\n\
         .outpost-file-drag-preview .outpost-file-drag-action {{ min-height: 20px; padding: 0 6px; color: #f7c77f; background: rgba(247, 175, 71, 0.11); border-radius: 7px; font-size: 9px; font-weight: 700; letter-spacing: 0.3px; }}\n\
         .outpost-files-bookmarks.drop-target {{ background: rgba(247, 175, 71, 0.08); box-shadow: inset 2px 0 rgba(247, 175, 71, 0.88); border-radius: 6px; }}\n\
         popover.outpost-file-context-menu > contents {{ padding: 4px; background: #181f21; border: 1px solid rgba(255, 255, 255, 0.17); border-radius: 8px; box-shadow: 0 8px 22px rgba(0, 0, 0, 0.34); }}\n\
         button.outpost-file-context-action {{ min-width: 128px; min-height: 30px; padding: 0 10px; background: transparent; border: none; border-radius: 5px; box-shadow: none; }}\n\
         button.outpost-file-context-action:hover {{ background: rgba(247, 175, 71, 0.14); }}\n\
         .outpost-panel-content.outpost-date-panel {{ padding-left: 28px; padding-right: 28px; }}\n\
         .outpost-date-panel .outpost-panel-title {{ font-size: 24px; }}\n\
         .outpost-date-panel .outpost-section-title {{ font-size: 20px; }}\n\
         .outpost-panel-title {{ color: {}; font-size: 40px; font-weight: 700; letter-spacing: 0.2px; }}\n\
         .outpost-panel-subtitle {{ color: {}; font-size: 13px; }}\n\
         .outpost-section-title {{ color: {}; font-size: 16px; font-weight: 700; }}\n\
         button.outpost-card {{ background-color: {}; background-image: none; border: 1px solid {}; border-radius: {}px; padding: {}px; }}\n\
         button.outpost-card:hover {{ background-color: {}; background-image: none; border-color: {}; }}\n\
         .outpost-card-title {{ color: {}; font-size: 15px; font-weight: 600; }}\n\
         .outpost-card-detail {{ color: {}; font-size: 12px; }}\n\
         .outpost-tab {{ min-width: 56px; min-height: 32px; background: transparent; border: none; border-radius: 0; }}\n\
         .outpost-tab.active {{ color: #f7af47; box-shadow: inset 0 -3px #f7af47; }}\n\
         .outpost-list-row {{ min-height: 48px; background: transparent; border: none; border-radius: 8px; }}\n\
         .outpost-list-row:hover, .outpost-nav-row:hover {{ background: rgba(255, 255, 255, 0.055); }}\n\
         .outpost-list-row.selected {{ background: rgba(81, 55, 28, 0.72); border: 1px solid #f7af47; }}\n\
         .outpost-nav-row {{ min-height: 42px; background: transparent; border: none; padding: 0 10px; }}\n\
         .outpost-nav-row.active {{ background: rgba(81, 55, 28, 0.90); color: #f7af47; }}\n\
         .outpost-place-row {{ min-height: 32px; padding: 0 7px; background: transparent; border: none; border-radius: 6px; }}\n\
         .outpost-place-row:hover, .outpost-file-row:hover {{ background: rgba(255, 255, 255, 0.055); }}\n\
         .outpost-place-row.active {{ background: rgba(247, 175, 71, 0.16); color: #f7af47; }}\n\
         .outpost-place-row.drop-target, .outpost-file-row.drop-target {{ background: rgba(247, 175, 71, 0.10); color: #fffaf4; box-shadow: inset 2px 0 rgba(247, 175, 71, 0.92); transition: 90ms ease-out; }}\n\
         .outpost-place-row.drop-target image, .outpost-file-row.drop-target image {{ color: #f7af47; }}\n\
         .outpost-file-row {{ min-height: 32px; padding: 0; background: transparent; border: none; border-radius: 0; border-bottom: 1px solid rgba(255, 255, 255, 0.045); }}\n\
         .outpost-file-row.dragging {{ opacity: 0.48; transition: 100ms ease-out; }}\n\
         button.file-drop-target {{ background: rgba(247, 175, 71, 0.14); color: #fffaf4; border-color: rgba(247, 175, 71, 0.92); box-shadow: inset 0 0 0 1px rgba(247, 175, 71, 0.48); transition: 90ms ease-out; }}\n\
         button.file-drop-unavailable {{ opacity: 0.48; transition: 90ms ease-out; }}\n\
         .outpost-applications-panel .outpost-search {{ margin-top: 2px; margin-bottom: 5px; }}\n\
         .outpost-applications-panel .outpost-tab {{ min-width: 68px; margin: 0 3px 0 0; border-radius: 7px 7px 0 0; }}\n\
         .outpost-applications-panel .outpost-tab:hover {{ background: rgba(255, 255, 255, 0.045); }}\n\
         .outpost-applications-panel .outpost-tab.active {{ background: rgba(247, 175, 71, 0.10); box-shadow: inset 0 -2px #f7af47; }}\n\
         .outpost-application-results {{ margin-top: 12px; }}\n\
         .outpost-application-favorites-section {{ margin-top: 0; }}\n\
         .outpost-application-favorites {{ min-height: 96px; }}\n\
         button.outpost-application-card {{ min-width: 142px; min-height: 96px; padding: 10px; background: rgba(255, 255, 255, 0.032); border-color: rgba(255, 255, 255, 0.14); border-radius: 10px; box-shadow: none; transition: 120ms ease-out; }}\n\
         button.outpost-application-card:hover {{ background: rgba(247, 175, 71, 0.10); border-color: rgba(247, 175, 71, 0.62); box-shadow: 0 7px 18px rgba(0, 0, 0, 0.24); }}\n\
         button.outpost-application-card image {{ color: #f0e7dd; -gtk-icon-shadow: 0 2px 6px rgba(0, 0, 0, 0.34); }}\n\
         button.outpost-application-card:hover image {{ color: #f7af47; }}\n\
         .outpost-application-favorites button.outpost-card {{ min-width: 142px; min-height: 92px; padding: 9px; }}\n\
         button.outpost-application-star {{ min-width: 24px; min-height: 24px; margin: 6px; padding: 0; background: rgba(10, 13, 14, 0.68); border: 1px solid rgba(255, 255, 255, 0.10); border-radius: 12px; box-shadow: none; }}\n\
         button.outpost-application-star image {{ -gtk-icon-size: 14px; }}\n\
         button.outpost-application-star:hover {{ color: #f7af47; background: rgba(247, 175, 71, 0.16); }}\n\
         .outpost-file-row.selected {{ background: rgba(81, 55, 28, 0.72); box-shadow: inset 2px 0 #f7af47; }}\n\
         .outpost-file-name {{ font-size: 13px; font-weight: 600; }}\n\
         .outpost-file-detail {{ color: #b9b2aa; font-size: 12px; }}\n\
         .outpost-segmented {{ border: 1px solid rgba(255, 255, 255, 0.17); border-radius: 9px; }}\n\
         .outpost-segmented button {{ min-width: 72px; min-height: 38px; background: transparent; border: none; box-shadow: none; }}\n\
         .outpost-segmented button.active, .outpost-segmented button:checked {{ background: rgba(225, 216, 206, 0.36); color: #fffaf4; }}\n\
         menubutton.outpost-setting-dropdown > button {{ min-width: 176px; min-height: 38px; padding: 0 12px; background: rgba(255, 255, 255, 0.045); border: 1px solid rgba(255, 255, 255, 0.17); border-radius: 9px; box-shadow: none; }}\n\
         menubutton.outpost-setting-dropdown > button:hover {{ background: rgba(255, 255, 255, 0.085); border-color: rgba(247, 175, 71, 0.58); }}\n\
         popover.outpost-setting-popover > contents {{ padding: 0; background: #181f21; border: 1px solid rgba(255, 255, 255, 0.17); border-radius: 9px; box-shadow: 0 8px 22px rgba(0, 0, 0, 0.30); }}\n\
         .outpost-dropdown-options {{ padding: 4px; background: transparent; }}\n\
         button.outpost-dropdown-option {{ min-width: 174px; min-height: 34px; padding: 0 12px; background: transparent; border: none; border-radius: 7px; box-shadow: none; }}\n\
         button.outpost-dropdown-option:hover, button.outpost-dropdown-option.active {{ background: rgba(247, 175, 71, 0.18); color: #f7af47; }}\n\
         .outpost-setting-row {{ min-height: 68px; padding: 6px 0; border-bottom: 1px solid rgba(255, 255, 255, 0.17); }}\n\
         scale {{ min-height: 34px; padding: 0; }}\n\
         scale trough {{ min-height: 5px; border-radius: 3px; background: rgba(255, 255, 255, 0.12); }}\n\
         scale highlight {{ min-height: 5px; border-radius: 3px; background: #f7af47; }}\n\
         scale slider {{ min-width: 18px; min-height: 18px; margin: -7px; border-radius: 9px; background: #d8d2ca; border: 1px solid rgba(255, 255, 255, 0.20); }}\n\
         button.outpost-configure {{ min-width: 104px; min-height: 38px; background: transparent; border: 1px solid #f7af47; box-shadow: 0 0 10px rgba(247, 175, 71, 0.28); }}\n\
         button.outpost-test-action {{ min-width: 164px; min-height: 40px; padding: 0 18px; background: rgba(255, 255, 255, 0.045); color: #e1d8ce; border: 1px solid rgba(247, 175, 71, 0.58); border-radius: 9px; box-shadow: none; font-weight: 600; }}\n\
         button.outpost-test-action:hover {{ background: rgba(247, 175, 71, 0.14); color: #fffaf4; border-color: #f7af47; }}\n\
         button.outpost-path {{ min-height: 32px; background-color: rgba(255, 255, 255, 0.045); background-image: none; border: 1px solid rgba(255, 255, 255, 0.17); }}\n\
         button.suggested-action {{ min-width: 92px; background: #f7af47; color: #17130e; font-weight: 700; }}\n\
         .outpost-calendar {{ color: #e1d8ce; font-size: 13px; font-family: monospace; }}\n\
         button.outpost-calendar-day {{ min-width: 28px; min-height: 28px; background: transparent; border: 1px solid transparent; padding: 0; }}\n\
         button.outpost-calendar-day.selected {{ color: #f7af47; border-color: #f7af47; box-shadow: 0 0 8px rgba(247, 175, 71, 0.30); }}\n\
         entry.outpost-search {{ min-height: 42px; border: 1px solid {}; border-radius: 10px; background-color: rgba(10, 13, 15, 0.58); background-image: none; color: #e1d8ce; }}\n\
         entry.outpost-search.outpost-query {{ font-size: 15px; font-weight: 700; }}\n\
         entry.outpost-search.outpost-query image.right {{ opacity: 0; min-width: 0; }}\n\
         entry.outpost-search:focus-within, entry.outpost-search:focus {{ border-color: {}; box-shadow: 0 0 12px rgba(247, 175, 71, 0.36); }}\n\
         .outpost-divider {{ background: {}; min-height: 1px; }}\n\
         .outpost-recent-primary {{ background: rgba(225, 216, 206, 0.42); border-radius: 4px; }}\n\
         .outpost-recent-secondary {{ background: rgba(225, 216, 206, 0.25); border-radius: 4px; }}\n\
         .outpost-empty {{ background: transparent; }}\n\
         .outpost-empty-mark {{ color: {}; font-size: 46px; }}\n\
         .outpost-empty-title {{ color: {}; font-size: 28px; font-weight: 600; }}\n\
         .outpost-status {{ color: {}; font-size: 11px; }}\n\
         .outpost-workflow-status {{ color: #ffb4ab; font-size: 12px; font-weight: 600; min-height: 18px; }}",
        TEXT.css(),
        RAIL.css(),
        CONTROL_TARGET,
        CONTROL_TARGET,
        RADIUS_SMALL,
        TEXT.css(),
        STATUS_CONTROL_TARGET,
        STATUS_CONTROL_TARGET,
        STATUS_ICON_SIZE,
        TEXT_MUTED.css(),
        TEXT.css(),
        ACCENT_SOFT.css(),
        ACCENT.css(),
        ACCENT_SOFT.css(),
        TEXT.css(),
        STROKE_SELECTION,
        FOCUS.css(),
        TEXT.css(),
        TEXT.css(),
        TEXT.css(),
        TEXT_MUTED.css(),
        ACCENT.css(),
        TEXT.css(),
        RADIUS_PANEL,
        TEXT.css(),
        PANEL_PADDING,
        PANEL_PADDING,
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
        ACCENT.css(),
        BORDER.css(),
        ACCENT.css(),
        TEXT.css(),
        TEXT_MUTED.css(),
    )
}

pub fn shell_stylesheet_for(appearance: Appearance) -> String {
    shell_stylesheet_for_accessibility(appearance, false)
}

pub fn shell_stylesheet_for_accessibility(appearance: Appearance, high_contrast: bool) -> String {
    let mut stylesheet = shell_stylesheet();
    if appearance == Appearance::Light {
        stylesheet.push_str(
            "\n@define-color outpost_panel_surface #f1f2ed;\n\
             @define-color outpost_panel_border rgba(36, 48, 47, 0.24);\n\
             window { color: #1d2929; }\n\
             .outpost-rail { background: rgba(232, 235, 229, 0.97); }\n\
             .outpost-rail button { color: #24302f; }\n\
             .outpost-rail button:hover { background: rgba(20, 43, 40, 0.08); }\n\
             .outpost-status-tray { background: rgba(22, 47, 44, 0.06); border-color: rgba(36, 48, 47, 0.16); box-shadow: inset 1px 1px rgba(36, 48, 47, 0.24), inset -1px -1px rgba(255, 255, 255, 0.52), 0 1px rgba(255, 255, 255, 0.40); }\n\
             .outpost-rail button.outpost-power-button { background: rgba(22, 47, 44, 0.055); }\n\
             .outpost-rail button.outpost-date-button, .outpost-rail button.outpost-date-button:focus, .outpost-rail button.outpost-date-button:focus-visible, .outpost-rail button.outpost-date-button:active { background: transparent; border: none; }\n\
             .outpost-date-day { color: #5f6967; }\n\
             .outpost-date-time { color: #24302f; }\n\
             .outpost-rail button:checked, button.active, checkbutton:checked { background: #efd6ae; color: #4b3218; }\n\
             .outpost-panel-surface { background-color: @outpost_panel_surface; border-color: @outpost_panel_border; }\n\
             .outpost-status-surface { background-color: @outpost_panel_surface; color: #1d2929; border-color: @outpost_panel_border; }\n\
             .outpost-status-title, .outpost-status-value { color: #1d2929; }\n\
             .outpost-status-action { background: rgba(22, 47, 44, 0.055); color: #1d2929; border-color: rgba(36, 48, 47, 0.20); }\n\
             .outpost-status-action:hover { background: #efd6ae; border-color: #c77c1e; }\n\
             .outpost-status-action.destructive-action { color: #8c1d18; }\n\
             .outpost-clipboard-history, .outpost-clipboard-entry { border-color: rgba(36, 48, 47, 0.14); }\n\
             .outpost-clipboard-entry:hover { background: rgba(20, 43, 40, 0.07); }\n\
             .outpost-clipboard-entry.active { background: #efd6ae; box-shadow: inset 3px 0 #c77c1e; }\n\
             .outpost-clipboard-title { color: #1d2929; }\n\
             .outpost-clipboard-detail { color: #5f6967; }\n\
             .outpost-panel-content, .outpost-panel-title, .outpost-section-title, .outpost-card-title { color: #1d2929; }\n\
             .outpost-panel-subtitle, .outpost-card-detail, .outpost-status { color: #5f6967; }\n\
             .outpost-workflow-status { color: #8c1d18; }\n\
             button.outpost-card, button.outpost-path { background-color: rgba(22, 47, 44, 0.055); border-color: rgba(36, 48, 47, 0.20); color: #1d2929; }\n\
             button.outpost-card:hover { background-color: #efd6ae; border-color: #c77c1e; }\n\
             .outpost-list-row:hover, .outpost-nav-row:hover { background: rgba(20, 43, 40, 0.07); }\n\
             .outpost-list-row.selected, .outpost-nav-row.active { background: #efd6ae; color: #4b3218; border-color: #c77c1e; }\n\
             .outpost-segmented, .outpost-setting-row { border-color: rgba(36, 48, 47, 0.20); }\n\
             .outpost-segmented button { color: #1d2929; }\n\
             .outpost-segmented button.active, .outpost-segmented button:checked { background: #d5d9d3; color: #172120; }\n\
             menubutton.outpost-setting-dropdown > button { background: rgba(22, 47, 44, 0.055); border-color: rgba(36, 48, 47, 0.20); color: #1d2929; }\n\
             menubutton.outpost-setting-dropdown > button:hover { background: #efd6ae; border-color: #c77c1e; }\n\
             popover.outpost-setting-popover > contents { background: #f4f5f0; border-color: rgba(36, 48, 47, 0.20); }\n\
             button.outpost-dropdown-option { color: #1d2929; }\n\
             button.outpost-dropdown-option:hover, button.outpost-dropdown-option.active { background: #efd6ae; color: #4b3218; }\n\
             button.outpost-test-action { background: rgba(22, 47, 44, 0.055); color: #1d2929; border-color: rgba(199, 124, 30, 0.68); }\n\
             button.outpost-test-action:hover { background: #efd6ae; color: #4b3218; border-color: #c77c1e; }\n\
             scale trough { background: rgba(36, 48, 47, 0.14); }\n\
             scale slider { background: #5f6967; border-color: rgba(36, 48, 47, 0.24); }\n\
             entry.outpost-search { background-color: rgba(255, 255, 255, 0.72); color: #1d2929; border-color: rgba(36, 48, 47, 0.24); }\n\
             .outpost-divider { background: rgba(36, 48, 47, 0.20); }\n",
        );
    }
    if high_contrast {
        stylesheet.push_str(
            "\n.outpost-panel-surface, button.outpost-card, button.outpost-path, menubutton.outpost-setting-dropdown > button, .outpost-segmented { border-width: 2px; border-color: #f7af47; }\n\
             button:focus-visible, entry:focus-within, switch:focus-visible { outline: 3px solid #ffc66b; outline-offset: 2px; }\n\
             .outpost-panel-subtitle, .outpost-card-detail, .outpost-status { opacity: 1; }\n",
        );
    }
    stylesheet
}

pub fn gtk_theme_stylesheet() -> String {
    format!(
        "@define-color theme_bg_color {canvas};\n\
         @define-color theme_fg_color {text};\n\
         @define-color window_bg_color {canvas};\n\
         @define-color window_fg_color {text};\n\
         @define-color view_bg_color {surface};\n\
         @define-color view_fg_color {text};\n\
         @define-color accent_bg_color {accent};\n\
         @define-color accent_fg_color #17130e;\n\
         * {{ border-radius: 0; }}\n\
         window, .background {{ background-color: {canvas}; color: {text}; }}\n\
         window.csd, window.solid-csd {{ border: 1px solid {border_strong}; border-radius: 0; box-shadow: 0 18px 48px rgba(0, 0, 0, 0.52); }}\n\
         window.csd > decoration, window.solid-csd > decoration {{ border-radius: 0; }}\n\
         window.csd:backdrop, window.solid-csd:backdrop {{ border-color: {border}; box-shadow: 0 12px 36px rgba(0, 0, 0, 0.38); }}\n\
         headerbar, .titlebar {{ min-height: {header_height}px; padding: 0 5px; background-color: {surface}; background-image: none; color: {text}; border-bottom: 1px solid {border}; border-radius: 0; box-shadow: none; }}\n\
         headerbar .title {{ font-size: 12px; font-weight: 600; }}\n\
         headerbar image {{ -gtk-icon-size: 16px; }}\n\
         headerbar button {{ min-width: {header_control}px; min-height: {header_control}px; padding: 0 4px; margin: 0 1px; border-radius: 0; }}\n\
         headerbar windowcontrols button, headerbar button.titlebutton {{ min-width: {header_control}px; min-height: {header_control}px; padding: 0; }}\n\
         headerbar:backdrop, .titlebar:backdrop {{ background-color: {canvas}; color: {muted}; }}\n\
         popover > contents, menu, .menu {{ background-color: {surface}; color: {text}; border: 1px solid {border}; border-radius: 0; box-shadow: 0 16px 42px rgba(0, 0, 0, 0.50); }}\n\
         entry, textview, treeview.view, listview, columnview {{ background-color: {surface}; color: {text}; }}\n\
         button {{ background-color: {raised}; background-image: none; color: {text}; border: 1px solid {border}; border-radius: 0; box-shadow: none; }}\n\
         button:hover {{ background-color: {accent_soft}; border-color: {accent}; }}\n\
         button:checked, button:active, .suggested-action {{ background-color: {accent}; color: #17130e; border-color: {accent}; }}\n\
         switch {{ min-width: 42px; min-height: 22px; border-radius: 12px; }}\n\
         switch slider {{ min-width: 20px; min-height: 20px; border-radius: 10px; }}\n\
         selection, *:selected {{ background-color: {accent_soft}; color: {text}; }}\n\
         scrollbar slider {{ background-color: {border_strong}; border-radius: 0; min-width: 8px; min-height: 8px; }}",
        canvas = CANVAS.css(),
        surface = SURFACE.css(),
        raised = SURFACE_RAISED.css(),
        text = TEXT.css(),
        muted = TEXT_MUTED.css(),
        border = BORDER.css(),
        border_strong = BORDER_STRONG.css(),
        accent = ACCENT.css(),
        accent_soft = ACCENT_SOFT.css(),
        header_height = APPLICATION_HEADER_HEIGHT,
        header_control = APPLICATION_HEADER_CONTROL,
    )
}

pub fn gtk_theme_stylesheet_for(appearance: Appearance) -> String {
    if appearance == Appearance::Dark {
        return gtk_theme_stylesheet();
    }
    let canvas = "#eef0eb";
    let surface = "#f8f8f4";
    let raised = "rgba(22, 47, 44, 0.055)";
    let text = "#1d2929";
    let muted = "#5f6967";
    let border = "rgba(36, 48, 47, 0.22)";
    let border_strong = "rgba(80, 96, 92, 0.68)";
    let accent = "#c77c1e";
    let accent_soft = "#efd6ae";
    format!(
        "@define-color theme_bg_color {canvas};\n\
         @define-color theme_fg_color {text};\n\
         @define-color window_bg_color {canvas};\n\
         @define-color window_fg_color {text};\n\
         @define-color view_bg_color {surface};\n\
         @define-color view_fg_color {text};\n\
         @define-color accent_bg_color {accent};\n\
         @define-color accent_fg_color #fffaf4;\n\
         * {{ border-radius: 0; }}\n\
         window, .background {{ background-color: {canvas}; color: {text}; }}\n\
         window.csd, window.solid-csd {{ border: 1px solid {border_strong}; border-radius: 0; box-shadow: 0 18px 48px rgba(13, 27, 26, 0.24); }}\n\
         window.csd > decoration, window.solid-csd > decoration {{ border-radius: 0; }}\n\
         window.csd:backdrop, window.solid-csd:backdrop {{ border-color: {border}; box-shadow: 0 12px 36px rgba(13, 27, 26, 0.17); }}\n\
         headerbar, .titlebar {{ min-height: {header_height}px; padding: 0 5px; background-color: {surface}; background-image: none; color: {text}; border-bottom: 1px solid {border}; border-radius: 0; box-shadow: none; }}\n\
         headerbar .title {{ font-size: 12px; font-weight: 600; }}\n\
         headerbar image {{ -gtk-icon-size: 16px; }}\n\
         headerbar button {{ min-width: {header_control}px; min-height: {header_control}px; padding: 0 4px; margin: 0 1px; border-radius: 0; }}\n\
         headerbar windowcontrols button, headerbar button.titlebutton {{ min-width: {header_control}px; min-height: {header_control}px; padding: 0; }}\n\
         headerbar:backdrop, .titlebar:backdrop {{ background-color: {canvas}; color: {muted}; }}\n\
         popover > contents, menu, .menu {{ background-color: {surface}; color: {text}; border: 1px solid {border}; border-radius: 0; box-shadow: 0 16px 42px rgba(13, 27, 26, 0.22); }}\n\
         entry, textview, treeview.view, listview, columnview {{ background-color: {surface}; color: {text}; }}\n\
         button {{ background-color: {raised}; background-image: none; color: {text}; border: 1px solid {border}; border-radius: 0; box-shadow: none; }}\n\
         button:hover {{ background-color: {accent_soft}; border-color: {accent}; }}\n\
         button:checked, button:active, .suggested-action {{ background-color: {accent}; color: #fffaf4; border-color: {accent}; }}\n\
         switch {{ min-width: 42px; min-height: 22px; border-radius: 12px; }}\n\
         switch slider {{ min-width: 20px; min-height: 20px; border-radius: 10px; }}\n\
         selection, *:selected {{ background-color: {accent_soft}; color: {text}; }}\n\
         scrollbar slider {{ background-color: {border_strong}; border-radius: 0; min-width: 8px; min-height: 8px; }}",
        header_height = APPLICATION_HEADER_HEIGHT,
        header_control = APPLICATION_HEADER_CONTROL,
    )
}

/// User-priority GTK 4 adjustments for application widgets whose bundled
/// libadwaita styles intentionally take precedence over the selected theme.
/// These selectors apply the shared Outpost geometry to supported GTK clients,
/// including applications whose bundled styles otherwise restore rounded
/// controls and popovers. Shell panels use a separate stylesheet.
pub fn gtk_user_stylesheet() -> &'static str {
    "* { border-radius: 0; }\n\
     window.csd, window.solid-csd, window.csd > decoration, window.solid-csd > decoration, headerbar, .titlebar { border-radius: 0; }\n\
     headerbar { min-height: 36px; padding: 0 5px; }\n\
     headerbar windowhandle, headerbar windowhandle > box { min-height: 36px; padding: 0; margin: 0; }\n\
     headerbar windowtitle { min-height: 0; padding: 0; margin: 0; }\n\
     headerbar windowtitle > label.title { font-size: 12px; padding: 0; margin: 0; }\n\
     headerbar button { min-width: 26px; min-height: 26px; padding: 0 3px; margin: 0 1px; }\n\
     headerbar windowcontrols button { min-width: 26px; min-height: 26px; padding: 0; }\n\
     switch { min-width: 42px; min-height: 22px; border-radius: 12px; }\n\
     switch slider { min-width: 20px; min-height: 20px; border-radius: 10px; }\n"
}

/// Firefox owns its integrated tab/title bar instead of using GTK's
/// `WindowControls`. Keep those native controls aligned with the same Outpost
/// dimensions and states without adding compositor-side decorations.
pub fn firefox_chrome_stylesheet(appearance: Appearance) -> String {
    let (surface, raised, text, border, accent, accent_soft) = match appearance {
        Appearance::Dark => (
            SURFACE.css(),
            SURFACE_RAISED.css(),
            TEXT.css(),
            BORDER.css(),
            ACCENT.css(),
            ACCENT_SOFT.css(),
        ),
        Appearance::Light => (
            "#f8f8f4".to_owned(),
            "rgba(22, 47, 44, 0.055)".to_owned(),
            "#1d2929".to_owned(),
            "rgba(36, 48, 47, 0.22)".to_owned(),
            "#c77c1e".to_owned(),
            "#efd6ae".to_owned(),
        ),
    };
    format!(
        ":root {{ --outpost-title-surface: {surface}; --outpost-title-raised: {raised}; --outpost-title-text: {text}; --outpost-title-border: {border}; --outpost-title-accent: {accent}; --outpost-title-accent-soft: {accent_soft}; }}\n\
         .titlebar-buttonbox-container {{ align-self: stretch !important; margin-inline-end: 5px !important; }}\n\
         .titlebar-buttonbox {{ height: {header_height}px !important; }}\n\
         .titlebar-min, .titlebar-max, .titlebar-restore, .titlebar-close {{ display: flex !important; }}\n\
         :root:not([sizemode=\"maximized\"]) .titlebar-restore, :root[sizemode=\"maximized\"] .titlebar-max {{ display: none !important; }}\n\
         .titlebar-button {{ appearance: none !important; -moz-default-appearance: none !important; box-sizing: border-box !important; min-width: {control}px !important; width: {control}px !important; min-height: {control}px !important; height: {control}px !important; margin: {margin}px 1px !important; padding: 0 !important; border: 1px solid var(--outpost-title-border) !important; border-radius: 0 !important; background: var(--outpost-title-raised) !important; color: var(--outpost-title-text) !important; box-shadow: none !important; }}\n\
         .titlebar-button:hover {{ border-color: var(--outpost-title-accent) !important; background: var(--outpost-title-accent-soft) !important; }}\n\
         .titlebar-button:active {{ border-color: var(--outpost-title-accent) !important; background: var(--outpost-title-accent) !important; color: #17130e !important; }}\n\
         .titlebar-button > .toolbarbutton-icon {{ width: 16px !important; height: 16px !important; padding: 0 !important; border-radius: 0 !important; background-color: transparent !important; transition: none !important; }}\n",
        header_height = APPLICATION_HEADER_HEIGHT,
        control = APPLICATION_HEADER_CONTROL,
        margin = (APPLICATION_HEADER_HEIGHT - APPLICATION_HEADER_CONTROL) / 2,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    #[test]
    fn stylesheet_resolves_semantic_tokens() {
        let css = shell_stylesheet();
        assert!(css.contains(&SURFACE.css()));
        assert!(css.contains(&ACCENT.css()));
        assert!(!css.contains("var("));
    }

    #[test]
    fn settings_scrollbar_can_reach_the_panel_edge() {
        let css = shell_stylesheet();
        assert!(css.contains(
            ".outpost-panel-content.outpost-settings-panel { padding-right: 0; padding-bottom: 0;"
        ));
    }

    #[test]
    fn alert_styles_are_shared_and_keep_action_semantics_distinct() {
        let css = alert_stylesheet();
        assert!(css.contains(".outpost-alert-surface"));
        assert!(css.contains(".outpost-alert-action.destructive-action"));
        assert!(css.contains(".outpost-alert-action.suggested-action"));
        assert!(css.contains(&SURFACE.css()));
        assert!(css.contains(&ACCENT.css()));
    }

    #[test]
    fn rail_buttons_never_draw_focus_or_state_borders() {
        let css = shell_stylesheet();
        assert!(css.contains(".outpost-rail button:focus-visible"));
        assert!(css.contains("border: none; outline: none; box-shadow: none"));
        assert!(!css.contains("button:focus, checkbutton:focus"));
    }

    #[test]
    fn minimized_window_items_are_muted_but_remain_interactive() {
        let css = shell_stylesheet();
        assert!(css.contains("button.outpost-running-window.minimized { opacity: 0.46; }"));
        assert!(css.contains("button.outpost-running-window.minimized:hover { opacity: 0.72; }"));
    }

    #[test]
    fn accepted_architecture_dimensions_scale_to_qemu_output() {
        assert_eq!(RAIL_WIDTH, 64);
        assert_eq!(CONTROL_TARGET, 44);
        assert_eq!(STATUS_CONTROL_TARGET, 28);
        assert_eq!(STATUS_ICON_SIZE, 18);
        assert_eq!(STATUS_CLUSTER_SPACING, 2);
        assert_eq!(PANEL_RAIL_GAP, SPACE_2);
        assert_eq!(PANEL_WIDTH + PANEL_PADDING * 2, 925);
        assert_eq!(workflow_panel_height(800), 640);
        assert_eq!(workflow_panel_height(600), 480);
        assert_eq!(workflow_panel_height(1200), 640);
    }

    #[test]
    fn status_controls_are_compact_centered_and_visually_distinct() {
        let css = shell_stylesheet();
        assert!(css.contains(
            ".outpost-rail button.outpost-status-button { min-width: 28px; min-height: 28px"
        ));
        assert!(css.contains(
            ".outpost-rail button.outpost-status-button image { -gtk-icon-size: 18px; }"
        ));
        assert!(css.contains("popover.outpost-status-popover > contents"));
        assert!(css.contains(".outpost-status-surface { min-width: 316px"));
        assert!(css.contains(".outpost-status-title { color:"));
        assert!(css.contains("font-size: 14px; font-weight: 700;"));
        assert!(
            css.contains(".outpost-status-surface .outpost-panel-subtitle { font-size: 10px; }")
        );
        assert!(css.contains("font-size: 20px; font-weight: 650;"));
        assert!(css.contains(".outpost-clipboard-panel { min-width: 316px; }"));
        assert!(css.contains(".outpost-clipboard-entry { min-height: 44px"));
        assert!(css.contains(".outpost-status-secondary { min-height: 28px"));
        assert!(css.contains(".outpost-status-tray { min-width: 36px; padding: 5px 3px"));
        assert!(css.contains("border-radius: 12px; background: rgba(255, 255, 255, 0.052)"));
        assert!(css.contains("box-shadow: inset 1px 1px"));
        assert!(css.contains(
            ".outpost-rail button.outpost-power-button { min-width: 40px; min-height: 40px"
        ));
        assert!(
            css.contains(
                "outpost-power-button { min-width: 40px; min-height: 40px; margin-top: 6px"
            )
        );
        assert!(css.contains("border-radius: 20px; background: rgba(255, 255, 255, 0.075)"));
    }

    #[test]
    fn date_card_has_distinct_hierarchy_without_a_border() {
        let dark = shell_stylesheet_for(Appearance::Dark);
        let light = shell_stylesheet_for(Appearance::Light);
        assert!(dark.contains(".outpost-date-day"));
        assert!(dark.contains(".outpost-date-time"));
        assert!(dark.contains("background: transparent; border: none"));
        assert!(light.contains("background: transparent; border: none"));
    }

    #[test]
    fn high_contrast_strengthens_boundaries_without_changing_geometry() {
        let standard = shell_stylesheet_for_accessibility(Appearance::Dark, false);
        let contrast = shell_stylesheet_for_accessibility(Appearance::Dark, true);
        assert!(!standard.contains("outline: 3px solid #ffc66b"));
        assert!(contrast.contains("outline: 3px solid #ffc66b"));
        assert!(contrast.contains("border-width: 2px"));
        assert!(contrast.starts_with(&standard));
    }

    #[test]
    fn settings_dropdowns_overlay_content_and_test_action_stays_secondary() {
        let dark = shell_stylesheet_for(Appearance::Dark);
        let light = shell_stylesheet_for(Appearance::Light);
        assert!(dark.contains("popover.outpost-setting-popover > contents"));
        assert!(dark.contains("menubutton.outpost-setting-dropdown > button"));
        assert!(dark.contains(
            "button.outpost-test-action { min-width: 164px; min-height: 40px; padding: 0 18px"
        ));
        assert!(!dark.contains(".outpost-dropdown-options { margin-bottom:"));
        assert!(light.contains("button.outpost-test-action { background: rgba(22, 47, 44, 0.055)"));
    }

    #[test]
    fn workspace_wallpaper_remains_visible_beneath_translucent_shell_surfaces() {
        let css = shell_stylesheet();
        assert!(css.contains(".outpost-empty { background: transparent; }"));
        assert!(css.contains(&RAIL.css()));
        assert!(css.contains(&SURFACE.css()));
    }

    #[test]
    fn centered_shell_panels_hide_the_native_popover_arrow() {
        let dark = shell_stylesheet_for(Appearance::Dark);
        let light = shell_stylesheet_for(Appearance::Light);
        assert!(dark.contains(
            "popover.outpost-panel > arrow { opacity: 0; min-width: 0; min-height: 0; border: none; }"
        ));
        assert!(dark.contains("@define-color outpost_panel_surface #181f21"));
        assert!(dark.contains("@define-color outpost_panel_border rgba(255, 255, 255, 0.17)"));
        assert!(light.contains("@define-color outpost_panel_surface #f1f2ed"));
        assert!(light.contains("@define-color outpost_panel_border rgba(36, 48, 47, 0.24)"));
    }

    #[test]
    fn shell_panels_use_clean_rounded_edges_without_boxy_shadows() {
        let dark = shell_stylesheet_for(Appearance::Dark);
        let light = shell_stylesheet_for(Appearance::Light);
        assert!(dark.contains(".outpost-panel-surface"));
        assert!(light.contains(".outpost-panel-surface"));
        assert!(dark.contains("border-radius: 15px"));
        assert!(dark.contains(
            "popover.outpost-panel > contents { background: transparent; border: none; border-radius: 0; padding: 0; box-shadow: none; }"
        ));
        assert!(light.contains(
            ".outpost-panel-surface { background-color: @outpost_panel_surface; border-color: @outpost_panel_border; }"
        ));
        assert!(!dark.contains("0 18px 50px rgba(0, 0, 0, 0.48)"));
        assert!(!light.contains("0 18px 50px rgba(13, 27, 26, 0.24)"));
    }

    #[test]
    fn gtk_theme_uses_the_same_mineral_tokens_and_dark_window_chrome() {
        let css = gtk_theme_stylesheet();
        assert!(css.contains(&CANVAS.css()));
        assert!(css.contains(&SURFACE.css()));
        assert!(css.contains(&BORDER_STRONG.css()));
        assert!(css.contains("window.csd"));
        assert!(css.contains("headerbar"));
        assert!(css.contains("min-height: 36px"));
        assert!(css.contains("headerbar windowcontrols button"));
        assert!(css.contains("accent_bg_color"));
    }

    #[test]
    fn gtk_user_stylesheet_gives_supported_gtk_headers_one_compact_height() {
        let css = gtk_user_stylesheet();
        assert!(css.contains("headerbar { min-height: 36px"));
        assert!(css.contains("min-height: 36px"));
        assert!(css.contains("min-height: 26px"));
        assert!(css.contains("windowtitle > label.title"));
        assert!(!css.contains("Firefox"));
        assert!(!css.contains("outpost-rail"));
    }

    #[test]
    fn firefox_chrome_matches_shared_window_control_geometry() {
        for appearance in [Appearance::Dark, Appearance::Light] {
            let css = firefox_chrome_stylesheet(appearance);
            assert!(css.contains(".titlebar-buttonbox { height: 36px"));
            assert!(css.contains("margin-inline-end: 5px"));
            assert!(css.contains("min-width: 26px"));
            assert!(css.contains("min-height: 26px"));
            assert!(css.contains("border-radius: 0"));
            assert!(
                css.contains(".titlebar-min, .titlebar-max, .titlebar-restore, .titlebar-close")
            );
            assert!(css.contains(":root[sizemode=\"maximized\"] .titlebar-max"));
            assert!(css.contains(".titlebar-button:hover"));
            assert!(css.contains(".titlebar-button:active"));
            assert!(css.contains(
                ".titlebar-button > .toolbarbutton-icon { width: 16px !important; height: 16px !important; padding: 0 !important; border-radius: 0 !important; background-color: transparent !important"
            ));
        }
    }

    #[test]
    fn file_dragging_exposes_source_preview_and_destination_feedback() {
        let css = shell_stylesheet_for(Appearance::Dark);
        assert!(css.contains(".outpost-file-drag-preview.lifted"));
        assert!(css.contains(".outpost-file-drag-action"));
        assert!(css.contains("transform: scale(0.96)"));
        assert!(css.contains(".outpost-file-row.dragging { opacity: 0.48"));
        assert!(css.contains(".outpost-file-row.drop-target"));
        assert!(css.contains(".outpost-place-row.drop-target"));
        assert!(css.contains("box-shadow: inset 2px 0 rgba(247, 175, 71, 0.92)"));
        assert!(css.contains(".outpost-files-bookmarks.drop-target"));
        assert!(css.contains("button.file-drop-target"));
        assert!(css.contains("button.file-drop-unavailable"));
        assert!(css.contains(".outpost-application-favorites"));
    }

    #[test]
    fn file_manager_controls_and_type_share_compact_readable_geometry() {
        let css = shell_stylesheet_for(Appearance::Dark);
        assert!(css.contains("button.outpost-files-navigation image { -gtk-icon-size: 16px; }"));
        assert!(css.contains(".outpost-files-search { min-height: 24px; padding: 0 7px; border-radius: 0; font-size: 13px; }"));
        assert!(css.contains("columnview.outpost-files-column-view"));
        assert!(css.contains(".outpost-file-name { font-size: 13px;"));
        assert!(css.contains(".outpost-file-detail { color: #b9b2aa; font-size: 12px; }"));
    }

    #[test]
    fn applications_have_a_distinct_quick_launch_hierarchy() {
        let css = shell_stylesheet_for(Appearance::Dark);
        assert!(css.contains(".outpost-application-results { margin-top: 12px; }"));
        assert!(css.contains(".outpost-application-favorites-section { margin-top: 0; }"));
        assert!(css.contains(".outpost-application-favorites-section"));
        assert!(css.contains("button.outpost-application-card:hover"));
        assert!(css.contains(".outpost-applications-panel .outpost-tab.active"));
    }

    #[test]
    fn supported_gtk_clients_use_square_corners_with_rounded_switches() {
        for css in [
            gtk_theme_stylesheet_for(Appearance::Dark),
            gtk_theme_stylesheet_for(Appearance::Light),
        ] {
            assert!(css.contains("* { border-radius: 0; }"));
            assert!(css.contains("window.csd, window.solid-csd { border: 1px solid"));
            assert!(css.contains(
                "window.csd > decoration, window.solid-csd > decoration { border-radius: 0; }"
            ));
            assert!(css.contains("headerbar, .titlebar {"));
            assert!(css.contains("border-radius: 0"));
            assert!(css.contains("button { background-color:"));
            assert!(
                css.contains("switch { min-width: 42px; min-height: 22px; border-radius: 12px; }")
            );
            assert!(css.contains(
                "switch slider { min-width: 20px; min-height: 20px; border-radius: 10px; }"
            ));
        }

        let user = gtk_user_stylesheet();
        assert!(user.starts_with("* { border-radius: 0; }"));
        assert!(user.contains("window.csd > decoration"));
        assert!(user.contains("headerbar, .titlebar { border-radius: 0; }"));
        assert!(
            user.contains("switch { min-width: 42px; min-height: 22px; border-radius: 12px; }")
        );
        assert!(
            user.contains(
                "switch slider { min-width: 20px; min-height: 20px; border-radius: 10px; }"
            )
        );
    }

    #[test]
    fn light_appearance_has_distinct_shell_and_gtk_palettes() {
        let shell = shell_stylesheet_for(Appearance::Light);
        let gtk = gtk_theme_stylesheet_for(Appearance::Light);
        assert!(shell.contains("#f1f2ed"));
        assert!(gtk.contains("#eef0eb"));
        assert!(gtk.contains("window.csd"));
        assert_eq!(gtk_theme_name(Appearance::Light), "Outpost-Light");
        assert_ne!(shell, shell_stylesheet_for(Appearance::Dark));
    }

    #[test]
    fn appearance_variants_do_not_override_widget_geometry() {
        let dark_shell = shell_stylesheet_for(Appearance::Dark);
        let light_shell = shell_stylesheet_for(Appearance::Light);
        let light_overrides = &light_shell[dark_shell.len()..];
        for property in [
            "min-width:",
            "min-height:",
            "padding:",
            "margin:",
            "font-size:",
            "border-radius:",
        ] {
            assert!(
                !light_overrides.contains(property),
                "light palette changed geometry through {property}"
            );
        }

        let dark_gtk = gtk_theme_stylesheet_for(Appearance::Dark);
        let light_gtk = gtk_theme_stylesheet_for(Appearance::Light);
        for property in ["min-width:", "min-height:", "padding:", "margin:"] {
            assert_eq!(
                dark_gtk.matches(property).count(),
                light_gtk.matches(property).count(),
                "GTK appearance variants disagree on {property}"
            );
        }
    }

    #[test]
    fn runtime_paths_follow_the_authenticated_session_directory() {
        assert_eq!(
            runtime_dir_from(Some(OsString::from("/run/user/2407"))),
            PathBuf::from("/run/user/2407")
        );
        assert_eq!(runtime_dir_from(None), PathBuf::from("/run/user/1000"));
    }
}
