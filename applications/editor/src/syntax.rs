use std::{ops::Range, path::Path};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CodeLanguage {
    Rust,
    C,
    Cpp,
    Python,
    JavaScript,
    TypeScript,
    Shell,
    Json,
    Go,
    Java,
    Html,
    Css,
    Sql,
    Generic,
}

impl CodeLanguage {
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::Python => "Python",
            Self::JavaScript => "JavaScript",
            Self::TypeScript => "TypeScript",
            Self::Shell => "Shell",
            Self::Json => "JSON",
            Self::Go => "Go",
            Self::Java => "Java",
            Self::Html => "HTML",
            Self::Css => "CSS",
            Self::Sql => "SQL",
            Self::Generic => "Code",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SyntaxKind {
    Keyword,
    Type,
    String,
    Comment,
    Number,
    Constant,
    Function,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SyntaxSpan {
    pub kind: SyntaxKind,
    pub range: Range<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodeRegion {
    pub language: CodeLanguage,
    pub range: Range<usize>,
}

pub fn document_language(path: Option<&Path>, source: &str) -> Option<CodeLanguage> {
    if path
        .and_then(|path| path.extension())
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(extension.to_ascii_lowercase().as_str(), "md" | "markdown")
        })
        || !fenced_regions(source).is_empty()
    {
        return None;
    }
    path.and_then(language_from_path)
        .or_else(|| detect_language(source))
}

pub fn language_from_path(path: &Path) -> Option<CodeLanguage> {
    if path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| matches!(name, "Makefile" | "Dockerfile" | "Containerfile"))
    {
        return Some(CodeLanguage::Shell);
    }
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "rs" => Some(CodeLanguage::Rust),
        "c" | "h" => Some(CodeLanguage::C),
        "cc" | "cpp" | "cxx" | "hh" | "hpp" | "hxx" => Some(CodeLanguage::Cpp),
        "py" | "pyw" => Some(CodeLanguage::Python),
        "js" | "jsx" | "mjs" | "cjs" => Some(CodeLanguage::JavaScript),
        "ts" | "tsx" | "mts" | "cts" => Some(CodeLanguage::TypeScript),
        "sh" | "bash" | "zsh" | "fish" => Some(CodeLanguage::Shell),
        "json" | "jsonc" => Some(CodeLanguage::Json),
        "go" => Some(CodeLanguage::Go),
        "java" => Some(CodeLanguage::Java),
        "html" | "htm" | "xhtml" | "xml" | "svg" => Some(CodeLanguage::Html),
        "css" | "scss" | "sass" | "less" => Some(CodeLanguage::Css),
        "sql" => Some(CodeLanguage::Sql),
        _ => None,
    }
}

pub fn language_from_hint(hint: &str) -> Option<CodeLanguage> {
    match hint.trim().to_ascii_lowercase().as_str() {
        "rust" | "rs" => Some(CodeLanguage::Rust),
        "c" => Some(CodeLanguage::C),
        "cpp" | "c++" | "cc" | "cxx" => Some(CodeLanguage::Cpp),
        "python" | "py" => Some(CodeLanguage::Python),
        "javascript" | "js" | "jsx" | "node" => Some(CodeLanguage::JavaScript),
        "typescript" | "ts" | "tsx" => Some(CodeLanguage::TypeScript),
        "shell" | "sh" | "bash" | "zsh" => Some(CodeLanguage::Shell),
        "json" | "jsonc" => Some(CodeLanguage::Json),
        "go" | "golang" => Some(CodeLanguage::Go),
        "java" => Some(CodeLanguage::Java),
        "html" | "xml" | "svg" => Some(CodeLanguage::Html),
        "css" | "scss" | "sass" | "less" => Some(CodeLanguage::Css),
        "sql" => Some(CodeLanguage::Sql),
        _ => None,
    }
}

