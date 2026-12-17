#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ApplicationSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub categories: &'static [&'static str],
    pub keywords: &'static [&'static str],
}

pub const APPLICATIONS: [ApplicationSpec; 8] = [
    ApplicationSpec {
        id: "terminal",
        title: "Terminal",
        icon: "outpost-terminal",
        categories: &["Work", "System"],
        keywords: &["shell", "command", "console"],
    },
    ApplicationSpec {
        id: "browser",
        title: "Browser",
        icon: "outpost-browser",
        categories: &["Work"],
        keywords: &["web", "internet", "browse"],
    },
    ApplicationSpec {
        id: "files",
        title: "Files",
        icon: "folder-symbolic",
        categories: &["Work", "System"],
        keywords: &["folder", "documents", "storage"],
    },
    ApplicationSpec {
        id: "settings",
        title: "Settings",
        icon: "preferences-system-symbolic",
        categories: &["System"],
        keywords: &["preferences", "appearance", "workspace"],
    },
    ApplicationSpec {
        id: "text-editor",
        title: "Editor",
        icon: "outpost-editor",
        categories: &["Work", "Create"],
        keywords: &["write", "notes", "document", "markdown", "vim"],
    },
    ApplicationSpec {
        id: "minesweeper",
        title: "Minesweeper",
        icon: "outpost-minesweeper",
        categories: &["Play"],
        keywords: &["mines", "logic", "puzzle", "game"],
    },
    ApplicationSpec {
        id: "calendar",
        title: "Calendar",
        icon: "x-office-calendar-symbolic",
        categories: &["Work"],
        keywords: &["meet", "schedule", "appointments"],
    },
    ApplicationSpec {
        id: "software",
        title: "Software",
        icon: "system-software-install-symbolic",
        categories: &["System"],
        keywords: &["applications", "install", "updates"],
    },
];

pub fn accepts_file_drop(application: ApplicationSpec) -> bool {
    matches!(application.id, "browser" | "text-editor")
}

pub fn application(id: &str) -> Option<ApplicationSpec> {
    APPLICATIONS.iter().copied().find(|spec| spec.id == id)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SearchAction {
    OpenSetting(&'static str),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SearchResult {
    pub section: &'static str,
    pub icon: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub trailing: &'static str,
    pub keywords: &'static [&'static str],
    pub action: SearchAction,
}

pub const SEARCH_RESULTS: [SearchResult; 5] = [
    SearchResult {
        section: "Settings",
        icon: "video-display-symbolic",
        title: "Appearance",
        detail: "Theme, density, and desktop zoom",
        trailing: "›",
        keywords: &["theme", "dark", "light", "zoom", "scale"],
        action: SearchAction::OpenSetting("appearance"),
    },
    SearchResult {
        section: "Settings",
        icon: "network-wireless-symbolic",
        title: "Network",
        detail: "Wi-Fi, Ethernet, and VPN",
        trailing: "›",
        keywords: &["network", "wifi", "internet"],
        action: SearchAction::OpenSetting("network"),
    },
    SearchResult {
        section: "Settings",
        icon: "preferences-desktop-accessibility-symbolic",
        title: "Accessibility",
        detail: "Display, hearing, input, and more",
        trailing: "›",
        keywords: &["accessibility", "display", "input"],
        action: SearchAction::OpenSetting("accessibility"),
    },
    SearchResult {
        section: "Settings",
        icon: "battery-symbolic",
        title: "Power",
        detail: "Battery and power status",
        trailing: "›",
        keywords: &["battery", "energy"],
        action: SearchAction::OpenSetting("power"),
    },
    SearchResult {
        section: "Settings",
        icon: "view-grid-symbolic",
        title: "Workspace",
        detail: "Window layout, focus, and placement",
        trailing: "›",
        keywords: &["window", "layout", "focus", "placement"],
        action: SearchAction::OpenSetting("workspace"),
    },
];

pub fn matches_application(spec: ApplicationSpec, category: &str, query: &str) -> bool {
    (category == "All" || spec.categories.contains(&category))
        && matches_text(spec.title, spec.keywords, query)
}

pub fn opens_files_panel(spec: ApplicationSpec) -> bool {
    spec.id == "files"
}

pub fn matches_search_result(result: SearchResult, query: &str) -> bool {
    matches_text(result.title, result.keywords, query)
}

fn matches_text(title: &str, keywords: &[&str], query: &str) -> bool {
    let query = query.trim().to_ascii_lowercase();
    query.is_empty()
        || title.to_ascii_lowercase().contains(&query)
        || keywords.iter().any(|keyword| keyword.contains(&query))
}

#[cfg(test)]
mod tests {
    use super::{
        APPLICATIONS, SEARCH_RESULTS, SearchAction, accepts_file_drop, application,
        matches_application, matches_search_result, opens_files_panel,
    };

    #[test]
    fn application_filter_combines_category_and_query() {
        let terminal = APPLICATIONS[0];
        assert!(matches_application(terminal, "All", "shell"));
        assert!(matches_application(terminal, "System", "term"));
        assert!(!matches_application(terminal, "Create", "term"));
    }

    #[test]
    fn workspace_search_matches_titles_and_keywords() {
        assert!(matches_search_result(SEARCH_RESULTS[0], "theme"));
        assert!(matches_search_result(SEARCH_RESULTS[1], "wifi"));
        assert!(!matches_search_result(SEARCH_RESULTS[1], "calendar"));
    }

    #[test]
    fn every_search_result_has_an_explicit_action() {
        assert!(
            SEARCH_RESULTS
                .iter()
                .all(|result| matches!(result.action, SearchAction::OpenSetting(_)))
        );
    }

    #[test]
    fn editor_uses_the_concise_launcher_name() {
        let editor = APPLICATIONS
            .iter()
            .find(|application| application.id == "text-editor")
            .expect("editor application");
        assert_eq!(editor.title, "Editor");
        assert_eq!(editor.icon, "outpost-editor");
    }

    #[test]
    fn first_party_launchers_use_the_outpost_application_icon_family() {
        for id in ["terminal", "browser", "text-editor", "minesweeper"] {
            let application = application(id).expect("first-party application");
            assert!(application.icon.starts_with("outpost-"));
        }
    }

    #[test]
    fn files_catalog_entry_targets_the_outpost_files_panel() {
        let files = APPLICATIONS
            .iter()
            .find(|application| application.id == "files")
            .copied()
            .expect("Files application");
        assert!(opens_files_panel(files));
        assert!(
            APPLICATIONS
                .iter()
                .copied()
                .filter(|application| application.id != "files")
                .all(|application| !opens_files_panel(application))
        );
    }

    #[test]
    fn only_browser_and_editor_accept_file_drops() {
        assert!(accepts_file_drop(application("browser").unwrap()));
        assert!(accepts_file_drop(application("text-editor").unwrap()));
        assert!(
            APPLICATIONS
                .iter()
                .copied()
                .filter(|application| !matches!(application.id, "browser" | "text-editor"))
                .all(|application| !accepts_file_drop(application))
        );
    }
}
