use std::{fs, path::Path};

const COMMANDS: &[&str] = &[
    "e ", "e! ", "h", "help", "new", "o ", "o! ", "q", "q!", "qa", "qa!", "saveas ", "saveas! ",
    "tabnew", "w", "w!", "wq", "wq!", "wqa", "wqa!", "x", "x!",
];

const PATH_COMMANDS: &[&str] = &["e", "o", "saveas", "w", "wq", "x"];
const MAX_PATH_COMPLETIONS: usize = 8;

pub fn typed_completion_input(text: &str, selection: Option<(i32, i32)>) -> String {
    let Some((start, end)) = selection else {
        return text.to_owned();
    };
    let selection_start = start.min(end).max(0) as usize;
    let selection_end = start.max(end).max(0) as usize;
    if selection_end == text.chars().count() {
        text.chars().take(selection_start).collect()
    } else {
        text.to_owned()
    }
}

pub fn ex_completions(input: &str, working_directory: &Path) -> Vec<String> {
    completions(input, working_directory, false)
}

pub fn ex_tab_completions(input: &str, working_directory: &Path) -> Vec<String> {
    completions(input, working_directory, true)
}

fn completions(input: &str, working_directory: &Path, explicit: bool) -> Vec<String> {
    let input = input.strip_prefix(':').unwrap_or(input);
    if let Some((command, argument)) = input.split_once(char::is_whitespace)
        && PATH_COMMANDS.contains(&command.strip_suffix('!').unwrap_or(command))
    {
        return path_completions(command, argument.trim_start(), working_directory, explicit);
    }

    COMMANDS
        .iter()
        .filter(|candidate| candidate.starts_with(input))
        .map(|candidate| (*candidate).to_owned())
        .collect()
}

pub fn tab_completion(input: &str, candidates: &[String]) -> Option<String> {
    let mut common = candidates.first()?.clone();
    for candidate in candidates.iter().skip(1) {
        while !candidate.starts_with(&common) {
            common.pop()?;
        }
    }
    (common.len() > input.len()).then_some(common)
}

