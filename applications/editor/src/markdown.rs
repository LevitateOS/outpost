use std::ops::Range;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpanKind {
    Strong,
    Emphasis,
    Strikethrough,
    InlineCode,
    Link,
    Heading(u8),
    BlockQuote,
    CodeBlock,
    CodeFenceLabel,
    UnorderedList,
    OrderedList,
    TaskList,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarkdownSpan {
    pub kind: SpanKind,
    pub full: Range<usize>,
    pub content: Range<usize>,
    pub markers: Vec<Range<usize>>,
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
            inline_start = body_start
                + if chars.get(body_start + 1) == Some(&' ') {
                    2
                } else {
                    1
                };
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

pub fn hidden_markers(spans: &[MarkdownSpan], caret: usize) -> Vec<Range<usize>> {
    presentation_spans(spans, caret)
        .into_iter()
        .flat_map(|span| span.markers.iter().cloned())
        .collect()
}

pub fn presentation_spans(spans: &[MarkdownSpan], caret: usize) -> Vec<&MarkdownSpan> {
    let active_block = spans
        .iter()
        .find(|span| span.kind.is_block() && span.is_active(caret))
        .map(|span| span.full.clone());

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
        assert!(hidden_markers(&spans, 10).is_empty());
        assert_eq!(hidden_markers(&spans, 11), vec![0..2, 8..10]);
        assert_eq!(source, "**foobar** ");
    }

    #[test]
    fn clicking_rendered_content_reveals_its_markers() {
        let spans = parse("before **bold** after");
        assert_eq!(hidden_markers(&spans, 0), vec![7..9, 13..15]);
        assert!(hidden_markers(&spans, 10).is_empty());
    }

    #[test]
    fn heading_stays_entirely_raw_until_caret_leaves_its_line() {
        let source = "## heading with **bold**\nnext";
        let spans = parse(source);
        let line_end = source[..source.find('\n').unwrap()].chars().count();

        assert!(presentation_spans(&spans, line_end).is_empty());
        assert!(hidden_markers(&spans, line_end).is_empty());

        let next_line = line_end + 1;
        let rendered = presentation_spans(&spans, next_line);
        assert!(
            rendered
                .iter()
                .any(|span| span.kind == SpanKind::Heading(2))
        );
        assert!(rendered.iter().any(|span| span.kind == SpanKind::Strong));
        assert_eq!(
            hidden_markers(&spans, next_line),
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
        let hidden = hidden_markers(&spans, source.chars().count());
        assert!(
            hidden
                .iter()
                .all(|range| range.end <= label.full.start || range.start >= label.full.end)
        );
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
