#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ApplicationSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub categories: &'static [&'static str],
    pub keywords: &'static [&'static str],
}

pub const APPLICATIONS: [ApplicationSpec; 7] = [
    ApplicationSpec {
        id: "terminal",
        title: "Terminal",
        icon: "utilities-terminal-symbolic",
        categories: &["Work", "System"],
        keywords: &["shell", "command", "console"],
    },
    ApplicationSpec {
        id: "browser",
        title: "Browser",
        icon: "web-browser-symbolic",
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SearchAction {
    Launch(&'static str),
    OpenFiles,
    OpenSettings,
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

pub const SEARCH_RESULTS: [SearchResult; 6] = [
    SearchResult {
        section: "Applications",
        icon: "web-browser-symbolic",
        title: "Browser",
        detail: "Web browsing · Local app",
        trailing: "Open  ↵",
        keywords: &["web", "internet", "browse"],
        action: SearchAction::Launch("browser"),
    },
    SearchResult {
        section: "Files",
        icon: "document-new-symbolic",
        title: "Quarterly Report.odt",
        detail: "Documents · 2.4 MB · Modified Jan 24",
        trailing: "Open  ↵",
        keywords: &["quarterly", "report", "document"],
        action: SearchAction::OpenFiles,
    },
    SearchResult {
        section: "Files",
        icon: "document-new-symbolic",
        title: "Research Notes",
        detail: "Documents · 860 KB · Modified Jan 20",
        trailing: "Open",
        keywords: &["research", "notes", "document"],
        action: SearchAction::OpenFiles,
    },
    SearchResult {
        section: "Settings",
        icon: "folder-download-symbolic",
        title: "Downloads",
        detail: "Storage location · Manage downloaded files",
        trailing: "›",
        keywords: &["files", "storage"],
        action: SearchAction::OpenSettings,
    },
    SearchResult {
        section: "Settings",
        icon: "network-wireless-symbolic",
        title: "Network",
        detail: "Wi-Fi, Ethernet, and VPN",
        trailing: "›",
        keywords: &["network", "wifi", "internet"],
        action: SearchAction::OpenSettings,
    },
    SearchResult {
        section: "Settings",
        icon: "preferences-desktop-accessibility-symbolic",
        title: "Accessibility",
        detail: "Display, hearing, input, and more",
        trailing: "›",
        keywords: &["accessibility", "display", "input"],
        action: SearchAction::OpenSettings,
    },
];

pub fn matches_application(spec: ApplicationSpec, category: &str, query: &str) -> bool {
    (category == "All" || spec.categories.contains(&category))
        && matches_text(spec.title, spec.keywords, query)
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
        APPLICATIONS, SEARCH_RESULTS, SearchAction, matches_application, matches_search_result,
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
        assert!(matches_search_result(SEARCH_RESULTS[1], "quarterly"));
        assert!(matches_search_result(SEARCH_RESULTS[4], "wifi"));
        assert!(!matches_search_result(SEARCH_RESULTS[4], "calendar"));
    }

    #[test]
    fn every_search_result_has_an_explicit_action() {
        assert!(SEARCH_RESULTS.iter().all(|result| matches!(
            result.action,
            SearchAction::Launch(_) | SearchAction::OpenFiles | SearchAction::OpenSettings
        )));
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
}