fn path_completions(
    command: &str,
    argument: &str,
    working_directory: &Path,
    explicit: bool,
) -> Vec<String> {
    let requested = Path::new(argument);
    let ends_with_separator = argument.ends_with(std::path::MAIN_SEPARATOR);
    let (display_parent, search_parent, prefix) = if requested.is_absolute() {
        if ends_with_separator {
            (
                requested.to_path_buf(),
                requested.to_path_buf(),
                String::new(),
            )
        } else {
            (
                requested.parent().unwrap_or(Path::new("/")).to_path_buf(),
                requested.parent().unwrap_or(Path::new("/")).to_path_buf(),
                requested
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("")
                    .to_owned(),
            )
        }
    } else {
        let display_parent = if ends_with_separator {
            requested
        } else {
            requested.parent().unwrap_or(Path::new(""))
        };
        let prefix = if ends_with_separator {
            ""
        } else {
            requested
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("")
        };
        (
            display_parent.to_path_buf(),
            working_directory.join(display_parent),
            prefix.to_owned(),
        )
    };
    if prefix.is_empty() && !explicit {
        return Vec::new();
    }

    let mut candidates = fs::read_dir(search_parent)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            if !name.starts_with(&prefix) {
                return None;
            }
            if name.starts_with('.') && !prefix.starts_with('.') {
                return None;
            }
            let mut display = display_parent.join(name).display().to_string();
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                display.push(std::path::MAIN_SEPARATOR);
            }
            Some(format!("{command} {display}"))
        })
        .collect::<Vec<_>>();
    candidates.sort();
    candidates.truncate(MAX_PATH_COMPLETIONS);
    candidates
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(1);

    fn test_directory() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "outpost-editor-completion-{}-{}",
            std::process::id(),
            NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        path
    }

    #[test]
    fn completes_commands_and_accepts_the_common_prefix() {
        assert_eq!(ex_completions("he", Path::new("/")), ["help"]);
        let candidates = ex_completions("q", Path::new("/"));
        assert_eq!(tab_completion("q", &candidates), None);
        assert_eq!(
            tab_completion("sa", &ex_completions("sa", Path::new("/"))),
            Some("saveas".to_owned())
        );
        assert_eq!(
            tab_completion("saveas", &ex_completions("saveas", Path::new("/"))),
            None
        );
    }

    #[test]
    fn tab_stops_at_the_shared_prefix_before_showing_choices() {
        let candidates = vec!["o testdir/".to_owned(), "o testfile".to_owned()];
        assert_eq!(
            tab_completion("o t", &candidates),
            Some("o test".to_owned())
        );
        assert_eq!(tab_completion("o test", &candidates), None);
    }

    #[test]
    fn inline_suggestion_does_not_replace_the_typed_prefix() {
        assert_eq!(typed_completion_input("o testfile", Some((3, 10))), "o t");
        assert_eq!(typed_completion_input("o testfile", None), "o testfile");
        assert_eq!(
            typed_completion_input("o testfile", Some((2, 6))),
            "o testfile"
        );
    }

    #[test]
    fn completes_relative_and_absolute_paths_without_hiding_extensionless_files() {
        let home = test_directory();
        fs::write(home.join("testfile"), "document").unwrap();
        fs::write(home.join("text.md"), "document").unwrap();
        fs::create_dir(home.join("templates")).unwrap();
        fs::write(home.join("templates").join("template.md"), "document").unwrap();
        fs::write(home.join(".test-secret"), "document").unwrap();

        assert!(ex_completions("o ", &home).is_empty());
        assert!(ex_completions("o templates/", &home).is_empty());
        assert_eq!(
            ex_tab_completions("o templates/", &home),
            ["o templates/template.md".to_owned()]
        );

        assert_eq!(ex_completions("o test", &home), ["o testfile".to_owned()]);
        assert_eq!(ex_completions("e tem", &home), ["e templates/".to_owned()]);
        assert_eq!(
            ex_completions(&format!("o {}/tex", home.display()), &home),
            [format!("o {}/text.md", home.display())]
        );
        assert_eq!(
            ex_completions("o .test", &home),
            ["o .test-secret".to_owned()]
        );

        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn every_relative_path_uses_the_starting_directory() {
        let working_directory = test_directory();
        fs::write(working_directory.join("testfile"), "document").unwrap();

        for command in PATH_COMMANDS {
            assert_eq!(
                ex_completions(&format!("{command} test"), &working_directory),
                [format!("{command} testfile")]
            );
        }

        fs::remove_dir_all(working_directory).unwrap();
    }

    #[test]
    fn every_file_taking_command_uses_path_completion() {
        let home = test_directory();
        fs::write(home.join("testfile"), "document").unwrap();

        for command in PATH_COMMANDS {
            assert_eq!(
                ex_tab_completions(&format!("{command} t"), &home),
                [format!("{command} testfile")],
                "{command} should complete filesystem arguments"
            );
        }

        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn forced_file_commands_keep_path_completion() {
        let home = test_directory();
        fs::write(home.join("testfile"), "document").unwrap();

        for command in PATH_COMMANDS {
            let command = format!("{command}!");
            assert_eq!(
                ex_tab_completions(&format!("{command} t"), &home),
                [format!("{command} testfile")]
            );
        }

        fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn caps_path_suggestions_to_a_compact_list() {
        let home = test_directory();
        for index in 0..12 {
            fs::write(home.join(format!("note-{index}")), "document").unwrap();
        }

        let candidates = ex_completions("o n", &home);
        assert_eq!(candidates.len(), MAX_PATH_COMPLETIONS);
        assert_eq!(candidates.first().unwrap(), "o note-0");

        fs::remove_dir_all(home).unwrap();
    }
}