pub fn fenced_regions(source: &str) -> Vec<CodeRegion> {
    let chars: Vec<char> = source.chars().collect();
    let mut regions = Vec::new();
    let mut line_start = 0;
    let mut open: Option<(char, usize, usize, Option<CodeLanguage>)> = None;

    while line_start < chars.len() {
        let line_end = chars[line_start..]
            .iter()
            .position(|ch| *ch == '\n')
            .map_or(chars.len(), |offset| line_start + offset);
        let next_line = (line_end + usize::from(line_end < chars.len())).min(chars.len());
        let body_start = line_start
            + chars[line_start..line_end]
                .iter()
                .take_while(|ch| matches!(ch, ' ' | '\t'))
                .count();

        if let Some((fence_char, fence_len, content_start, hint)) = open {
            let closing_len = chars[body_start..line_end]
                .iter()
                .take_while(|ch| **ch == fence_char)
                .count();
            if closing_len >= fence_len {
                let code: String = chars[content_start..line_start].iter().collect();
                regions.push(CodeRegion {
                    language: hint
                        .or_else(|| detect_language(&code))
                        .unwrap_or(CodeLanguage::Generic),
                    range: content_start..line_start,
                });
                open = None;
            }
            line_start = next_line;
            continue;
        }

        let Some(fence_char @ ('`' | '~')) = chars.get(body_start).copied() else {
            line_start = next_line;
            continue;
        };
        let fence_len = chars[body_start..line_end]
            .iter()
            .take_while(|ch| **ch == fence_char)
            .count();
        if fence_len >= 3 {
            let hint: String = chars[body_start + fence_len..line_end]
                .iter()
                .collect::<String>()
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_owned();
            open = Some((fence_char, fence_len, next_line, language_from_hint(&hint)));
        }
        line_start = next_line;
    }

    if let Some((_, _, content_start, hint)) = open {
        let code: String = chars[content_start..].iter().collect();
        regions.push(CodeRegion {
            language: hint
                .or_else(|| detect_language(&code))
                .unwrap_or(CodeLanguage::Generic),
            range: content_start..chars.len(),
        });
    }
    regions
}

pub fn detect_language(source: &str) -> Option<CodeLanguage> {
    let trimmed = source.trim_start();
    let lower = trimmed.to_ascii_lowercase();
    if trimmed.starts_with("#!/") {
        return Some(CodeLanguage::Shell);
    }
    if trimmed.starts_with("<!DOCTYPE")
        || trimmed.starts_with("<html")
        || (trimmed.starts_with('<') && trimmed.contains("</"))
    {
        return Some(CodeLanguage::Html);
    }
    if trimmed.starts_with('{')
        && trimmed.ends_with('}')
        && (trimmed.contains("\":") || trimmed.contains("\" :"))
    {
        return Some(CodeLanguage::Json);
    }
    if lower.contains("fn main(")
        || has_line_prefix(&lower, "let mut ")
        || has_line_prefix(&lower, "impl ")
    {
        return Some(CodeLanguage::Rust);
    }
    if lower.contains("#include ") || lower.contains("int main(") || lower.contains("printf(") {
        return Some(CodeLanguage::C);
    }
    if has_line_prefix(&lower, "package ") && has_line_prefix(&lower, "func ") {
        return Some(CodeLanguage::Go);
    }
    if lower.contains("public class ") || lower.contains("system.out.") {
        return Some(CodeLanguage::Java);
    }
    if has_line_prefix(&lower, "def ")
        || has_line_prefix(&lower, "import ")
        || has_line_prefix(&lower, "from ") && lower.contains(" import ")
    {
        return Some(CodeLanguage::Python);
    }
    if has_line_prefix(&lower, "interface ")
        || lower.contains(": string")
        || lower.contains(": number")
    {
        return Some(CodeLanguage::TypeScript);
    }
    if ((has_line_prefix(&lower, "const ") || has_line_prefix(&lower, "let "))
        && lower.contains('=')
        && (lower.contains(';') || lower.contains("=>")))
        || has_line_prefix(&lower, "function ")
        || lower.contains("=>")
        || lower.contains("console.log(")
    {
        return Some(CodeLanguage::JavaScript);
    }
    if (lower.starts_with("select ") || lower.starts_with("with ")) && lower.contains(" from ") {
        return Some(CodeLanguage::Sql);
    }
    if trimmed.contains('{')
        && trimmed.contains('}')
        && trimmed.contains(':')
        && trimmed.contains(';')
    {
        return Some(CodeLanguage::Css);
    }
    None
}

