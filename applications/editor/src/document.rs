use std::path::{Path, PathBuf};

use crate::editing::IndentSettings;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DocumentFormat {
    Markdown,
}

impl DocumentFormat {
    pub fn detect(_path: Option<&Path>) -> Self {
        Self::Markdown
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Document {
    path: Option<PathBuf>,
    text: String,
    saved_text: String,
    pub cursor: usize,
    pub live_rendering: bool,
    pub indent: IndentSettings,
    pub format: DocumentFormat,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            path: None,
            text: String::new(),
            saved_text: String::new(),
            cursor: 0,
            live_rendering: true,
            indent: IndentSettings::default(),
            format: DocumentFormat::Markdown,
        }
    }
}

impl Document {
    pub fn from_text(path: Option<PathBuf>, text: String) -> Self {
        let format = DocumentFormat::detect(path.as_deref());
        Self {
            path,
            saved_text: text.clone(),
            text,
            format,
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
    fn markdown_is_the_default_for_known_and_unknown_file_names() {
        assert_eq!(DocumentFormat::detect(None), DocumentFormat::Markdown);
        assert_eq!(
            DocumentFormat::detect(Some(Path::new("notes.md"))),
            DocumentFormat::Markdown
        );
        assert_eq!(
            DocumentFormat::detect(Some(Path::new("unknown.data"))),
            DocumentFormat::Markdown
        );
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
}
