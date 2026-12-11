#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IndentStyle {
    Spaces,
    Tabs,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IndentSettings {
    pub style: IndentStyle,
    pub width: u8,
}

impl Default for IndentSettings {
    fn default() -> Self {
        Self {
            style: IndentStyle::Spaces,
            width: 4,
        }
    }
}

impl IndentSettings {
    pub fn unit(self) -> String {
        match self.style {
            IndentStyle::Spaces => " ".repeat(usize::from(self.width.clamp(1, 8))),
            IndentStyle::Tabs => "\t".to_owned(),
        }
    }

    pub fn normalized(self) -> Self {
        Self {
            width: self.width.clamp(1, 8),
            ..self
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NewlineAction {
    Insert(String),
    EndList { remove_chars: usize },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PairAction {
    Insert(char),
    Skip,
    None,
}

pub fn pair_action(typed: char, previous: Option<char>, next: Option<char>) -> PairAction {
    if next == Some(typed) && matches!(typed, ')' | ']' | '\'' | '"') {
        return PairAction::Skip;
    }
    match typed {
        '(' => PairAction::Insert(')'),
        '[' => PairAction::Insert(']'),
        '\'' | '"' if previous.is_none_or(|character| !character.is_alphanumeric()) => {
            PairAction::Insert(typed)
        }
        _ => PairAction::None,
    }
}

pub fn dedent_closing_prefix(prefix: &str, settings: IndentSettings) -> Option<String> {
    if prefix.is_empty() || !prefix.chars().all(char::is_whitespace) {
        return None;
    }
    let dedented = unindent_lines(prefix, settings);
    (dedented != prefix).then_some(dedented)
}

pub fn should_pair_fence(source_before_line: &str, line_prefix: &str) -> bool {
    line_prefix.trim_start() == "``"
        && source_before_line
            .lines()
            .filter(|line| line.trim_start().starts_with("```"))
            .count()
            % 2
            == 0
}

pub fn fence_block_completion(line_prefix: &str) -> Option<(String, usize)> {
    let indent = line_prefix.strip_suffix("``")?;
    if !indent.chars().all(char::is_whitespace) {
        return None;
    }
    let insertion = format!("`\n{indent}\n{indent}```");
    Some((insertion, 1))
}

pub fn prebuilt_fence_body_offset(
    line_before_cursor: &str,
    source_after_cursor: &str,
) -> Option<usize> {
    let indent: String = line_before_cursor
        .chars()
        .take_while(|character| character.is_whitespace())
        .collect();
    let opener = line_before_cursor.strip_prefix(&indent)?;
    if !opener.starts_with("```") || opener[3..].contains('`') {
        return None;
    }
    let paired_tail = format!("\n{indent}\n{indent}```");
    source_after_cursor
        .starts_with(&paired_tail)
        .then_some(1 + indent.chars().count())
}

pub fn paired_fence_newline(
    line_before_cursor: &str,
    line_after_cursor: &str,
) -> Option<(String, i32)> {
    let indent: String = line_before_cursor
        .chars()
        .take_while(|character| character.is_whitespace())
        .collect();
    let opener = line_before_cursor.strip_prefix(&indent)?;
    if !opener.starts_with("```")
        || opener[3..].contains('`')
        || line_after_cursor.trim_end() != "```"
    {
        return None;
    }
    let insertion = format!("\n{indent}\n{indent}");
    let cursor_back = 1_i32.saturating_add(indent.chars().count().min(i32::MAX as usize) as i32);
    Some((insertion, cursor_back))
}

pub fn newline_action(line_before_cursor: &str, settings: IndentSettings) -> NewlineAction {
    let indent_end = line_before_cursor
        .char_indices()
        .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
        .unwrap_or(line_before_cursor.len());
    let indent = &line_before_cursor[..indent_end];
    let rest = &line_before_cursor[indent_end..];

    if let Some((marker, content)) = unordered_marker(rest) {
        if content.trim().is_empty() {
            return NewlineAction::EndList {
                remove_chars: indent.chars().count() + marker.chars().count(),
            };
        }
        let next_marker = if marker.contains("[") {
            format!("{}- [ ] ", indent)
        } else {
            format!("{indent}{marker}")
        };
        return NewlineAction::Insert(format!("\n{next_marker}"));
    }

    if let Some((mut path, marker_len, content)) = ordered_marker(rest) {
        if content.trim().is_empty() {
            return NewlineAction::EndList {
                remove_chars: indent.chars().count() + marker_len,
            };
        }
        if let Some(number) = path.last_mut() {
            *number = number.saturating_add(1);
        }
        return NewlineAction::Insert(format!("\n{indent}{}", ordered_prefix(&path)));
    }

    let code_indent = if rest.trim_end().ends_with('{') {
        settings.normalized().unit()
    } else {
        String::new()
    };
    NewlineAction::Insert(format!("\n{indent}{code_indent}"))
}

pub fn normalize_ordered_lists(source: &str) -> String {
    #[derive(Clone)]
    struct Level {
        indent: String,
        prefix: Vec<u64>,
        next: u64,
    }

    let mut result = String::with_capacity(source.len());
    let mut levels: Vec<Level> = Vec::new();

    for line in source.split_inclusive('\n') {
        let (body, ending) = line
            .strip_suffix('\n')
            .map_or((line, ""), |body| (body, "\n"));
        let indent_end = body
            .char_indices()
            .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
            .unwrap_or(body.len());
        let indent = &body[..indent_end];
        let rest = &body[indent_end..];
        levels.retain(|level| indent.starts_with(&level.indent));

        if let Some((parsed, marker_len, _)) = ordered_marker(rest) {
            let expected = if let Some(level) = levels
                .iter_mut()
                .find(|level| level.indent.as_str() == indent)
            {
                let mut path = level.prefix.clone();
                path.push(level.next);
                level.next = level.next.saturating_add(1);
                path
            } else {
                let prefix = levels
                    .iter()
                    .filter(|level| {
                        level.indent.len() < indent.len() && indent.starts_with(&level.indent)
                    })
                    .max_by_key(|level| level.indent.len())
                    .map(|level| {
                        let mut path = level.prefix.clone();
                        path.push(level.next.saturating_sub(1));
                        path
                    })
                    .unwrap_or_default();
                let first = if indent.is_empty() {
                    parsed.first().copied().unwrap_or(1)
                } else {
                    1
                };
                let mut path = prefix.clone();
                path.push(first);
                levels.push(Level {
                    indent: indent.to_owned(),
                    prefix,
                    next: first.saturating_add(1),
                });
                path
            };
            result.push_str(indent);
            result.push_str(&ordered_prefix(&expected));
            result.push_str(&rest[marker_len..]);
            result.push_str(ending);
            continue;
        }

        if body.trim().is_empty() {
            levels.clear();
        } else if unordered_marker(rest).is_some() {
            levels.retain(|level| {
                level.indent.len() < indent.len() && indent.starts_with(&level.indent)
            });
        } else if levels
            .iter()
            .all(|level| indent.len() <= level.indent.len() || !indent.starts_with(&level.indent))
        {
            levels.clear();
        }
        result.push_str(line);
    }

    result
}

fn unordered_marker(rest: &str) -> Option<(&str, &str)> {
    for marker in ["- [ ] ", "- [x] ", "- [X] ", "- ", "* ", "+ "] {
        if let Some(content) = rest.strip_prefix(marker) {
            return Some((marker, content));
        }
    }
    None
}

fn ordered_marker(rest: &str) -> Option<(Vec<u64>, usize, &str)> {
    let bytes = rest.as_bytes();
    let mut index = 0;
    let mut path = Vec::new();
    loop {
        let start = index;
        while bytes.get(index).is_some_and(u8::is_ascii_digit) {
            index += 1;
        }
        if start == index || bytes.get(index) != Some(&b'.') {
            return None;
        }
        path.push(rest[start..index].parse().ok()?);
        index += 1;
        if bytes.get(index) == Some(&b' ') {
            index += 1;
            return Some((path, index, &rest[index..]));
        }
    }
}

fn ordered_prefix(path: &[u64]) -> String {
    format!(
        "{}. ",
        path.iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(".")
    )
}

pub fn is_list_item(line: &str) -> bool {
    let rest = line.trim_start_matches([' ', '\t']);
    unordered_marker(rest).is_some() || ordered_marker(rest).is_some()
}

pub fn indent_lines(text: &str, settings: IndentSettings) -> String {
    let unit = settings.normalized().unit();
    text.split_inclusive('\n')
        .map(|line| format!("{unit}{line}"))
        .collect()
}

pub fn unindent_lines(text: &str, settings: IndentSettings) -> String {
    let unit = settings.normalized().unit();
    text.split_inclusive('\n')
        .map(|line| {
            if let Some(rest) = line.strip_prefix(&unit) {
                rest.to_owned()
            } else if settings.style == IndentStyle::Spaces {
                let removable = line
                    .chars()
                    .take_while(|ch| *ch == ' ')
                    .count()
                    .min(usize::from(settings.width.clamp(1, 8)));
                line[removable..].to_owned()
            } else {
                line.to_owned()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continues_bullets_tasks_and_ordered_lists() {
        let settings = IndentSettings::default();
        assert_eq!(
            newline_action("  - item", settings),
            NewlineAction::Insert("\n  - ".into())
        );
        assert_eq!(
            newline_action("\t- [x] done", settings),
            NewlineAction::Insert("\n\t- [ ] ".into())
        );
        assert_eq!(
            newline_action("9. item", settings),
            NewlineAction::Insert("\n10. ".into())
        );
        assert_eq!(
            newline_action("    * nested", settings),
            NewlineAction::Insert("\n    * ".into())
        );
        assert_eq!(
            newline_action("\t2. nested", settings),
            NewlineAction::Insert("\n\t3. ".into())
        );
        assert_eq!(
            newline_action("\t1.1. nested", settings),
            NewlineAction::Insert("\n\t1.2. ".into())
        );
        assert_eq!(
            newline_action("    - [x] nested task", settings),
            NewlineAction::Insert("\n    - [ ] ".into())
        );
    }

    #[test]
    fn recognizes_and_indents_nested_list_items_without_changing_markers() {
        let settings = IndentSettings {
            style: IndentStyle::Spaces,
            width: 2,
        };
        for item in [
            "- bullet",
            "  * child",
            "10. numbered",
            "  1.1. child",
            "  - [ ] task",
        ] {
            assert!(is_list_item(item));
        }
        assert!(!is_list_item("ordinary text"));
        assert_eq!(indent_lines("- child", settings), "  - child");
        assert_eq!(unindent_lines("  - child", settings), "- child");
    }

    #[test]
    fn ordered_lists_normalize_after_deletion_and_nesting() {
        assert_eq!(
            normalize_ordered_lists("1. first\n4. fourth\n"),
            "1. first\n2. fourth\n"
        );
        assert_eq!(
            normalize_ordered_lists(
                "1. parent\n    2. newly nested\n    8. nested sibling\n4. parent sibling\n"
            ),
            "1. parent\n    1.1. newly nested\n    1.2. nested sibling\n2. parent sibling\n"
        );
        assert_eq!(
            normalize_ordered_lists(
                "1. parent\n    1.1. child\n        9. grandchild\n    8. child sibling\n"
            ),
            "1. parent\n    1.1. child\n        1.1.1. grandchild\n    1.2. child sibling\n"
        );
        assert_eq!(
            normalize_ordered_lists("9. custom start\n14. next\n\n5. separate\n"),
            "9. custom start\n10. next\n\n5. separate\n"
        );
        assert_eq!(
            normalize_ordered_lists("1. parent\n\t2. child\n\t8. child sibling\n"),
            "1. parent\n\t1.1. child\n\t1.2. child sibling\n"
        );
    }

    #[test]
    fn empty_list_item_ends_the_list() {
        assert_eq!(
            newline_action("    - ", IndentSettings::default()),
            NewlineAction::EndList { remove_chars: 6 }
        );
        assert_eq!(
            newline_action("3. ", IndentSettings::default()),
            NewlineAction::EndList { remove_chars: 3 }
        );
    }

    #[test]
    fn preserves_ordinary_indentation() {
        assert_eq!(
            newline_action("\t  code", IndentSettings::default()),
            NewlineAction::Insert("\n\t  ".into())
        );
    }

    #[test]
    fn opening_brace_adds_one_configured_indentation_level() {
        assert_eq!(
            newline_action("int main(void) {", IndentSettings::default()),
            NewlineAction::Insert("\n    ".into())
        );
        assert_eq!(
            newline_action(
                "  if (ready) {   ",
                IndentSettings {
                    style: IndentStyle::Spaces,
                    width: 2,
                },
            ),
            NewlineAction::Insert("\n    ".into())
        );
        assert_eq!(
            newline_action(
                "\twhile (ready) {",
                IndentSettings {
                    style: IndentStyle::Tabs,
                    width: 8,
                },
            ),
            NewlineAction::Insert("\n\t\t".into())
        );
    }

    #[test]
    fn indentation_policy_controls_inserted_unit() {
        assert_eq!(IndentSettings::default().unit(), "    ");
        assert_eq!(
            IndentSettings {
                style: IndentStyle::Spaces,
                width: 2
            }
            .unit(),
            "  "
        );
        assert_eq!(
            IndentSettings {
                style: IndentStyle::Tabs,
                width: 8
            }
            .unit(),
            "\t"
        );
    }

    #[test]
    fn closing_brace_dedents_only_an_indented_empty_line() {
        let spaces = IndentSettings::default();
        assert_eq!(
            dedent_closing_prefix("        ", spaces),
            Some("    ".into())
        );
        assert_eq!(dedent_closing_prefix("    value", spaces), None);
        assert_eq!(dedent_closing_prefix("", spaces), None);
        let tabs = IndentSettings {
            style: IndentStyle::Tabs,
            width: 4,
        };
        assert_eq!(dedent_closing_prefix("\t\t", tabs), Some("\t".into()));
    }

    #[test]
    fn single_line_pairs_insert_or_step_over_without_breaking_apostrophes() {
        assert_eq!(pair_action('(', Some('f'), None), PairAction::Insert(')'));
        assert_eq!(
            pair_action('"', Some('('), Some(')')),
            PairAction::Insert('"')
        );
        assert_eq!(pair_action('"', Some('o'), Some('"')), PairAction::Skip);
        assert_eq!(pair_action('\'', Some('n'), None), PairAction::None);
        assert_eq!(pair_action(')', Some('"'), Some(')')), PairAction::Skip);
    }

    #[test]
    fn fenced_code_pair_opens_once_and_expands_around_the_caret() {
        assert!(should_pair_fence("paragraph\n", "  ``"));
        assert!(!should_pair_fence("```rust\ncode\n", "``"));
        assert_eq!(
            fence_block_completion("  ``"),
            Some(("`\n  \n  ```".into(), 1))
        );
        assert_eq!(
            prebuilt_fence_body_offset("  ```rust", "\n  \n  ```"),
            Some(3)
        );
        assert_eq!(prebuilt_fence_body_offset("```python", "\n\n```"), Some(1));
        assert_eq!(prebuilt_fence_body_offset("```", "\ncode\n```"), None);
        assert_eq!(
            paired_fence_newline("  ```rust", "```"),
            Some(("\n  \n  ".into(), 3))
        );
        assert_eq!(paired_fence_newline("not a fence", "```"), None);
    }
}
