use std::ops::Range;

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

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TableTabAction {
    MoveTo(usize),
    InsertRow {
        offset: usize,
        text: String,
        cursor: usize,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LinewisePaste {
    pub offset: usize,
    pub text: String,
    pub cursor: usize,
}

pub fn vim_normal_cursor(source: &str, insert_cursor: usize) -> usize {
    let chars = source.chars().collect::<Vec<_>>();
    let cursor = insert_cursor.min(chars.len());
    if cursor > 0 && chars[cursor - 1] != '\n' {
        cursor - 1
    } else {
        cursor
    }
}

pub fn vim_delete_char_range(source: &str, cursor: usize, count: usize) -> Range<usize> {
    let chars = source.chars().collect::<Vec<_>>();
    let start = cursor.min(chars.len());
    let mut end = start;
    while end < chars.len() && end - start < count && chars[end] != '\n' {
        end += 1;
    }
    start..end
}

pub fn vim_cursor_after_delete(source: &str, requested: usize) -> usize {
    let chars = source.chars().collect::<Vec<_>>();
    let cursor = requested.min(chars.len());
    if cursor < chars.len() && chars[cursor] != '\n' {
        cursor
    } else if cursor > 0 && chars[cursor - 1] != '\n' {
        cursor - 1
    } else {
        cursor
    }
}

pub fn vim_delete_line_range(source: &str, cursor: usize, count: usize) -> Range<usize> {
    let chars = source.chars().collect::<Vec<_>>();
    let cursor = cursor.min(chars.len());
    let mut start = chars[..cursor]
        .iter()
        .rposition(|character| *character == '\n')
        .map_or(0, |newline| newline + 1);
    let mut end = start;
    let mut reached_unterminated_end = false;

    for _ in 0..count.max(1) {
        match chars[end..].iter().position(|character| *character == '\n') {
            Some(newline) => end += newline + 1,
            None => {
                end = chars.len();
                reached_unterminated_end = true;
                break;
            }
        }
    }

    // Deleting the final unterminated line also removes the separator before
    // it. The same rule makes `dd` on the empty line after a final newline
    // visibly remove that line instead of becoming a no-op.
    if reached_unterminated_end && start > 0 {
        start -= 1;
    }
    start..end
}

pub fn vim_linewise_register_text(source: &str, range: Range<usize>) -> String {
    let chars = source.chars().collect::<Vec<_>>();
    let start = range.start.min(chars.len());
    let end = range.end.min(chars.len()).max(start);
    let mut deleted = chars[start..end].iter().collect::<String>();

    // Deleting an unterminated final line includes the preceding separator so
    // the remaining buffer does not retain a blank line. That separator is
    // deletion geometry, not part of Vim's linewise register.
    if deleted.starts_with('\n') {
        deleted.remove(0);
    }
    if !deleted.ends_with('\n') {
        deleted.push('\n');
    }
    deleted
}

pub fn vim_linewise_paste(
    source: &str,
    cursor: usize,
    register: &str,
    before: bool,
    count: usize,
) -> LinewisePaste {
    let chars = source.chars().collect::<Vec<_>>();
    let cursor = cursor.min(chars.len());
    let line_start = chars[..cursor]
        .iter()
        .rposition(|character| *character == '\n')
        .map_or(0, |newline| newline + 1);
    let line_end = chars[cursor..]
        .iter()
        .position(|character| *character == '\n')
        .map_or(chars.len(), |newline| cursor + newline);
    let mut repeated = register.repeat(count.max(1));

    if before || source.is_empty() {
        if source.is_empty() {
            repeated.truncate(repeated.trim_end_matches('\n').len());
        }
        return LinewisePaste {
            offset: line_start,
            text: repeated,
            cursor: line_start,
        };
    }

    if line_end < chars.len() {
        let offset = line_end + 1;
        LinewisePaste {
            offset,
            text: repeated,
            cursor: offset,
        }
    } else {
        repeated.truncate(repeated.trim_end_matches('\n').len());
        LinewisePaste {
            offset: line_end,
            text: format!("\n{repeated}"),
            cursor: line_end + 1,
        }
    }
}

pub fn hard_wrap_markdown(source: &str, width: usize) -> String {
    let width = width.max(1);
    let trailing_newline = source.ends_with('\n');
    let lines = source.lines().collect::<Vec<_>>();
    let mut output = Vec::new();
    let mut paragraph = Vec::new();

    let flush = |paragraph: &mut Vec<&str>, output: &mut Vec<String>| {
        if paragraph.is_empty() {
            return;
        }
        let prose = paragraph
            .drain(..)
            .flat_map(str::split_whitespace)
            .collect::<Vec<_>>();
        let mut line = String::new();
        for word in prose {
            let next_width =
                line.chars().count() + usize::from(!line.is_empty()) + word.chars().count();
            if !line.is_empty() && next_width > width {
                output.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        output.push(line);
    };

    let mut fenced = false;
    for line in lines {
        let trimmed = line.trim_start();
        let fence = trimmed.starts_with("```") || trimmed.starts_with("~~~");
        let structural = fenced || fence || is_structural_markdown_line(line);
        if structural || line.trim().is_empty() {
            flush(&mut paragraph, &mut output);
            output.push(line.to_owned());
        } else {
            paragraph.push(line);
        }
        if fence {
            fenced = !fenced;
        }
    }
    flush(&mut paragraph, &mut output);

    let mut result = output.join("\n");
    if trailing_newline {
        result.push('\n');
    }
    result
}

pub fn hard_wrap_characters(source: &str, width: usize) -> String {
    let width = width.max(1);
    let trailing_newline = source.ends_with('\n');
    let mut output = Vec::new();
    for line in source.lines() {
        let characters = line.chars().collect::<Vec<_>>();
        if characters.is_empty() {
            output.push(String::new());
        } else {
            output.extend(
                characters
                    .chunks(width)
                    .map(|chunk| chunk.iter().collect::<String>()),
            );
        }
    }
    let mut result = output.join("\n");
    if trailing_newline {
        result.push('\n');
    }
    result
}

pub fn cursor_after_hard_wrap(source: &str, cursor: usize, wrapped: &str) -> usize {
    let wanted = source
        .chars()
        .take(cursor)
        .filter(|character| !character.is_whitespace())
        .count();
    if wanted == 0 {
        return 0;
    }
    let mut seen = 0;
    for (offset, character) in wrapped.chars().enumerate() {
        if !character.is_whitespace() {
            seen += 1;
            if seen == wanted {
                return offset + 1;
            }
        }
    }
    wrapped.chars().count()
}

pub fn cursor_after_character_wrap(source: &str, cursor: usize, wrapped: &str) -> usize {
    let wanted = source
        .chars()
        .take(cursor)
        .filter(|character| *character != '\n')
        .count();
    if wanted == 0 {
        return 0;
    }
    let mut seen = 0;
    for (offset, character) in wrapped.chars().enumerate() {
        if character != '\n' {
            seen += 1;
            if seen == wanted {
                return offset + 1;
            }
        }
    }
    wrapped.chars().count()
}

fn is_structural_markdown_line(line: &str) -> bool {
    let trimmed = line.trim_start();
    let indented = line.starts_with(' ') || line.starts_with('\t');
    indented
        || trimmed.starts_with('#')
        || trimmed.starts_with('>')
        || trimmed.starts_with('|')
        || trimmed.starts_with("---")
        || trimmed.starts_with("***")
        || trimmed.starts_with("___")
        || is_list_item(line)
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

pub fn table_newline(
    source_before_line: &str,
    line_before_cursor: &str,
    line_after_cursor: &str,
) -> Option<(String, i32)> {
    if !line_after_cursor.is_empty() {
        return None;
    }
    let columns = table_cell_ranges(line_before_cursor)?.len();
    let previous_lines: Vec<_> = source_before_line.lines().collect();
    let previous = previous_lines.last().copied();

    let current_is_delimiter = table_delimiter_columns(line_before_cursor) == Some(columns);
    if current_is_delimiter && previous.and_then(table_column_count) != Some(columns) {
        return None;
    }

    let belongs_to_table = current_is_delimiter
        || previous_lines
            .iter()
            .rev()
            .take_while(|line| table_column_count(line) == Some(columns))
            .any(|line| table_delimiter_columns(line) == Some(columns));
    let explicit_new_table = line_before_cursor.trim_start().starts_with('|')
        && line_before_cursor.trim_end().ends_with('|');
    if !belongs_to_table && !explicit_new_table {
        return None;
    }

    let blank = table_blank_row(columns);
    let insertion = if belongs_to_table {
        format!("\n{blank}")
    } else {
        let delimiter = table_delimiter_row(columns);
        format!("\n{delimiter}\n{blank}")
    };
    let blank_start = insertion.rfind('\n').map_or(0, |byte| byte + 1);
    let target = insertion[..blank_start + 2].chars().count();
    let cursor_back = insertion.chars().count().saturating_sub(target);
    Some((insertion, cursor_back.min(i32::MAX as usize) as i32))
}

pub fn table_tab_action(source: &str, cursor: usize, reverse: bool) -> Option<TableTabAction> {
    struct Line {
        start: usize,
        end: usize,
        cells: Option<Vec<std::ops::Range<usize>>>,
        delimiter: bool,
    }

    let mut lines = Vec::new();
    let mut start = 0;
    for line in source.split_inclusive('\n') {
        let body = line.strip_suffix('\n').unwrap_or(line);
        let end = start + body.chars().count();
        lines.push(Line {
            start,
            end,
            cells: table_cell_ranges(body),
            delimiter: table_delimiter_columns(body).is_some(),
        });
        start += line.chars().count();
    }
    if source.is_empty() || !source.ends_with('\n') {
        if lines.is_empty() {
            lines.push(Line {
                start: 0,
                end: 0,
                cells: None,
                delimiter: false,
            });
        }
    } else {
        lines.push(Line {
            start,
            end: start,
            cells: None,
            delimiter: false,
        });
    }

    let current = lines
        .iter()
        .position(|line| cursor >= line.start && cursor <= line.end)?;
    let (delimiter_index, columns) = lines.iter().enumerate().find_map(|(index, line)| {
        let columns = line.cells.as_ref()?.len();
        (line.delimiter
            && index > 0
            && lines[index - 1].cells.as_ref().map(Vec::len) == Some(columns))
        .then_some((index, columns))
    })?;
    let region_start = delimiter_index - 1;
    let mut region_end = delimiter_index;
    while region_end + 1 < lines.len()
        && lines[region_end + 1].cells.as_ref().map(Vec::len) == Some(columns)
    {
        region_end += 1;
    }
    if current < region_start || current > region_end || lines[current].delimiter {
        return None;
    }

    let cells = lines[current].cells.as_ref()?;
    let local_cursor = cursor.saturating_sub(lines[current].start);
    let cell_index = cells
        .iter()
        .position(|cell| local_cursor <= cell.end)
        .unwrap_or(cells.len().saturating_sub(1));

    if reverse {
        if cell_index > 0 {
            return Some(TableTabAction::MoveTo(
                lines[current].start + cells[cell_index - 1].start,
            ));
        }
        let previous = if current > delimiter_index + 1 {
            Some(current - 1)
        } else if current > region_start {
            Some(region_start)
        } else {
            None
        }?;
        let previous_cells = lines[previous].cells.as_ref()?;
        return Some(TableTabAction::MoveTo(
            lines[previous].start + previous_cells.last()?.start,
        ));
    }

    if cell_index + 1 < cells.len() {
        return Some(TableTabAction::MoveTo(
            lines[current].start + cells[cell_index + 1].start,
        ));
    }
    let next = if current == region_start {
        (delimiter_index < region_end).then_some(delimiter_index + 1)
    } else {
        (current < region_end).then_some(current + 1)
    };
    if let Some(next) = next {
        return Some(TableTabAction::MoveTo(
            lines[next].start + lines[next].cells.as_ref()?.first()?.start,
        ));
    }

    let insertion_line = if current == region_start {
        delimiter_index
    } else {
        current
    };
    let offset = lines[insertion_line].end;
    let text = format!("\n{}", table_blank_row(columns));
    Some(TableTabAction::InsertRow {
        offset,
        cursor: offset + 3,
        text,
    })
}

fn table_blank_row(columns: usize) -> String {
    format!("| {} |", vec![""; columns].join(" | "))
}

fn table_delimiter_row(columns: usize) -> String {
    format!("| {} |", vec!["---"; columns].join(" | "))
}

fn table_column_count(line: &str) -> Option<usize> {
    table_cell_ranges(line).map(|cells| cells.len())
}

fn table_delimiter_columns(line: &str) -> Option<usize> {
    let cells = table_cell_ranges(line)?;
    cells
        .iter()
        .all(|range| {
            let text: String = line.chars().skip(range.start).take(range.len()).collect();
            let body = text.trim().trim_start_matches(':').trim_end_matches(':');
            body.len() >= 3 && body.chars().all(|character| character == '-')
        })
        .then_some(cells.len())
}

fn table_cell_ranges(line: &str) -> Option<Vec<std::ops::Range<usize>>> {
    let chars: Vec<char> = line.chars().collect();
    let mut separators = Vec::new();
    let mut in_code = false;
    for (index, character) in chars.iter().enumerate() {
        if *character == '`' && !is_escaped(&chars, index) {
            in_code = !in_code;
        } else if *character == '|' && !in_code && !is_escaped(&chars, index) {
            separators.push(index);
        }
    }
    if separators.is_empty() {
        return None;
    }
    let mut boundaries = Vec::with_capacity(separators.len() + 2);
    boundaries.push(0);
    boundaries.extend(separators.iter().map(|separator| separator + 1));
    boundaries.push(chars.len() + 1);
    let mut cells = Vec::new();
    for pair in boundaries.windows(2) {
        let mut start = pair[0];
        let mut end = pair[1].saturating_sub(1).min(chars.len());
        if start == 0 && chars.first() == Some(&'|') {
            start += 1;
        }
        while start < end && chars[start].is_whitespace() {
            start += 1;
        }
        while end > start && chars[end - 1].is_whitespace() {
            end -= 1;
        }
        if start < end || (pair[0] != 0 && pair[1] <= chars.len()) {
            cells.push(start..end);
        }
    }
    (cells.len() >= 2).then_some(cells)
}

fn is_escaped(chars: &[char], index: usize) -> bool {
    let slashes = chars[..index]
        .iter()
        .rev()
        .take_while(|character| **character == '\\')
        .count();
    slashes % 2 == 1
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
    fn escape_places_the_normal_cursor_on_the_previous_character() {
        assert_eq!(vim_normal_cursor("abc", 3), 2);
        assert_eq!(vim_normal_cursor("abc\ndef", 4), 4);
        assert_eq!(vim_normal_cursor("", 0), 0);
    }

    #[test]
    fn x_deletes_characters_without_crossing_a_line_end() {
        assert_eq!(vim_delete_char_range("abc", 2, 1), 2..3);
        assert_eq!(vim_delete_char_range("ab\ncd", 2, 1), 2..2);
        assert_eq!(vim_delete_char_range("ab\ncd", 0, 8), 0..2);
        assert_eq!(vim_cursor_after_delete("ab", 2), 1);
        assert_eq!(vim_cursor_after_delete("abx", 2), 2);
    }

    #[test]
    fn dd_removes_ordinary_and_final_lines() {
        assert_eq!(vim_delete_line_range("one\ntwo\nthree", 4, 1), 4..8);
        assert_eq!(vim_delete_line_range("one\ntwo\nthree", 8, 1), 7..13);
        assert_eq!(vim_delete_line_range("one\n", 4, 1), 3..4);
        assert_eq!(vim_delete_line_range("one", 0, 1), 0..3);
        assert_eq!(vim_delete_line_range("one\ntwo\nthree", 4, 2), 3..13);
    }

    #[test]
    fn dd_stores_lines_without_the_separator_used_to_delete_a_final_line() {
        let source = "one\ntwo";
        let range = vim_delete_line_range(source, 4, 1);
        assert_eq!(range, 3..7);
        assert_eq!(vim_linewise_register_text(source, range), "two\n");

        let source = "one\ntwo\nthree";
        let range = vim_delete_line_range(source, 4, 2);
        assert_eq!(vim_linewise_register_text(source, range), "two\nthree\n");
    }

    #[test]
    fn repeated_linewise_paste_keeps_the_cursor_on_the_pasted_line() {
        let mut source = "one\ntwo\nthree".to_owned();
        let deleted = vim_delete_line_range(&source, 4, 1);
        let register = vim_linewise_register_text(&source, deleted.clone());
        source.replace_range(deleted, "");
        let mut cursor = 4;

        for expected in ["one\nthree\ntwo", "one\nthree\ntwo\ntwo"] {
            let paste = vim_linewise_paste(&source, cursor, &register, false, 1);
            let byte = source
                .char_indices()
                .nth(paste.offset)
                .map_or(source.len(), |(byte, _)| byte);
            source.insert_str(byte, &paste.text);
            cursor = paste.cursor;
            assert_eq!(source, expected);
            assert_eq!(&source[cursor..cursor + 3], "two");
        }
    }

    #[test]
    fn hard_wrap_reflows_prose_but_preserves_markdown_structures() {
        let source = "ordinary prose that needs wrapping here\ncontinues as one paragraph\n\n- list text stays on its source line\n```\ncode stays exactly here\n```\n";
        assert_eq!(
            hard_wrap_markdown(source, 20),
            "ordinary prose that\nneeds wrapping here\ncontinues as one\nparagraph\n\n- list text stays on its source line\n```\ncode stays exactly here\n```\n"
        );
    }

    #[test]
    fn hard_wrap_restores_the_cursor_by_source_content() {
        let source = "one two three four";
        let wrapped = hard_wrap_markdown(source, 8);
        assert_eq!(wrapped, "one two\nthree\nfour");
        assert_eq!(cursor_after_hard_wrap(source, 13, &wrapped), 13);
    }

    #[test]
    fn character_wrap_breaks_code_without_searching_for_whitespace() {
        assert_eq!(
            hard_wrap_characters("abcdefghijk\nshort\n", 4),
            "abcd\nefgh\nijk\nshor\nt\n"
        );
        let source = "abc defgh";
        let wrapped = hard_wrap_characters(source, 4);
        assert_eq!(cursor_after_character_wrap(source, 7, &wrapped), 8);
    }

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

    #[test]
    fn enter_builds_and_continues_gfm_tables_at_the_first_cell() {
        let (created, back) = table_newline("", "| Name | Result |", "").unwrap();
        assert_eq!(created, "\n| --- | --- |\n|  |  |");
        assert_eq!(back, 5);

        let (continued, back) =
            table_newline("| Name | Result |\n| --- | --- |\n", "| Alpha | Pass |", "").unwrap();
        assert_eq!(continued, "\n|  |  |");
        assert_eq!(back, 5);
    }

    #[test]
    fn table_continuation_ignores_prose_and_incomplete_rows() {
        assert_eq!(table_newline("", "ordinary | prose", ""), None);
        assert_eq!(table_newline("", "| one | two |", " trailing"), None);
        assert_eq!(table_newline("not a header\n", "| --- | --- |", ""), None);
    }

    #[test]
    fn escaped_and_code_span_pipes_do_not_change_inserted_column_count() {
        let (created, _) = table_newline("", "| `a|b` | c\\|d |", "").unwrap();
        assert_eq!(created, "\n| --- | --- |\n|  |  |");
    }

    #[test]
    fn tab_moves_across_table_cells_and_appends_a_row_at_the_end() {
        let source = "| A | B |\n| --- | --- |\n| one | two |";
        assert_eq!(
            table_tab_action(source, 2, false),
            Some(TableTabAction::MoveTo(6))
        );
        assert_eq!(
            table_tab_action(source, 6, false),
            Some(TableTabAction::MoveTo(26))
        );
        assert_eq!(
            table_tab_action(source, 32, false),
            Some(TableTabAction::InsertRow {
                offset: 37,
                text: "\n|  |  |".into(),
                cursor: 40,
            })
        );
        assert_eq!(
            table_tab_action(source, 26, true),
            Some(TableTabAction::MoveTo(6))
        );
    }

    #[test]
    fn tab_does_not_capture_unrelated_pipe_prose() {
        assert_eq!(table_tab_action("ordinary | prose", 4, false), None);
    }
}
