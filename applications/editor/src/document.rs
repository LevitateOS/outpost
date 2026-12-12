use std::path::{Path, PathBuf};

use crate::editing::IndentSettings;
use crate::settings::WrapWidth;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EditorMode {
    Document,
    Code,
    Config,
    Dsl,
}

impl EditorMode {
    pub fn name(self) -> &'static str {
        match self {
            Self::Document => "Document",
            Self::Code => "Code",
            Self::Config => "Config",
            Self::Dsl => "DSL",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModeSelection {
    Automatic,
    Document,
    Code,
    Config,
    Dsl,
}

impl ModeSelection {
    pub fn resolve(self, path: Option<&Path>, source: &str) -> EditorMode {
        match self {
            Self::Automatic => detect_mode(path, source),
            Self::Document => EditorMode::Document,
            Self::Code => EditorMode::Code,
            Self::Config => EditorMode::Config,
            Self::Dsl => EditorMode::Dsl,
        }
    }
}

pub fn detect_mode(path: Option<&Path>, source: &str) -> EditorMode {
    if let Some(mode) = path.and_then(mode_from_path) {
        return mode;
    }
    mode_from_content(source).unwrap_or(EditorMode::Document)
}

pub fn presentation_cursor(cursor: usize) -> usize {
    if cursor == 0 { usize::MAX } else { cursor }
}

fn mode_from_path(path: &Path) -> Option<EditorMode> {
    let name = path.file_name()?.to_str()?;
    let lower_name = name.to_ascii_lowercase();
    if matches!(
        lower_name.as_str(),
        "dockerfile" | "containerfile" | "makefile" | "gnumakefile" | "justfile"
    ) {
        return Some(EditorMode::Dsl);
    }
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    match extension.as_str() {
        "md" | "markdown" | "mdown" | "mkd" | "txt" | "rst" => Some(EditorMode::Document),
        "json" | "jsonc" | "yaml" | "yml" | "toml" | "ini" | "conf" | "cfg" | "properties" => {
            Some(EditorMode::Config)
        }
        "sql" | "graphql" | "gql" => Some(EditorMode::Dsl),
        "rs" | "c" | "h" | "cc" | "cpp" | "cxx" | "hh" | "hpp" | "hxx" | "py" | "pyw" | "js"
        | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts" | "sh" | "bash" | "zsh" | "fish"
        | "go" | "java" | "html" | "htm" | "xhtml" | "xml" | "svg" | "css" | "scss" | "sass"
        | "less" => Some(EditorMode::Code),
        _ => None,
    }
}

fn mode_from_content(source: &str) -> Option<EditorMode> {
    let trimmed = source.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if looks_like_markdown_document(trimmed) {
        return Some(EditorMode::Document);
    }
    if (trimmed.starts_with('{') && trimmed.ends_with('}'))
        || (trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.contains(':'))
        || trimmed.starts_with("---\n")
        || looks_like_config(trimmed)
    {
        return Some(EditorMode::Config);
    }
    if starts_with_dsl_keyword(&lower)
        || lower.lines().any(|line| {
            let line = line.trim_start();
            line.starts_with("from ")
                || line.starts_with("run ")
                || line.starts_with("cmd ")
                || line.starts_with("entrypoint ")
        })
    {
        return Some(EditorMode::Dsl);
    }
    if trimmed.starts_with("#!/")
        || lower.contains("fn main(")
        || lower.contains("int main(")
        || lower.contains("public class ")
        || lower.lines().any(|line| {
            let line = line.trim_start();
            line.starts_with("def ")
                || line.starts_with("function ")
                || line.starts_with("import ")
                || line.starts_with("#include ")
        })
    {
        return Some(EditorMode::Code);
    }
    None
}

fn looks_like_markdown_document(source: &str) -> bool {
    source.lines().any(|line| {
        let line = line.trim_start();
        line.starts_with("```")
            || line.starts_with("~~~")
            || line.starts_with("# ")
            || line.starts_with("## ")
            || line.starts_with("### ")
            || line.starts_with("> ")
            || line.starts_with("- ")
            || line.starts_with("* ")
            || line.starts_with("+ ")
    })
}

fn looks_like_config(source: &str) -> bool {
    let structured_lines = source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter(|line| {
            line.starts_with('[')
                || line.split_once(':').is_some_and(|(key, value)| {
                    !key.contains(' ') && !key.is_empty() && !value.trim().is_empty()
                })
                || line.split_once('=').is_some_and(|(key, value)| {
                    !key.trim().contains(' ') && !key.trim().is_empty() && !value.trim().is_empty()
                })
        })
        .take(2)
        .count();
    structured_lines >= 2
}

fn starts_with_dsl_keyword(source: &str) -> bool {
    [
        "select ",
        "insert ",
        "update ",
        "delete ",
        "create table ",
        "query ",
        "mutation ",
        "subscription ",
        "schema ",
        "type ",
    ]
    .iter()
    .any(|keyword| source.starts_with(keyword))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Document {
    path: Option<PathBuf>,
    text: String,
    saved_text: String,
    pub cursor: usize,
    pub live_rendering: bool,
    pub line_wrapping: bool,
    pub wrap_width: WrapWidth,
    pub auto_indent: bool,
    pub indent: IndentSettings,
    pub mode: ModeSelection,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            path: None,
            text: String::new(),
            saved_text: String::new(),
            cursor: 0,
            live_rendering: true,
            line_wrapping: true,
            wrap_width: WrapWidth::Window,
            auto_indent: true,
            indent: IndentSettings::default(),
            mode: ModeSelection::Automatic,
        }
    }
}

impl Document {
    pub fn from_text(path: Option<PathBuf>, text: String) -> Self {
        Self {
            path,
            saved_text: text.clone(),
            text,
            ..Self::default()
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: String) {
        self.text = text;
        self.cursor = self.cursor.min(self.text.chars().count());
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn set_path(&mut self, path: PathBuf) {
        self.path = Some(path);
    }

    pub fn effective_mode(&self) -> EditorMode {
        self.mode.resolve(self.path(), self.text())
    }

    pub fn is_dirty(&self) -> bool {
        self.text != self.saved_text
    }

    pub fn is_empty_untitled(&self) -> bool {
        self.path.is_none() && self.text.is_empty()
    }

    pub fn mark_saved(&mut self) {
        self.saved_text.clone_from(&self.text);
    }

    pub fn title(&self) -> String {
        let base = self
            .path
            .as_ref()
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("Untitled");
        if self.is_dirty() {
            format!("{base} •")
        } else {
            base.to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_state_tracks_saved_source_exactly() {
        let mut document = Document::from_text(None, "**foobar**".into());
        assert!(!document.is_dirty());
        document.set_text("**foobar** ".into());
        assert!(document.is_dirty());
        document.mark_saved();
        assert!(!document.is_dirty());
        assert_eq!(document.text(), "**foobar** ");
    }

    #[test]
    fn tabs_can_hold_independent_document_state() {
        let mut first = Document::default();
        let mut second = Document::default();
        first.set_text("one".into());
        second.set_text("two".into());
        first.live_rendering = false;
        second.cursor = 2;
        assert_eq!(first.text(), "one");
        assert_eq!(second.text(), "two");
        assert!(!first.live_rendering);
        assert!(second.live_rendering);
        assert_eq!(second.cursor, 2);
    }

    #[test]
    fn automatic_mode_uses_filename_before_content_and_defaults_to_document() {
        assert_eq!(detect_mode(None, ""), EditorMode::Document);
        assert_eq!(
            detect_mode(Some(Path::new("notes.md")), "fn main() {}"),
            EditorMode::Document
        );
        assert_eq!(
            detect_mode(Some(Path::new("unknown.data")), "plain prose"),
            EditorMode::Document
        );
        assert_eq!(
            detect_mode(Some(Path::new("main.rs")), "plain prose"),
            EditorMode::Code
        );
        assert_eq!(
            detect_mode(Some(Path::new("settings.yaml")), "plain prose"),
            EditorMode::Config
        );
        assert_eq!(
            detect_mode(Some(Path::new("query.sql")), "plain prose"),
            EditorMode::Dsl
        );
    }

    #[test]
    fn automatic_mode_recognizes_structured_content_without_a_filename() {
        assert_eq!(detect_mode(None, "{\"enabled\": true}"), EditorMode::Config);
        assert_eq!(
            detect_mode(None, "name: outpost\nenabled: true"),
            EditorMode::Config
        );
        assert_eq!(detect_mode(None, "SELECT * FROM users"), EditorMode::Dsl);
        assert_eq!(detect_mode(None, "fn main() {}"), EditorMode::Code);
    }

    #[test]
    fn fenced_code_is_document_content_not_a_code_document() {
        let source = "# Example\n\n```c\nint main(void) {\n    return 0;\n}\n```\n\n* Notes";
        assert_eq!(detect_mode(None, source), EditorMode::Document);
        assert_eq!(
            detect_mode(Some(Path::new("testfile")), source),
            EditorMode::Document
        );
    }

    #[test]
    fn manual_mode_overrides_automatic_detection_per_document() {
        let mut document = Document::from_text(Some(PathBuf::from("notes.md")), "hello".into());
        assert_eq!(document.effective_mode(), EditorMode::Document);
        document.mode = ModeSelection::Code;
        assert_eq!(document.effective_mode(), EditorMode::Code);
    }

    #[test]
    fn only_an_empty_untitled_document_is_an_open_placeholder() {
        assert!(Document::default().is_empty_untitled());
        assert!(!Document::from_text(None, "draft".into()).is_empty_untitled());
        assert!(
            !Document::from_text(Some(PathBuf::from("empty.md")), String::new())
                .is_empty_untitled()
        );
    }

    #[test]
    fn top_left_caret_is_a_persistent_rendering_safe_space() {
        assert_eq!(presentation_cursor(0), usize::MAX);
        assert_eq!(presentation_cursor(1), 1);
        assert_eq!(presentation_cursor(14), 14);
    }
}
