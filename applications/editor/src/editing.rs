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

    if let Some((number, marker_len, content)) = ordered_marker(rest) {
        if content.trim().is_empty() {
            return NewlineAction::EndList {
                remove_chars: indent.chars().count() + marker_len,
            };
        }
        return NewlineAction::Insert(format!("\n{indent}{}. ", number.saturating_add(1)));
    }

    let code_indent = if rest.trim_end().ends_with('{') {
        settings.normalized().unit()
    } else {
        String::new()
    };
    NewlineAction::Insert(format!("\n{indent}{code_indent}"))
}

pub fn ordered_continuation(line_before_cursor: &str) -> Option<(String, u64)> {
    let indent_end = line_before_cursor
        .char_indices()
        .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
        .unwrap_or(line_before_cursor.len());
    let indent = &line_before_cursor[..indent_end];
    let (number, _, content) = ordered_marker(&line_before_cursor[indent_end..])?;
    (!content.trim().is_empty()).then(|| (indent.to_owned(), number.saturating_add(1)))
}

pub fn renumber_ordered_tail(tail: &str, indent: &str, mut number: u64) -> String {
    let mut result = String::with_capacity(tail.len());
    let mut renumbering = true;

    for line in tail.split_inclusive('\n') {
        if !renumbering {
            result.push_str(line);
            continue;
        }
        let (body, ending) = line
            .strip_suffix('\n')
            .map_or((line, ""), |body| (body, "\n"));
        if body.trim().is_empty() {
            renumbering = false;
            result.push_str(line);
            continue;
        }
        let indent_end = body
            .char_indices()
            .find_map(|(index, ch)| (!matches!(ch, ' ' | '\t')).then_some(index))
            .unwrap_or(body.len());
        let line_indent = &body[..indent_end];
        let rest = &body[indent_end..];

        if line_indent == indent {
            if ordered_marker(rest).is_some() {
                let digits = rest.chars().take_while(char::is_ascii_digit).count();
                result.push_str(indent);
                result.push_str(&number.to_string());
                result.push_str(&rest[digits..]);
                result.push_str(ending);
                number = number.saturating_add(1);
                continue;
            }
            renumbering = false;
        } else if line_indent.starts_with(indent) && line_indent.len() > indent.len() {
            result.push_str(line);
            continue;
        } else {
            renumbering = false;
        }
        result.push_str(line);
    }

    result
}

pub fn normalize_ordered_lists(source: &str) -> String {
    let mut result = String::with_capacity(source.len());
    let mut levels: Vec<(String, u64)> = Vec::new();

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
        levels.retain(|(level, _)| indent.starts_with(level));

        if let Some((parsed, _, _)) = ordered_marker(rest) {
            let digits = rest.chars().take_while(char::is_ascii_digit).count();
            let expected = if let Some((_, next)) = levels
                .iter_mut()
                .find(|(level, _)| level.as_str() == indent)
            {
                let expected = *next;
                *next = next.saturating_add(1);
                expected
            } else {
                let first = if indent.is_empty() { parsed } else { 1 };
                levels.push((indent.to_owned(), first.saturating_add(1)));
                first
            };
            result.push_str(indent);
            result.push_str(&expected.to_string());
            result.push_str(&rest[digits..]);
            result.push_str(ending);
            continue;
        }

        if body.trim().is_empty() {
            levels.clear();
        } else if unordered_marker(rest).is_some() {
            levels.retain(|(level, _)| level.len() < indent.len() && indent.starts_with(level));
        } else if levels
            .iter()
            .all(|(level, _)| indent.len() <= level.len() || !indent.starts_with(level))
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

fn ordered_marker(rest: &str) -> Option<(u64, usize, &str)> {
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 || !rest[digits..].starts_with(". ") {
        return None;
    }
    let number = rest[..digits].parse().ok()?;
    Some((number, digits + 2, &rest[digits + 2..]))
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
        for item in ["- bullet", "  * child", "10. numbered", "  - [ ] task"] {
            assert!(is_list_item(item));
        }
        assert!(!is_list_item("ordinary text"));
        assert_eq!(indent_lines("- child", settings), "  - child");
        assert_eq!(unindent_lines("  - child", settings), "- child");
    }

    #[test]
    fn inserted_ordered_items_renumber_later_siblings_only() {
        assert_eq!(ordered_continuation("1. first"), Some(("".into(), 2)));
        assert_eq!(
            renumber_ordered_tail(
                "2. previous second\n    1. nested child\n3. previous third\n",
                "",
                3,
            ),
            "3. previous second\n    1. nested child\n4. previous third\n"
        );
        assert_eq!(
            renumber_ordered_tail("    5. child\n2. parent sibling\n", "    ", 2),
            "    2. child\n2. parent sibling\n"
        );
        assert_eq!(
            renumber_ordered_tail("2. sibling\n\n2. separate list\n", "", 3),
            "3. sibling\n\n2. separate list\n"
        );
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
            "1. parent\n    1. newly nested\n    2. nested sibling\n2. parent sibling\n"
        );
        assert_eq!(
            normalize_ordered_lists("9. custom start\n14. next\n\n5. separate\n"),
            "9. custom start\n10. next\n\n5. separate\n"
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