fn has_line_prefix(source: &str, prefix: &str) -> bool {
    source
        .lines()
        .any(|line| line.trim_start().starts_with(prefix))
}

pub fn highlight(source: &str, language: CodeLanguage, offset: usize) -> Vec<SyntaxSpan> {
    let chars: Vec<char> = source.chars().collect();
    let mut spans = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        if let Some(end) = comment_end(&chars, index, language) {
            spans.push(span(SyntaxKind::Comment, index, end, offset));
            index = end;
            continue;
        }
        if matches!(chars[index], '\'' | '"' | '`') {
            let quote = chars[index];
            let mut end = index + 1;
            while end < chars.len() {
                if chars[end] == '\\' {
                    end = (end + 2).min(chars.len());
                } else if chars[end] == quote {
                    end += 1;
                    break;
                } else {
                    end += 1;
                }
            }
            spans.push(span(SyntaxKind::String, index, end, offset));
            index = end;
            continue;
        }
        if language == CodeLanguage::Html && chars[index] == '<' {
            let mut start = index + 1;
            if chars.get(start) == Some(&'/') {
                start += 1;
            }
            let mut end = start;
            while end < chars.len() && is_identifier_continue(chars[end]) {
                end += 1;
            }
            if end > start {
                spans.push(span(SyntaxKind::Keyword, start, end, offset));
                index = end;
                continue;
            }
        }
        if chars[index].is_ascii_digit() {
            let mut end = index + 1;
            while end < chars.len()
                && (chars[end].is_ascii_alphanumeric()
                    || matches!(chars[end], '.' | '_' | 'x' | 'X'))
            {
                end += 1;
            }
            spans.push(span(SyntaxKind::Number, index, end, offset));
            index = end;
            continue;
        }
        if is_identifier_start(chars[index]) {
            let mut end = index + 1;
            while end < chars.len() && is_identifier_continue(chars[end]) {
                end += 1;
            }
            let word: String = chars[index..end].iter().collect();
            let kind = if keywords(language).contains(&word.as_str()) {
                Some(SyntaxKind::Keyword)
            } else if types(language).contains(&word.as_str())
                || language == CodeLanguage::Css && next_non_space(&chars, end) == Some(':')
            {
                Some(SyntaxKind::Type)
            } else if matches!(word.as_str(), "true" | "false" | "null" | "None" | "nil")
                || (word.len() > 1 && word.chars().all(|ch| ch.is_ascii_uppercase() || ch == '_'))
            {
                Some(SyntaxKind::Constant)
            } else if next_non_space(&chars, end) == Some('(') {
                Some(SyntaxKind::Function)
            } else {
                None
            };
            if let Some(kind) = kind {
                spans.push(span(kind, index, end, offset));
            }
            index = end;
            continue;
        }
        index += 1;
    }
    spans
}

fn span(kind: SyntaxKind, start: usize, end: usize, offset: usize) -> SyntaxSpan {
    SyntaxSpan {
        kind,
        range: start + offset..end + offset,
    }
}

fn comment_end(chars: &[char], index: usize, language: CodeLanguage) -> Option<usize> {
    let line_end = || {
        chars[index..]
            .iter()
            .position(|ch| *ch == '\n')
            .map_or(chars.len(), |length| index + length)
    };
    if matches!(language, CodeLanguage::Python | CodeLanguage::Shell)
        && chars.get(index) == Some(&'#')
    {
        return Some(line_end());
    }
    if language == CodeLanguage::Sql
        && chars.get(index) == Some(&'-')
        && chars.get(index + 1) == Some(&'-')
    {
        return Some(line_end());
    }
    if !matches!(
        language,
        CodeLanguage::Python | CodeLanguage::Shell | CodeLanguage::Json
    ) && chars.get(index) == Some(&'/')
        && chars.get(index + 1) == Some(&'/')
    {
        return Some(line_end());
    }
    if chars.get(index) == Some(&'/') && chars.get(index + 1) == Some(&'*') {
        let end = (index + 2..chars.len().saturating_sub(1))
            .find(|position| chars[*position] == '*' && chars[*position + 1] == '/')
            .map_or(chars.len(), |position| position + 2);
        return Some(end);
    }
    if language == CodeLanguage::Html && chars.get(index..index + 4) == Some(&['<', '!', '-', '-'])
    {
        let end = (index + 4..chars.len().saturating_sub(2))
            .find(|position| chars[*position..*position + 3] == ['-', '-', '>'])
            .map_or(chars.len(), |position| position + 3);
        return Some(end);
    }
    None
}

