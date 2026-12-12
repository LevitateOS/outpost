use std::ops::Range;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpanKind {
    Strong,
    Emphasis,
    Strikethrough,
    InlineCode,
    Link,
    Image,
    ImageTarget,
    ThematicBreak,
    Heading(u8),
    BlockQuote,
    CodeBlock,
    CodeFenceLabel,
    UnorderedList,
    OrderedList,
    TaskList,
    TableHeader,
    TableDelimiter,
    TableRow,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarkdownSpan {
    pub kind: SpanKind,
    pub full: Range<usize>,
    pub content: Range<usize>,
    pub markers: Vec<Range<usize>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableCellLayout {
    pub content: Range<usize>,
    pub padding_anchor: Range<usize>,
    pub padding_columns: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableRowLayout {
    pub full: Range<usize>,
    pub cells: Vec<TableCellLayout>,
    pub separators: Vec<Range<usize>>,
}

#[derive(Clone)]
struct OpenFence {
    start: usize,
    character: char,
    length: usize,
    marker: Range<usize>,
    label: Option<Range<usize>>,
    content_start: usize,
}

impl MarkdownSpan {
    pub fn is_active(&self, caret: usize) -> bool {
        caret >= self.full.start && caret <= self.full.end
    }

    pub fn list_marker(&self) -> Option<Range<usize>> {
        if !matches!(
            self.kind,
            SpanKind::UnorderedList | SpanKind::OrderedList | SpanKind::TaskList
        ) {
            return None;
        }
        let end = self.content.start.saturating_sub(1);
        (end > self.full.start).then_some(self.full.start..end)
    }
}

impl SpanKind {
    fn is_block(self) -> bool {
        matches!(
            self,
            Self::Heading(_)
                | Self::BlockQuote
                | Self::CodeBlock
                | Self::UnorderedList
                | Self::OrderedList
                | Self::TaskList
                | Self::TableHeader
                | Self::TableDelimiter
                | Self::TableRow
                | Self::ThematicBreak
        )
    }
}

pub fn parse(source: &str) -> Vec<MarkdownSpan> {
    let chars: Vec<char> = source.chars().collect();
    let mut spans = Vec::new();
    let mut line_start = 0;
    let mut fenced_start: Option<OpenFence> = None;

    while line_start < chars.len() {
        let line_end = chars[line_start..]
            .iter()
            .position(|ch| *ch == '\n')
            .map_or(chars.len(), |offset| line_start + offset);
        let next_line = (line_end + usize::from(line_end < chars.len())).min(chars.len());
        let content_end = line_end;
        let indent = chars[line_start..content_end]
            .iter()
            .take_while(|ch| matches!(ch, ' ' | '\t'))
            .count();
        let body_start = line_start + indent;

        if let Some(open) = fenced_start.clone() {
            let closing_len = chars[body_start..content_end]
                .iter()
                .take_while(|ch| **ch == open.character)
                .count();
            if closing_len >= open.length {
                spans.push(MarkdownSpan {
                    kind: SpanKind::CodeBlock,
                    full: open.start..line_end,
                    content: open.content_start..line_start,
                    markers: vec![open.marker, body_start..content_end],
                });
                if let Some(label) = open.label {
                    spans.push(MarkdownSpan {
                        kind: SpanKind::CodeFenceLabel,
                        full: label.clone(),
                        content: label,
                        markers: Vec::new(),
                    });
                }
                fenced_start = None;
            }
            line_start = next_line;
            continue;
        }

        let fence_char = chars.get(body_start).copied();
        if matches!(fence_char, Some('`' | '~')) {
            let fence_char = fence_char.unwrap_or('`');
            let fence_len = chars[body_start..content_end]
                .iter()
                .take_while(|ch| **ch == fence_char)
                .count();
            if fence_len >= 3 {
                let label_start = (body_start + fence_len..content_end)
                    .find(|index| !chars[*index].is_whitespace());
                let label = label_start.map(|start| {
                    let end = chars[start..content_end]
                        .iter()
                        .rposition(|character| !character.is_whitespace())
                        .map_or(start, |offset| start + offset + 1);
                    start..end
                });
                fenced_start = Some(OpenFence {
                    start: line_start,
                    character: fence_char,
                    length: fence_len,
                    marker: body_start..body_start + fence_len,
                    label,
                    content_start: next_line,
                });
                line_start = next_line;
                continue;
            }
        }

        if content_end > body_start
            && let Some((underline_start, underline_end, after_underline)) =
                next_line_bounds(&chars, next_line)
            && let Some(level) = setext_level(&chars, underline_start, underline_end)
        {
            spans.push(MarkdownSpan {
                kind: SpanKind::Heading(level),
                full: body_start..underline_end,
                content: body_start..content_end,
                markers: std::iter::once(underline_start..underline_end).collect(),
            });
            scan_inline(&chars, body_start, content_end, &mut spans);
            line_start = after_underline;
            continue;
        }

        if let Some((delimiter_start, delimiter_end, after_delimiter)) =
            next_line_bounds(&chars, next_line)
            && let Some(header_cells) = table_cells(&chars, body_start, content_end)
            && let Some(delimiter_cells) =
                table_delimiter_cells(&chars, delimiter_start, delimiter_end)
            && header_cells.len() == delimiter_cells.len()
        {
            spans.push(MarkdownSpan {
                kind: SpanKind::TableHeader,
                full: body_start..content_end,
                content: body_start..content_end,
                markers: Vec::new(),
            });
            for cell in &header_cells {
                scan_inline(&chars, cell.start, cell.end, &mut spans);
            }
            spans.push(MarkdownSpan {
                kind: SpanKind::TableDelimiter,
                full: delimiter_start..delimiter_end,
                content: delimiter_start..delimiter_end,
                markers: std::iter::once(delimiter_start..after_delimiter).collect(),
            });

            let column_count = header_cells.len();
            let mut table_line = after_delimiter;
            while let Some((row_start, row_end, after_row)) = next_line_bounds(&chars, table_line) {
                let Some(row_cells) = table_cells(&chars, row_start, row_end) else {
                    break;
                };
                if row_cells.len() != column_count {
                    break;
                }
                spans.push(MarkdownSpan {
                    kind: SpanKind::TableRow,
                    full: row_start..row_end,
                    content: row_start..row_end,
                    markers: Vec::new(),
                });
                for cell in &row_cells {
                    scan_inline(&chars, cell.start, cell.end, &mut spans);
                }
                table_line = after_row;
            }
            line_start = table_line;
            continue;
        }

        if is_thematic_break(&chars, body_start, content_end) {
            spans.push(MarkdownSpan {
                kind: SpanKind::ThematicBreak,
                full: body_start..content_end,
                content: body_start..content_end,
                markers: Vec::new(),
            });
            line_start = next_line;
            continue;
        }

        let mut inline_start = body_start;
        let heading_count = chars[body_start..content_end]
            .iter()
            .take_while(|ch| **ch == '#')
            .count();
        if (1..=6).contains(&heading_count) && chars.get(body_start + heading_count) == Some(&' ') {
            inline_start = body_start + heading_count + 1;
            spans.push(MarkdownSpan {
                kind: SpanKind::Heading(heading_count as u8),
                full: body_start..content_end,
                content: inline_start..content_end,
                markers: std::iter::once(body_start..inline_start).collect(),
            });
        } else if chars.get(body_start) == Some(&'>') {
            inline_start = body_start;
            while chars.get(inline_start) == Some(&'>') {
                inline_start += 1;
                if chars.get(inline_start) == Some(&' ') {
                    inline_start += 1;
                }
            }
            spans.push(MarkdownSpan {
                kind: SpanKind::BlockQuote,
                full: body_start..content_end,
                content: inline_start..content_end,
                markers: std::iter::once(body_start..inline_start).collect(),
            });
        } else if let Some((kind, marker_end)) = list_marker(&chars, body_start, content_end) {
            inline_start = marker_end;
            spans.push(MarkdownSpan {
                kind,
                full: body_start..content_end,
                content: inline_start..content_end,
                markers: Vec::new(),
            });
        }

        scan_inline(&chars, inline_start, content_end, &mut spans);
        line_start = next_line;
    }

    spans.sort_by(|left, right| {
        left.full
            .start
            .cmp(&right.full.start)
            .then_with(|| right.full.end.cmp(&left.full.end))
    });
    spans
}

fn list_marker(chars: &[char], start: usize, end: usize) -> Option<(SpanKind, usize)> {
    if start + 2 <= end
        && matches!(chars.get(start), Some('-' | '*' | '+'))
        && chars.get(start + 1) == Some(&' ')
    {
        if start + 6 <= end
            && chars.get(start + 2) == Some(&'[')
            && matches!(chars.get(start + 3), Some(' ' | 'x' | 'X'))
            && chars.get(start + 4) == Some(&']')
            && chars.get(start + 5) == Some(&' ')
        {
            return Some((SpanKind::TaskList, start + 6));
        }
        return Some((SpanKind::UnorderedList, start + 2));
    }
    let mut cursor = start;
    loop {
        let digits = chars[cursor..end]
            .iter()
            .take_while(|character| character.is_ascii_digit())
            .count();
        if digits == 0 || chars.get(cursor + digits) != Some(&'.') {
            break;
        }
        cursor += digits + 1;
        if chars.get(cursor) == Some(&' ') {
            return Some((SpanKind::OrderedList, cursor + 1));
        }
    }
    None
}

fn scan_inline(chars: &[char], start: usize, end: usize, spans: &mut Vec<MarkdownSpan>) {
    let mut index = start;
    while index < end {
        if escaped(chars, index) {
            let escaped_char = chars[index];
            index += 1;
            while index < end && chars[index] == escaped_char {
                index += 1;
            }
            continue;
        }

        if chars.get(index) == Some(&'!')
            && chars.get(index + 1) == Some(&'[')
            && let Some(label_end) = find_unescaped(chars, index + 2, end, ']')
            && chars.get(label_end + 1) == Some(&'(')
            && let Some(url_end) = find_unescaped(chars, label_end + 2, end, ')')
        {
            spans.push(MarkdownSpan {
                kind: SpanKind::Image,
                full: index..url_end + 1,
                content: index + 2..label_end,
                markers: vec![
                    index..index + 2,
                    label_end..label_end + 2,
                    url_end..url_end + 1,
                ],
            });
            spans.push(MarkdownSpan {
                kind: SpanKind::ImageTarget,
                full: label_end + 2..url_end,
                content: label_end + 2..url_end,
                markers: Vec::new(),
            });
            scan_inline(chars, index + 2, label_end, spans);
            index = url_end + 1;
            continue;
        }

        if chars.get(index) == Some(&'<')
            && let Some(close) = find_unescaped(chars, index + 1, end, '>')
        {
            let target: String = chars[index + 1..close].iter().collect();
            let is_autolink = !target.chars().any(char::is_whitespace)
                && (target.starts_with("https://")
                    || target.starts_with("http://")
                    || target.starts_with("mailto:")
                    || (target.contains('@') && target.contains('.')));
            if is_autolink {
                spans.push(MarkdownSpan {
                    kind: SpanKind::Link,
                    full: index..close + 1,
                    content: index + 1..close,
                    markers: vec![index..index + 1, close..close + 1],
                });
                index = close + 1;
                continue;
            }
        }

        if chars.get(index) == Some(&'[')
            && let Some(label_end) = find_unescaped(chars, index + 1, end, ']')
            && chars.get(label_end + 1) == Some(&'(')
            && let Some(url_end) = find_unescaped(chars, label_end + 2, end, ')')
        {
            spans.push(MarkdownSpan {
                kind: SpanKind::Link,
                full: index..url_end + 1,
                content: index + 1..label_end,
                markers: vec![index..index + 1, label_end..url_end + 1],
            });
            scan_inline(chars, index + 1, label_end, spans);
            index = url_end + 1;
            continue;
        }

        let delimiter = if pair_at(chars, index, end, '*') {
            Some(("**", SpanKind::Strong, 2))
        } else if pair_at(chars, index, end, '_') {
            Some(("__", SpanKind::Strong, 2))
        } else if pair_at(chars, index, end, '~') {
            Some(("~~", SpanKind::Strikethrough, 2))
        } else if chars.get(index) == Some(&'`') {
            Some(("`", SpanKind::InlineCode, 1))
        } else if chars.get(index) == Some(&'*') {
            Some(("*", SpanKind::Emphasis, 1))
        } else if chars.get(index) == Some(&'_') {
            Some(("_", SpanKind::Emphasis, 1))
        } else {
            None
        };

        if let Some((delimiter, kind, delimiter_len)) = delimiter
            && let Some(close) = find_delimiter(chars, index + delimiter_len, end, delimiter)
            && close > index + delimiter_len
        {
            let full_end = close + delimiter_len;
            spans.push(MarkdownSpan {
                kind,
                full: index..full_end,
                content: index + delimiter_len..close,
                markers: vec![index..index + delimiter_len, close..close + delimiter_len],
            });
            if kind != SpanKind::InlineCode {
                scan_inline(chars, index + delimiter_len, close, spans);
            }
            index = full_end;
            continue;
        }
        index += 1;
    }
}

fn next_line_bounds(chars: &[char], line_start: usize) -> Option<(usize, usize, usize)> {
    if line_start >= chars.len() {
        return None;
    }
    let line_end = chars[line_start..]
        .iter()
        .position(|character| *character == '\n')
        .map_or(chars.len(), |offset| line_start + offset);
    let next_line = (line_end + usize::from(line_end < chars.len())).min(chars.len());
    let indent = chars[line_start..line_end]
        .iter()
        .take_while(|character| matches!(character, ' ' | '\t'))
        .count();
    Some((line_start + indent, line_end, next_line))
}

fn table_cells(chars: &[char], start: usize, end: usize) -> Option<Vec<Range<usize>>> {
    let mut separators = Vec::new();
    let mut code_delimiter = false;
    for index in start..end {
        if chars[index] == '`' && !escaped(chars, index) {
            code_delimiter = !code_delimiter;
        } else if chars[index] == '|' && !code_delimiter && !escaped(chars, index) {
            separators.push(index);
        }
    }
    if separators.is_empty() {
        return None;
    }

    let mut boundaries = Vec::with_capacity(separators.len() + 2);
    boundaries.push(start);
    boundaries.extend(separators.iter().map(|separator| separator + 1));
    boundaries.push(end + 1);

    let mut cells = Vec::new();
    for pair in boundaries.windows(2) {
        let mut cell_start = pair[0];
        let mut cell_end = pair[1].saturating_sub(1).min(end);
        if cell_start == start && chars.get(cell_start) == Some(&'|') {
            cell_start += 1;
        }
        while cell_start < cell_end && chars[cell_start].is_whitespace() {
            cell_start += 1;
        }
        while cell_end > cell_start && chars[cell_end - 1].is_whitespace() {
            cell_end -= 1;
        }
        if cell_start < cell_end || (pair[0] != start && pair[1] <= end) {
            cells.push(cell_start..cell_end);
        }
    }
    (cells.len() >= 2).then_some(cells)
}

fn table_delimiter_cells(chars: &[char], start: usize, end: usize) -> Option<Vec<Range<usize>>> {
    let cells = table_cells(chars, start, end)?;
    cells
        .iter()
        .all(|cell| {
            let text: String = chars[cell.clone()].iter().collect();
            let body = text.trim().trim_start_matches(':').trim_end_matches(':');
            body.len() >= 3 && body.chars().all(|character| character == '-')
        })
        .then_some(cells)
}

pub fn table_layouts(source: &str, spans: &[MarkdownSpan]) -> Vec<TableRowLayout> {
    let chars: Vec<char> = source.chars().collect();
    let table_spans = spans
        .iter()
        .filter(|span| {
            matches!(
                span.kind,
                SpanKind::TableHeader | SpanKind::TableDelimiter | SpanKind::TableRow
            )
        })
        .collect::<Vec<_>>();
    let mut layouts = Vec::new();
    let mut index = 0;

    while index + 1 < table_spans.len() {
        if table_spans[index].kind != SpanKind::TableHeader
            || table_spans[index + 1].kind != SpanKind::TableDelimiter
        {
            index += 1;
            continue;
        }

        let mut rows = vec![table_spans[index]];
        index += 2;
        while index < table_spans.len() && table_spans[index].kind == SpanKind::TableRow {
            rows.push(table_spans[index]);
            index += 1;
        }

        let parsed_rows = rows
            .iter()
            .filter_map(|row| {
                table_cells(&chars, row.full.start, row.full.end).map(|cells| (*row, cells))
            })
            .collect::<Vec<_>>();
        let Some(column_count) = parsed_rows.first().map(|(_, cells)| cells.len()) else {
            continue;
        };
        let mut widths = vec![0; column_count];
        for (_, cells) in &parsed_rows {
            for (column, cell) in cells.iter().enumerate() {
                widths[column] = widths[column].max(cell.end.saturating_sub(cell.start));
            }
        }

        for (row, cells) in parsed_rows {
            let separators = table_separator_ranges(&chars, row.full.start, row.full.end);
            let cells = cells
                .into_iter()
                .enumerate()
                .map(|(column, content)| {
                    let following_separator = separators
                        .iter()
                        .find(|separator| separator.start >= content.end);
                    let padding_anchor = following_separator.map_or_else(
                        || content.end..content.end,
                        |separator| {
                            if separator.start > content.end
                                && chars[separator.start - 1].is_whitespace()
                            {
                                separator.start - 1..separator.start
                            } else {
                                separator.clone()
                            }
                        },
                    );
                    TableCellLayout {
                        padding_columns: widths[column]
                            .saturating_sub(content.end.saturating_sub(content.start))
                            + usize::from(column + 1 < column_count),
                        padding_anchor,
                        content,
                    }
                })
                .collect();
            layouts.push(TableRowLayout {
                full: row.full.clone(),
                cells,
                separators,
            });
        }
    }

    layouts
}

pub fn table_editing_end(chars: &[char], table_end: usize) -> usize {
    let table_end = table_end.min(chars.len());
    if chars.get(table_end) != Some(&'\n') {
        return table_end;
    }

    let next_start = table_end + 1;
    let next_end = chars[next_start..]
        .iter()
        .position(|character| *character == '\n')
        .map_or(chars.len(), |offset| next_start + offset);
    let next_line = chars[next_start..next_end].iter().collect::<String>();
    if next_line.trim().is_empty() || next_line.trim_start().starts_with('|') {
        next_end
    } else {
        table_end
    }
}

fn table_separator_ranges(chars: &[char], start: usize, end: usize) -> Vec<Range<usize>> {
    let mut code_delimiter = false;
    (start..end)
        .filter_map(|index| {
            if chars[index] == '`' && !escaped(chars, index) {
                code_delimiter = !code_delimiter;
                None
            } else if chars[index] == '|' && !code_delimiter && !escaped(chars, index) {
                Some(index..index + 1)
            } else {
                None
            }
        })
        .collect()
}

fn setext_level(chars: &[char], start: usize, end: usize) -> Option<u8> {
    let marker = chars[start..end]
        .iter()
        .copied()
        .filter(|character| !character.is_whitespace())
        .collect::<Vec<_>>();
    if marker.is_empty() {
        return None;
    }
    if marker.iter().all(|character| *character == '=') {
        Some(1)
    } else if marker.iter().all(|character| *character == '-') {
        Some(2)
    } else {
        None
    }
}

fn is_thematic_break(chars: &[char], start: usize, end: usize) -> bool {
    let markers = chars[start..end]
        .iter()
        .copied()
        .filter(|character| !character.is_whitespace())
        .collect::<Vec<_>>();
    markers.len() >= 3
        && matches!(markers.first(), Some('-' | '*' | '_'))
        && markers
            .iter()
            .all(|character| Some(character) == markers.first())
}

fn pair_at(chars: &[char], index: usize, end: usize, target: char) -> bool {
    index + 1 < end && chars[index] == target && chars[index + 1] == target
}

fn escaped(chars: &[char], index: usize) -> bool {
    let mut slashes = 0;
    let mut cursor = index;
    while cursor > 0 && chars[cursor - 1] == '\\' {
        slashes += 1;
        cursor -= 1;
    }
    slashes % 2 == 1
}

fn find_unescaped(chars: &[char], start: usize, end: usize, target: char) -> Option<usize> {
    (start..end).find(|index| chars[*index] == target && !escaped(chars, *index))
}

fn find_delimiter(chars: &[char], start: usize, end: usize, delimiter: &str) -> Option<usize> {
    let delimiter: Vec<char> = delimiter.chars().collect();
    (start..end).find(|index| {
        *index + delimiter.len() <= end
            && chars[*index..*index + delimiter.len()] == delimiter
            && !escaped(chars, *index)
    })
}

pub fn hidden_markers(source: &str, spans: &[MarkdownSpan], caret: usize) -> Vec<Range<usize>> {
    presentation_spans(source, spans, caret)
        .into_iter()
        .flat_map(|span| span.markers.iter().cloned())
        .collect()
}

pub fn active_code_block_range(spans: &[MarkdownSpan], caret: usize) -> Option<Range<usize>> {
    spans
        .iter()
        .find(|span| span.kind == SpanKind::CodeBlock && span.is_active(caret))
        .map(|span| span.full.clone())
}

pub fn presentation_spans<'a>(
    source: &str,
    spans: &'a [MarkdownSpan],
    caret: usize,
) -> Vec<&'a MarkdownSpan> {
    let active_block = active_list_block_range(source, spans, caret).or_else(|| {
        spans
            .iter()
            .find(|span| span.kind.is_block() && span.is_active(caret))
            .map(|span| span.full.clone())
    });

    spans
        .iter()
        .filter(|span| {
            if let Some(block) = &active_block {
                span.full.end <= block.start || span.full.start >= block.end
            } else {
                !span.is_active(caret)
            }
        })
        .collect()
}

pub fn active_list_block_range(
    source: &str,
    spans: &[MarkdownSpan],
    caret: usize,
) -> Option<Range<usize>> {
    let chars = source.chars().collect::<Vec<_>>();
    let lists = spans
        .iter()
        .filter(|span| {
            matches!(
                span.kind,
                SpanKind::UnorderedList | SpanKind::OrderedList | SpanKind::TaskList
            )
        })
        .collect::<Vec<_>>();
    let active = lists.iter().position(|span| {
        let start = line_start(&chars, span.full.start);
        caret >= start && caret <= span.full.end
    })?;

    let mut first = active;
    while first > 0
        && contiguous_list_lines(&chars, lists[first - 1].full.end, lists[first].full.start)
    {
        first -= 1;
    }
    let mut last = active;
    while last + 1 < lists.len()
        && contiguous_list_lines(&chars, lists[last].full.end, lists[last + 1].full.start)
    {
        last += 1;
    }

    Some(line_start(&chars, lists[first].full.start)..lists[last].full.end)
}

fn line_start(chars: &[char], offset: usize) -> usize {
    chars[..offset.min(chars.len())]
        .iter()
        .rposition(|character| *character == '\n')
        .map_or(0, |index| index + 1)
}

fn contiguous_list_lines(chars: &[char], previous_end: usize, next_start: usize) -> bool {
    let gap = &chars[previous_end.min(chars.len())..next_start.min(chars.len())];
    gap.iter().all(|character| character.is_whitespace())
        && gap.iter().filter(|character| **character == '\n').count() == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(spans: &[MarkdownSpan], kind: SpanKind) -> &MarkdownSpan {
        spans.iter().find(|span| span.kind == kind).unwrap()
    }

    #[test]
    fn bold_source_stays_exact_and_hides_only_after_caret_leaves() {
        let source = "**foobar** ";
        let spans = parse(source);
        let bold = find(&spans, SpanKind::Strong);
        assert_eq!(bold.full, 0..10);
        assert_eq!(bold.content, 2..8);
        assert_eq!(bold.markers, vec![0..2, 8..10]);
        assert!(hidden_markers(source, &spans, 10).is_empty());
        assert_eq!(hidden_markers(source, &spans, 11), vec![0..2, 8..10]);
        assert_eq!(source, "**foobar** ");
    }

    #[test]
    fn clicking_rendered_content_reveals_its_markers() {
        let source = "before **bold** after";
        let spans = parse(source);
        assert_eq!(hidden_markers(source, &spans, 0), vec![7..9, 13..15]);
        assert!(hidden_markers(source, &spans, 10).is_empty());
    }

    #[test]
    fn heading_stays_entirely_raw_until_caret_leaves_its_line() {
        let source = "## heading with **bold**\nnext";
        let spans = parse(source);
        let line_end = source[..source.find('\n').unwrap()].chars().count();

        assert!(presentation_spans(source, &spans, line_end).is_empty());
        assert!(hidden_markers(source, &spans, line_end).is_empty());

        let next_line = line_end + 1;
        let rendered = presentation_spans(source, &spans, next_line);
        assert!(
            rendered
                .iter()
                .any(|span| span.kind == SpanKind::Heading(2))
        );
        assert!(rendered.iter().any(|span| span.kind == SpanKind::Strong));
        assert_eq!(
            hidden_markers(source, &spans, next_line),
            vec![0..3, 16..18, 22..24]
        );
    }

    #[test]
    fn parses_nested_inline_and_links_using_character_offsets() {
        let spans = parse("é [**bold**](https://example.test) and `code`");
        assert_eq!(find(&spans, SpanKind::Link).content, 3..11);
        assert_eq!(find(&spans, SpanKind::Strong).content, 5..9);
        assert_eq!(find(&spans, SpanKind::InlineCode).content, 40..44);
    }

    #[test]
    fn parses_images_without_rewriting_alt_text_or_target() {
        let source = "before ![é **diagram**](images/flow.png \"Flow\") after";
        let spans = parse(source);
        let image = find(&spans, SpanKind::Image);
        let target = find(&spans, SpanKind::ImageTarget);
        let chars: Vec<char> = source.chars().collect();

        assert_eq!(
            chars[image.content.clone()].iter().collect::<String>(),
            "é **diagram**"
        );
        assert_eq!(
            chars[target.content.clone()].iter().collect::<String>(),
            "images/flow.png \"Flow\""
        );
        assert!(spans.iter().any(|span| span.kind == SpanKind::Strong));
        assert_eq!(
            source,
            "before ![é **diagram**](images/flow.png \"Flow\") after"
        );
    }

    #[test]
    fn parses_gfm_tables_only_with_a_matching_delimiter_row() {
        let source = "| Name | Result |\n| :--- | ---: |\n| **Alpha** | `ok` |\n";
        let spans = parse(source);

        assert_eq!(
            spans
                .iter()
                .filter(|span| span.kind == SpanKind::TableHeader)
                .count(),
            1
        );
        assert_eq!(
            spans
                .iter()
                .filter(|span| span.kind == SpanKind::TableDelimiter)
                .count(),
            1
        );
        assert_eq!(
            spans
                .iter()
                .filter(|span| span.kind == SpanKind::TableRow)
                .count(),
            1
        );
        assert!(spans.iter().any(|span| span.kind == SpanKind::Strong));
        assert!(spans.iter().any(|span| span.kind == SpanKind::InlineCode));
        assert!(
            parse("| not | a table |\n| still | prose |\n")
                .iter()
                .all(|span| !matches!(
                    span.kind,
                    SpanKind::TableHeader | SpanKind::TableDelimiter | SpanKind::TableRow
                ))
        );
    }

    #[test]
    fn escaped_and_code_span_pipes_do_not_add_table_columns() {
        let source = "left | right\n--- | ---\n`a|b` | c\\|d\n";
        let spans = parse(source);
        assert_eq!(
            spans
                .iter()
                .filter(|span| span.kind == SpanKind::TableRow)
                .count(),
            1
        );
    }

    #[test]
    fn table_layout_aligns_columns_without_changing_source() {
        let source = "| h1 | h2 |\n| --- | --- |\n| one | two |\n| a | b |\n";
        let spans = parse(source);
        let layouts = table_layouts(source, &spans);

        assert_eq!(layouts.len(), 3);
        assert_eq!(layouts[0].cells[0].padding_columns, 2);
        assert_eq!(layouts[1].cells[0].padding_columns, 1);
        assert_eq!(layouts[2].cells[0].padding_columns, 3);
        assert_eq!(
            source[layouts[1].cells[0].content.clone()].to_string(),
            "one"
        );
        assert_eq!(
            source[layouts[1].cells[0].padding_anchor.clone()].to_string(),
            " "
        );
        assert_eq!(layouts[0].separators.len(), 3);
        assert_eq!(
            source,
            "| h1 | h2 |\n| --- | --- |\n| one | two |\n| a | b |\n"
        );
    }

    #[test]
    fn table_editing_keeps_the_following_row_available() {
        let source = "| h1 | h2 |\n| --- | --- |\n| one | two |\n\nAfter";
        let table_end = source.find("\n\nAfter").unwrap();
        let table_end = source[..table_end].chars().count();
        let next_line = table_end + 1;

        let chars = source.chars().collect::<Vec<_>>();
        assert_eq!(table_editing_end(&chars, table_end), next_line);
    }

    #[test]
    fn table_editing_keeps_an_incomplete_pipe_row_available() {
        let source = "| h1 | h2 |\n| --- | --- |\n| one | two |\n| new";
        let table_end = source.find("\n| new").unwrap();
        let table_end = source[..table_end].chars().count();

        let chars = source.chars().collect::<Vec<_>>();
        assert_eq!(table_editing_end(&chars, table_end), chars.len());
    }

    #[test]
    fn table_editing_does_not_capture_the_next_paragraph() {
        let source = "| h1 | h2 |\n| --- | --- |\n| one | two |\nAfter";
        let table_end = source.find("\nAfter").unwrap();
        let table_end = source[..table_end].chars().count();

        let chars = source.chars().collect::<Vec<_>>();
        assert_eq!(table_editing_end(&chars, table_end), table_end);
    }

    #[test]
    fn compact_table_padding_anchors_to_separator_without_changing_source() {
        let source = "|h1|h2|\n|---|---|\n|one|two|\n|a|b|\n";
        let spans = parse(source);
        let layouts = table_layouts(source, &spans);

        assert_eq!(layouts.len(), 3);
        assert_eq!(
            source[layouts[1].cells[0].padding_anchor.clone()].to_string(),
            "|"
        );
        assert_eq!(source, "|h1|h2|\n|---|---|\n|one|two|\n|a|b|\n");
    }

    #[test]
    fn rendered_table_hides_only_its_structural_delimiter_row() {
        let source = "| h1 | h2 |\n| --- | --- |\n| one | two |\n";
        let spans = parse(source);
        let hidden = hidden_markers(source, &spans, source.chars().count());
        let delimiter_start = source.find("| ---").unwrap();
        let delimiter_start = source[..delimiter_start].chars().count();

        assert!(hidden.contains(&(delimiter_start..delimiter_start + 14)));
        assert!(!hidden.contains(&(0..1)));
    }

    #[test]
    fn active_table_row_reveals_only_that_row() {
        let source = "| A | B |\n| --- | --- |\n| one | two |\n";
        let spans = parse(source);
        let body = find(&spans, SpanKind::TableRow);
        let presented = presentation_spans(source, &spans, body.content.start + 2);

        assert!(!presented.iter().any(|span| span.kind == SpanKind::TableRow));
        assert!(
            presented
                .iter()
                .any(|span| span.kind == SpanKind::TableHeader)
        );
        assert!(
            presented
                .iter()
                .any(|span| span.kind == SpanKind::TableDelimiter)
        );
    }

    #[test]
    fn parses_setext_headings_thematic_breaks_and_nested_quotes() {
        let source = "Setext **title**\n===\n\n---\n\n> > nested quote\n";
        let spans = parse(source);
        let heading = find(&spans, SpanKind::Heading(1));
        let quote = find(&spans, SpanKind::BlockQuote);

        assert_eq!(heading.content, 0..16);
        assert_eq!(heading.markers, vec![17..20]);
        assert!(spans.iter().any(|span| span.kind == SpanKind::Strong));
        assert!(
            spans
                .iter()
                .any(|span| span.kind == SpanKind::ThematicBreak)
        );
        assert_eq!(quote.content.start, 31);
    }

    #[test]
    fn parses_web_and_email_autolinks_but_not_angle_bracket_prose() {
        let source = "<https://example.test> <person@example.test> <not a link>";
        let links: Vec<_> = parse(source)
            .into_iter()
            .filter(|span| span.kind == SpanKind::Link)
            .collect();

        assert_eq!(links.len(), 2);
        assert_eq!(links[0].content, 1..21);
        assert_eq!(links[1].content, 24..43);
    }

    #[test]
    fn parses_blocks_and_lists() {
        let source = "# Heading\n> quote\n- item\n2. next\n- [ ] task\n```rs\ncode\n```\n";
        let spans = parse(source);
        assert!(spans.iter().any(|span| span.kind == SpanKind::Heading(1)));
        assert!(spans.iter().any(|span| span.kind == SpanKind::BlockQuote));
        assert!(
            spans
                .iter()
                .any(|span| span.kind == SpanKind::UnorderedList)
        );
        assert!(spans.iter().any(|span| span.kind == SpanKind::OrderedList));
        assert!(spans.iter().any(|span| span.kind == SpanKind::TaskList));
        let code = find(&spans, SpanKind::CodeBlock);
        assert_eq!(
            &source.chars().collect::<Vec<_>>()[code.content.clone()],
            &['c', 'o', 'd', 'e', '\n']
        );
        let label = find(&spans, SpanKind::CodeFenceLabel);
        assert_eq!(
            &source.chars().collect::<Vec<_>>()[label.content.clone()],
            &['r', 's']
        );
    }

    #[test]
    fn empty_fence_keeps_one_code_line_and_exposes_its_label() {
        let source = "```code\n\n```\n";
        let spans = parse(source);
        let code = find(&spans, SpanKind::CodeBlock);
        let label = find(&spans, SpanKind::CodeFenceLabel);

        assert_eq!(
            &source.chars().collect::<Vec<_>>()[code.content.clone()],
            &['\n']
        );
        assert_eq!(
            &source.chars().collect::<Vec<_>>()[label.content.clone()],
            &['c', 'o', 'd', 'e']
        );
        let hidden = hidden_markers(source, &spans, source.chars().count());
        assert!(
            hidden
                .iter()
                .all(|range| range.end <= label.full.start || range.start >= label.full.end)
        );
    }

    #[test]
    fn active_code_block_includes_its_fences_and_body() {
        let source = "before\n```c\nint main(void) {}\n```\nafter\n";
        let spans = parse(source);
        let code = find(&spans, SpanKind::CodeBlock);

        assert_eq!(
            active_code_block_range(&spans, code.full.start),
            Some(code.full.clone())
        );
        assert_eq!(
            active_code_block_range(&spans, code.content.start + 3),
            Some(code.full.clone())
        );
        assert_eq!(
            active_code_block_range(&spans, code.full.end),
            Some(code.full.clone())
        );
        assert_eq!(active_code_block_range(&spans, code.full.end + 1), None);
    }

    #[test]
    fn nested_lists_keep_source_indentation_and_expose_stylable_markers() {
        let source = "- parent\n    * child\n        2. grandchild\n";
        let spans = parse(source);
        let lists: Vec<_> = spans
            .iter()
            .filter(|span| matches!(span.kind, SpanKind::UnorderedList | SpanKind::OrderedList))
            .collect();

        assert_eq!(lists.len(), 3);
        assert_eq!(lists[0].list_marker(), Some(0..1));
        assert_eq!(lists[1].full.start, 13);
        assert_eq!(lists[1].list_marker(), Some(13..14));
        assert_eq!(lists[2].full.start, 29);
        assert_eq!(lists[2].list_marker(), Some(29..31));
        assert_eq!(source, "- parent\n    * child\n        2. grandchild\n");
    }

    #[test]
    fn active_list_reveals_the_complete_contiguous_list_block() {
        let source = "- parent\n    * child\n        2. grandchild\n\n- separate\n";
        let spans = parse(source);
        let child_line = source.find("    * child").unwrap();
        let child_indent = source[..child_line + 2].chars().count();
        let first_block_end = source.find("\n\n").unwrap();
        let first_block_end = source[..first_block_end].chars().count();

        assert_eq!(
            active_list_block_range(source, &spans, child_indent),
            Some(0..first_block_end)
        );
        let presented = presentation_spans(source, &spans, child_indent);
        let visible_lists = presented
            .iter()
            .filter(|span| {
                matches!(
                    span.kind,
                    SpanKind::UnorderedList | SpanKind::OrderedList | SpanKind::TaskList
                )
            })
            .count();
        assert_eq!(visible_lists, 1);
    }

    #[test]
    fn ordinary_text_terminates_an_active_list_block() {
        let source = "- first\nparagraph\n- second\n";
        let spans = parse(source);
        let first = find(&spans, SpanKind::UnorderedList);

        assert_eq!(
            active_list_block_range(source, &spans, first.content.start),
            Some(first.full.clone())
        );
    }

    #[test]
    fn hierarchical_ordered_markers_render_as_list_items() {
        let source = "1. parent\n    1.1. child\n        1.1.1. grandchild\n";
        let spans = parse(source);
        let ordered: Vec<_> = spans
            .iter()
            .filter(|span| span.kind == SpanKind::OrderedList)
            .collect();

        assert_eq!(ordered.len(), 3);
        assert_eq!(ordered[1].list_marker(), Some(14..18));
        assert_eq!(ordered[2].list_marker(), Some(33..39));
    }

    #[test]
    fn escaped_delimiters_do_not_render() {
        assert!(parse(r"\**literal**").is_empty());
    }

    #[test]
    fn incomplete_fence_stays_raw() {
        assert!(parse("```rust\nlet value = 1;\n").is_empty());
    }
}
