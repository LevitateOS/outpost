#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum VimMode {
    #[default]
    Insert,
    Normal,
    Visual,
}

impl VimMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Insert => "INSERT",
            Self::Normal | Self::Visual => "COMMAND",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VimCommand {
    EnterInsert,
    EnterInsertAfter,
    EnterInsertLineStart,
    EnterInsertLineEnd,
    EnterNormal,
    EnterVisual,
    MoveLeft,
    MoveDown,
    MoveUp,
    MoveRight,
    LineStart,
    LineEnd,
    WordForward,
    WordBackward,
    GoToLine(usize),
    GoToLastLine,
    DeleteChar,
    DeleteLine,
    OpenBelow,
    OpenAbove,
    Paste,
    Yank,
    Undo,
    Redo,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExCommand {
    Write(Option<String>),
    WriteQuit(Option<String>),
    Quit { force: bool },
    Help,
}

pub fn parse_ex_command(input: &str) -> Result<ExCommand, &'static str> {
    let input = input
        .trim()
        .strip_prefix(':')
        .unwrap_or(input.trim())
        .trim();
    let (command, argument) =
        input
            .split_once(char::is_whitespace)
            .map_or((input, None), |(command, argument)| {
                let argument = argument.trim();
                (command, (!argument.is_empty()).then(|| argument.to_owned()))
            });

    match command {
        "w" => Ok(ExCommand::Write(argument)),
        "wq" | "x" => Ok(ExCommand::WriteQuit(argument)),
        "q" if argument.is_none() => Ok(ExCommand::Quit { force: false }),
        "q!" if argument.is_none() => Ok(ExCommand::Quit { force: true }),
        "help" | "h" if argument.is_none() => Ok(ExCommand::Help),
        _ => Err("Unknown command. Try :w, :w <file>, :wq, :q, :q!, or :help."),
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct VimState {
    pub mode: VimMode,
    pending: Option<char>,
    count: Option<usize>,
}

impl VimState {
    pub fn handle(&mut self, key: char, control: bool) -> Option<VimCommand> {
        if key == '\u{1b}' {
            self.mode = VimMode::Normal;
            self.pending = None;
            self.count = None;
            return Some(VimCommand::EnterNormal);
        }
        if self.mode == VimMode::Insert {
            return None;
        }
        if control && key == 'r' {
            return Some(VimCommand::Redo);
        }
        if self.pending == Some('d') {
            self.pending = None;
            self.count = None;
            return (key == 'd').then_some(VimCommand::DeleteLine);
        }
        if self.pending == Some('y') {
            self.pending = None;
            self.count = None;
            return (key == 'y').then_some(VimCommand::Yank);
        }
        if self.pending == Some('g') {
            self.pending = None;
            if key == 'g' {
                return Some(VimCommand::GoToLine(self.count.take().unwrap_or(1)));
            }
            self.count = None;
            return None;
        }
        if key.is_ascii_digit() {
            let digit = key.to_digit(10).unwrap_or_default() as usize;
            if digit == 0 && self.count.is_none() {
                return Some(VimCommand::LineStart);
            }
            self.count = Some(
                self.count
                    .unwrap_or_default()
                    .saturating_mul(10)
                    .saturating_add(digit),
            );
            return None;
        }
        if key == 'G' {
            return Some(
                self.count
                    .take()
                    .map_or(VimCommand::GoToLastLine, VimCommand::GoToLine),
            );
        }
        if key == 'g' {
            self.pending = Some('g');
            return None;
        }
        self.count = None;
        let command = match key {
            'i' => {
                self.mode = VimMode::Insert;
                VimCommand::EnterInsert
            }
            'a' => {
                self.mode = VimMode::Insert;
                VimCommand::EnterInsertAfter
            }
            'I' => {
                self.mode = VimMode::Insert;
                VimCommand::EnterInsertLineStart
            }
            'A' => {
                self.mode = VimMode::Insert;
                VimCommand::EnterInsertLineEnd
            }
            'v' => {
                self.mode = VimMode::Visual;
                VimCommand::EnterVisual
            }
            'h' => VimCommand::MoveLeft,
            'j' => VimCommand::MoveDown,
            'k' => VimCommand::MoveUp,
            'l' => VimCommand::MoveRight,
            '0' => VimCommand::LineStart,
            '$' => VimCommand::LineEnd,
            'w' => VimCommand::WordForward,
            'b' => VimCommand::WordBackward,
            'x' => VimCommand::DeleteChar,
            'o' => VimCommand::OpenBelow,
            'O' => VimCommand::OpenAbove,
            'p' => VimCommand::Paste,
            'u' => VimCommand::Undo,
            'd' | 'y' => {
                self.pending = Some(key);
                return None;
            }
            _ => return None,
        };
        Some(command)
    }

    pub fn enter_insert(&mut self) {
        self.mode = VimMode::Insert;
        self.pending = None;
        self.count = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_enters_normal_and_i_returns_to_insert() {
        let mut state = VimState::default();
        assert_eq!(state.handle('\u{1b}', false), Some(VimCommand::EnterNormal));
        assert_eq!(state.mode, VimMode::Normal);
        assert_eq!(state.handle('i', false), Some(VimCommand::EnterInsert));
        assert_eq!(state.mode, VimMode::Insert);
        assert_eq!(VimMode::Normal.label(), "COMMAND");
        assert_eq!(VimMode::Visual.label(), "COMMAND");
    }

    #[test]
    fn common_insert_commands_have_distinct_cursor_intent() {
        for (key, expected) in [
            ('i', VimCommand::EnterInsert),
            ('a', VimCommand::EnterInsertAfter),
            ('I', VimCommand::EnterInsertLineStart),
            ('A', VimCommand::EnterInsertLineEnd),
            ('o', VimCommand::OpenBelow),
            ('O', VimCommand::OpenAbove),
        ] {
            let mut state = VimState {
                mode: VimMode::Normal,
                ..VimState::default()
            };
            assert_eq!(state.handle(key, false), Some(expected));
            if matches!(key, 'i' | 'a' | 'I' | 'A') {
                assert_eq!(state.mode, VimMode::Insert);
            }
        }
    }

    #[test]
    fn pointer_entry_clears_pending_command_and_enters_insert() {
        let mut state = VimState {
            mode: VimMode::Normal,
            ..VimState::default()
        };
        assert_eq!(state.handle('d', false), None);
        state.enter_insert();
        assert_eq!(state.mode, VimMode::Insert);
        assert_eq!(state.handle('d', false), None);
    }

    #[test]
    fn document_jump_commands_support_first_last_and_counted_lines() {
        let mut state = VimState {
            mode: VimMode::Normal,
            ..VimState::default()
        };
        assert_eq!(state.handle('G', false), Some(VimCommand::GoToLastLine));
        assert_eq!(state.handle('g', false), None);
        assert_eq!(state.handle('g', false), Some(VimCommand::GoToLine(1)));
        assert_eq!(state.handle('4', false), None);
        assert_eq!(state.handle('2', false), None);
        assert_eq!(state.handle('G', false), Some(VimCommand::GoToLine(42)));
        assert_eq!(state.handle('1', false), None);
        assert_eq!(state.handle('0', false), None);
        assert_eq!(state.handle('g', false), None);
        assert_eq!(state.handle('g', false), Some(VimCommand::GoToLine(10)));
    }

    #[test]
    fn normal_navigation_and_double_commands_are_deterministic() {
        let mut state = VimState {
            mode: VimMode::Normal,
            ..VimState::default()
        };
        assert_eq!(state.handle('h', false), Some(VimCommand::MoveLeft));
        assert_eq!(state.handle('d', false), None);
        assert_eq!(state.handle('d', false), Some(VimCommand::DeleteLine));
        assert_eq!(state.handle('y', false), None);
        assert_eq!(state.handle('y', false), Some(VimCommand::Yank));
    }

    #[test]
    fn insert_mode_leaves_text_input_unhandled() {
        let mut state = VimState::default();
        assert_eq!(state.handle('j', false), None);
        assert_eq!(state.mode, VimMode::Insert);
    }

    #[test]
    fn ex_commands_parse_bounded_write_and_quit_forms() {
        assert_eq!(parse_ex_command(":w"), Ok(ExCommand::Write(None)));
        assert_eq!(
            parse_ex_command(":w notes.md"),
            Ok(ExCommand::Write(Some("notes.md".into())))
        );
        assert_eq!(
            parse_ex_command("wq notes.md"),
            Ok(ExCommand::WriteQuit(Some("notes.md".into())))
        );
        assert_eq!(parse_ex_command(":q!"), Ok(ExCommand::Quit { force: true }));
        assert!(parse_ex_command(":set number").is_err());
    }
}