fn is_identifier_start(ch: char) -> bool {
    ch == '_' || ch.is_alphabetic()
}

fn is_identifier_continue(ch: char) -> bool {
    ch == '_' || ch.is_alphanumeric()
}

fn next_non_space(chars: &[char], start: usize) -> Option<char> {
    chars[start..]
        .iter()
        .copied()
        .find(|ch| !ch.is_whitespace())
}

fn keywords(language: CodeLanguage) -> &'static [&'static str] {
    match language {
        CodeLanguage::Rust => &[
            "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
            "extern", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
            "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait",
            "type", "unsafe", "use", "where", "while",
        ],
        CodeLanguage::C | CodeLanguage::Cpp => &[
            "auto",
            "break",
            "case",
            "class",
            "const",
            "continue",
            "default",
            "delete",
            "do",
            "else",
            "enum",
            "extern",
            "for",
            "if",
            "namespace",
            "new",
            "private",
            "protected",
            "public",
            "return",
            "sizeof",
            "static",
            "struct",
            "switch",
            "template",
            "typedef",
            "union",
            "using",
            "virtual",
            "while",
        ],
        CodeLanguage::Python => &[
            "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
            "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in",
            "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
            "with", "yield",
        ],
        CodeLanguage::JavaScript | CodeLanguage::TypeScript => &[
            "async",
            "await",
            "break",
            "case",
            "catch",
            "class",
            "const",
            "continue",
            "debugger",
            "default",
            "delete",
            "do",
            "else",
            "export",
            "extends",
            "finally",
            "for",
            "from",
            "function",
            "if",
            "import",
            "in",
            "instanceof",
            "let",
            "new",
            "of",
            "return",
            "static",
            "switch",
            "throw",
            "try",
            "typeof",
            "var",
            "void",
            "while",
            "with",
            "yield",
            "interface",
            "implements",
            "keyof",
            "namespace",
            "readonly",
        ],
        CodeLanguage::Shell => &[
            "case", "do", "done", "elif", "else", "esac", "export", "fi", "for", "function", "if",
            "in", "local", "readonly", "select", "then", "until", "while",
        ],
        CodeLanguage::Go => &[
            "break",
            "case",
            "chan",
            "const",
            "continue",
            "default",
            "defer",
            "else",
            "fallthrough",
            "for",
            "func",
            "go",
            "goto",
            "if",
            "import",
            "interface",
            "map",
            "package",
            "range",
            "return",
            "select",
            "struct",
            "switch",
            "type",
            "var",
        ],
        CodeLanguage::Java => &[
            "abstract",
            "assert",
            "break",
            "case",
            "catch",
            "class",
            "const",
            "continue",
            "default",
            "do",
            "else",
            "enum",
            "extends",
            "final",
            "finally",
            "for",
            "if",
            "implements",
            "import",
            "instanceof",
            "interface",
            "native",
            "new",
            "package",
            "private",
            "protected",
            "public",
            "return",
            "static",
            "strictfp",
            "super",
            "switch",
            "synchronized",
            "this",
            "throw",
            "throws",
            "transient",
            "try",
            "volatile",
            "while",
        ],
        CodeLanguage::Sql => &[
            "ALTER", "AND", "AS", "BY", "CREATE", "DELETE", "DISTINCT", "DROP", "FROM", "GROUP",
            "HAVING", "INSERT", "INTO", "JOIN", "LIMIT", "NOT", "NULL", "ON", "OR", "ORDER",
            "SELECT", "SET", "TABLE", "UPDATE", "VALUES", "WHERE", "WITH", "alter", "and", "as",
            "by", "create", "delete", "distinct", "drop", "from", "group", "having", "insert",
            "into", "join", "limit", "not", "null", "on", "or", "order", "select", "set", "table",
            "update", "values", "where", "with",
        ],
        _ => &[],
    }
}

