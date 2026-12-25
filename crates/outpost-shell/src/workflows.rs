use std::{collections::BTreeMap, env, fs, path::PathBuf};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ApplicationSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub categories: &'static [&'static str],
    pub keywords: &'static [&'static str],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ApplicationLaunch {
    BuiltIn(&'static str),
    Desktop(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CatalogApplication {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub categories: Vec<String>,
    pub keywords: Vec<String>,
    pub launch: ApplicationLaunch,
}

pub const APPLICATIONS: [ApplicationSpec; 9] = [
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
        id: "pinball",
        title: "Pinball",
        icon: "outpost-pinball",
        categories: &["Play"],
        keywords: &["pinball", "arcade", "ramp", "game"],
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

pub fn application_catalog() -> Vec<CatalogApplication> {
    application_catalog_from_dirs(application_data_dirs())
}

fn application_data_dirs() -> Vec<PathBuf> {
    let mut directories = Vec::new();
    if let Some(data_home) = env::var_os("XDG_DATA_HOME") {
        directories.push(PathBuf::from(data_home).join("applications"));
    } else if let Some(home) = env::var_os("HOME") {
        directories.push(PathBuf::from(home).join(".local/share/applications"));
    }
    let data_dirs =
        env::var_os("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    directories
        .extend(env::split_paths(&data_dirs).map(|directory| directory.join("applications")));
    directories
}

fn application_catalog_from_dirs(directories: Vec<PathBuf>) -> Vec<CatalogApplication> {
    let mut catalog = APPLICATIONS
        .into_iter()
        .map(|spec| (spec.id.to_owned(), catalog_from_static(spec)))
        .collect::<BTreeMap<_, _>>();
    let mut desktop_ids = Vec::new();
    for directory in directories {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(desktop_id) = path
                .file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
            else {
                continue;
            };
            if !desktop_id.ends_with(".desktop")
                || desktop_ids.iter().any(|known| known == &desktop_id)
            {
                continue;
            }
            desktop_ids.push(desktop_id.clone());
            let Ok(contents) = fs::read_to_string(path) else {
                continue;
            };
            let Some(application) = parse_outpost_desktop_entry(&desktop_id, &contents) else {
                continue;
            };
            catalog.insert(application.id.clone(), application);
        }
    }
    let mut applications = catalog.into_values().collect::<Vec<_>>();
    applications.sort_by_cached_key(|app| app.title.to_lowercase());
    applications
}

pub fn favorites_in_catalog_order<'a>(
    catalog: &'a [CatalogApplication],
    ids: &'a [String],
) -> impl Iterator<Item = &'a CatalogApplication> {
    catalog.iter().filter(|app| ids.contains(&app.id))
}

fn catalog_from_static(spec: ApplicationSpec) -> CatalogApplication {
    CatalogApplication {
        id: spec.id.to_owned(),
        title: spec.title.to_owned(),
        icon: spec.icon.to_owned(),
        categories: spec
            .categories
            .iter()
            .map(|value| (*value).to_owned())
            .collect(),
        keywords: spec
            .keywords
            .iter()
            .map(|value| (*value).to_owned())
            .collect(),
        launch: ApplicationLaunch::BuiltIn(spec.id),
    }
}

fn parse_outpost_desktop_entry(desktop_id: &str, contents: &str) -> Option<CatalogApplication> {
    let mut fields = BTreeMap::new();
    let mut in_desktop_entry = false;
    for line in contents.lines().map(str::trim) {
        if line.starts_with('[') {
            in_desktop_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_entry || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        fields.entry(key).or_insert(value);
    }
    if fields.get("Type") != Some(&"Application")
        || fields.get("NoDisplay") == Some(&"true")
        || fields.get("Hidden") == Some(&"true")
    {
        return None;
    }
    let id = *fields.get("X-Outpost-Application-ID")?;
    if !valid_identifier(id) || !valid_desktop_id(desktop_id) {
        return None;
    }
    let title = fields.get("Name")?.trim();
    let icon = fields.get("Icon")?.trim();
    if title.is_empty() || icon.is_empty() {
        return None;
    }
    let categories = split_list(
        fields
            .get("X-Outpost-Categories")
            .or_else(|| fields.get("Categories"))
            .copied()
            .unwrap_or(""),
    );
    let keywords = split_list(fields.get("Keywords").copied().unwrap_or(""));
    let launch = application(id).map_or_else(
        || ApplicationLaunch::Desktop(desktop_id.to_owned()),
        |spec| ApplicationLaunch::BuiltIn(spec.id),
    );
    Some(CatalogApplication {
        id: id.to_owned(),
        title: title.to_owned(),
        icon: icon.to_owned(),
        categories,
        keywords,
        launch,
    })
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(';')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .collect()
}

fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn valid_desktop_id(value: &str) -> bool {
    value.len() <= 255
        && value.ends_with(".desktop")
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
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
        detail: "Theme and background for this Workspace",
        trailing: "›",
        keywords: &["theme", "dark", "light", "background"],
        action: SearchAction::OpenSetting("appearance"),
    },
    SearchResult {
        section: "Settings",
        icon: "network-wireless-symbolic",
        title: "Network",
        detail: "Global network connection and Wi-Fi radio",
        trailing: "›",
        keywords: &["network", "wifi", "internet"],
        action: SearchAction::OpenSetting("network"),
    },
    SearchResult {
        section: "Settings",
        icon: "preferences-desktop-accessibility-symbolic",
        title: "Accessibility",
        detail: "Global contrast and reduced motion",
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

fn matches_category(category: &str, tag: &str) -> bool {
    category == tag || (category == "Games" && matches!(tag, "Play" | "Game"))
}

pub fn matches_application(spec: ApplicationSpec, category: &str, query: &str) -> bool {
    (category == "All"
        || spec
            .categories
            .iter()
            .any(|tag| matches_category(category, tag)))
        && matches_text(spec.title, spec.keywords, query)
}

pub fn matches_catalog_application(spec: &CatalogApplication, category: &str, query: &str) -> bool {
    (category == "All"
        || spec
            .categories
            .iter()
            .any(|tag| matches_category(category, tag)))
        && matches_owned_text(&spec.title, &spec.keywords, query)
}

pub fn application_tiles<'a, T>(
    cards: &'a [(CatalogApplication, T)],
    category: &'a str,
    query: &'a str,
) -> impl Iterator<Item = (i32, i32, &'a T)> {
    cards
        .iter()
        .filter(move |(spec, _)| matches_catalog_application(spec, category, query))
        .enumerate()
        .map(|(index, (_, card))| {
            let index = i32::try_from(index).expect("application count fits i32");
            (index % 4, index / 4, card)
        })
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
        || keywords
            .iter()
            .any(|keyword| keyword.to_ascii_lowercase().contains(&query))
}

fn matches_owned_text(title: &str, keywords: &[String], query: &str) -> bool {
    let query = query.trim().to_ascii_lowercase();
    query.is_empty()
        || title.to_ascii_lowercase().contains(&query)
        || keywords.iter().any(|keyword| keyword.contains(&query))
}

#[cfg(test)]
mod tests {
    use std::{fs, time::SystemTime};

    use super::{
        APPLICATIONS, ApplicationLaunch, SEARCH_RESULTS, SearchAction, accepts_file_drop,
        application, application_catalog_from_dirs, matches_application, matches_search_result,
        opens_files_panel,
    };

    #[test]
    fn application_filter_combines_category_and_query() {
        let terminal = APPLICATIONS[0];
        assert!(matches_application(terminal, "All", "shell"));
        assert!(matches_application(terminal, "System", "term"));
        assert!(!matches_application(terminal, "Create", "term"));
    }

    #[test]
    fn games_filter_includes_builtin_and_installed_games() {
        for id in ["minesweeper", "pinball"] {
            assert!(matches_application(application(id).unwrap(), "Games", ""));
        }
        assert!(!matches_application(APPLICATIONS[0], "Games", ""));
        let game = super::parse_outpost_desktop_entry(
            "org.resf.Outpost.Solitaire.desktop",
            include_str!("../../../applications/solitaire/data/org.resf.Outpost.Solitaire.desktop"),
        )
        .unwrap();
        assert_eq!(game.title, "Solitaire");
        assert_eq!(game.icon, "outpost-solitaire");
        let pinball = super::parse_outpost_desktop_entry(
            "org.resf.Outpost.Pinball.desktop",
            include_str!("../../../applications/pinball/data/org.resf.Outpost.Pinball.desktop"),
        )
        .unwrap();
        assert_eq!(pinball.title, "Pinball");
        assert_eq!(application("pinball").unwrap().title, pinball.title);
        assert!(super::matches_catalog_application(&game, "Games", "sol"));
        assert!(!super::matches_catalog_application(
            &game, "Games", "editor"
        ));
        assert!(!super::matches_catalog_application(&game, "Work", ""));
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
        for id in [
            "terminal",
            "browser",
            "text-editor",
            "minesweeper",
            "pinball",
        ] {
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

    #[test]
    fn filtered_tiles_fill_each_row_from_the_left() {
        let cards: Vec<_> = application_catalog_from_dirs(vec![])
            .into_iter()
            .map(|app| (app, ()))
            .collect();
        let positions = |category: &str, query: &str| {
            super::application_tiles(&cards, category, query)
                .map(|(x, y, _)| (x, y))
                .collect::<Vec<_>>()
        };
        assert_eq!(positions("Games", ""), [(0, 0), (1, 0)]);
        assert_eq!(positions("All", "pinball"), [(0, 0)]);
        assert_eq!(positions("All", "")[4], (0, 1));
    }

    #[test]
    fn favorites_follow_display_order_after_starring_and_unstarring() {
        let catalog = application_catalog_from_dirs(vec![]);
        let titles = |ids: &[String]| {
            super::favorites_in_catalog_order(&catalog, ids)
                .map(|app| app.title.clone())
                .collect::<Vec<_>>()
        };
        let mut ids = vec!["terminal".to_owned(), "browser".to_owned()];
        assert_eq!(titles(&ids), ["Browser", "Terminal"]);
        ids.push("files".to_owned());
        assert_eq!(titles(&ids), ["Browser", "Files", "Terminal"]);
        ids.remove(1);
        assert_eq!(titles(&ids), ["Files", "Terminal"]);
    }

    #[test]
    fn installed_outpost_catalog_is_reloaded_from_desktop_configuration() {
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory = std::env::temp_dir().join(format!(
            "outpost-application-catalog-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&directory).unwrap();
        let desktop = directory.join("org.resf.Outpost.Stacks.desktop");
        fs::write(
            &desktop,
            "[Desktop Entry]\nType=Application\nName=Stacks\nIcon=outpost-stacks\nKeywords=blocks;game;\nX-Outpost-Application-ID=stacks\nX-Outpost-Categories=Play;\n",
        )
        .unwrap();

        let first = application_catalog_from_dirs(vec![directory.clone()]);
        assert!(first.iter().map(|app| app.title.to_lowercase()).is_sorted());
        let stacks = first
            .iter()
            .find(|application| application.id == "stacks")
            .expect("newly installed application");
        assert_eq!(stacks.title, "Stacks");
        assert_eq!(
            stacks.launch,
            ApplicationLaunch::Desktop("org.resf.Outpost.Stacks.desktop".to_owned())
        );

        fs::write(
            &desktop,
            "[Desktop Entry]\nType=Application\nName=alpha Stacks Deluxe\nIcon=outpost-stacks\nKeywords=blocks;game;\nX-Outpost-Application-ID=stacks\nX-Outpost-Categories=Play;\n",
        )
        .unwrap();
        let second = application_catalog_from_dirs(vec![directory.clone()]);
        assert_eq!(second[0].id, "stacks");
        assert_eq!(second[0].title, "alpha Stacks Deluxe");
        fs::remove_dir_all(directory).unwrap();
    }
}