fn types(language: CodeLanguage) -> &'static [&'static str] {
    match language {
        CodeLanguage::Rust => &[
            "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "str", "u8",
            "u16", "u32", "u64", "u128", "usize", "String", "Vec", "Option", "Result",
        ],
        CodeLanguage::C | CodeLanguage::Cpp => &[
            "bool", "char", "double", "float", "int", "long", "short", "signed", "unsigned",
            "void", "size_t", "string",
        ],
        CodeLanguage::Python => &[
            "bool", "bytes", "dict", "float", "int", "list", "set", "str", "tuple",
        ],
        CodeLanguage::JavaScript | CodeLanguage::TypeScript => &[
            "any", "bigint", "boolean", "never", "number", "object", "string", "symbol", "unknown",
        ],
        CodeLanguage::Go => &[
            "bool",
            "byte",
            "complex64",
            "complex128",
            "error",
            "float32",
            "float64",
            "int",
            "int8",
            "int16",
            "int32",
            "int64",
            "rune",
            "string",
            "uint",
            "uint8",
            "uint16",
            "uint32",
            "uint64",
            "uintptr",
        ],
        CodeLanguage::Java => &[
            "boolean", "byte", "char", "double", "float", "int", "long", "short", "String",
        ],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_language_from_hint_path_and_content() {
        assert_eq!(language_from_hint("rust"), Some(CodeLanguage::Rust));
        assert_eq!(
            language_from_path(Path::new("main.py")),
            Some(CodeLanguage::Python)
        );
        assert_eq!(
            detect_language("fn main() { let value = 1; }"),
            Some(CodeLanguage::Rust)
        );
        assert_eq!(detect_language("# A Markdown heading"), None);
        assert_eq!(detect_language("A const value in prose is not code."), None);
        assert_eq!(
            document_language(Some(Path::new("notes.md")), "const value = 1;"),
            None
        );
        assert_eq!(
            document_language(Some(Path::new("main.rs")), "plain text"),
            Some(CodeLanguage::Rust)
        );
    }

    #[test]
    fn fences_prefer_hints_and_incomplete_fences_still_color() {
        let hinted = fenced_regions("```python\ndef hello():\n    return 1\n```\n");
        assert_eq!(hinted[0].language, CodeLanguage::Python);
        assert_eq!(
            &"```python\ndef hello():\n    return 1\n```\n"
                .chars()
                .collect::<Vec<_>>()[hinted[0].range.clone()],
            &"def hello():\n    return 1\n".chars().collect::<Vec<_>>()
        );

        let incomplete = fenced_regions("```\nconst answer = 42;");
        assert_eq!(incomplete[0].language, CodeLanguage::JavaScript);
        assert_eq!(
            incomplete[0].range.end,
            "```\nconst answer = 42;".chars().count()
        );
    }

    #[test]
    fn highlights_tokens_with_character_offsets() {
        let source = "é // note\nlet answer: i32 = \"forty two\";";
        let spans = highlight(source, CodeLanguage::Rust, 7);
        let chars: Vec<char> = source.chars().collect();
        let text_for = |kind| {
            let span = spans.iter().find(|span| span.kind == kind).unwrap();
            chars[span.range.start - 7..span.range.end - 7]
                .iter()
                .collect::<String>()
        };
        assert_eq!(text_for(SyntaxKind::Comment), "// note");
        assert_eq!(text_for(SyntaxKind::Keyword), "let");
        assert_eq!(text_for(SyntaxKind::Type), "i32");
        assert_eq!(text_for(SyntaxKind::String), "\"forty two\"");
    }
}
