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

    pub const fn presents_markdown(self) -> bool {
        matches!(self, Self::Insert)
    }
}

pub fn distinctive_emacs_sequence(prefix: &mut bool, key: char, control: bool, alt: bool) -> bool {
    let key = key.to_ascii_lowercase();
    if std::mem::take(prefix) && control && matches!(key, 'f' | 's' | 'c') {
        return true;
    }
    if (alt && key == 'x') || (control && key == 'g') {
        return true;
    }
    if control && key == 'x' {
        *prefix = true;
    }
    false
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VimCommand {
    EnterInsert,
    EnterInsertAfter,
    EnterInsertLineStart,
    EnterInsertLineEnd,
    EnterNormal,
    EnterVisual,
    MoveLeft(usize),
    MoveDown(usize),
    MoveUp(usize),
    MoveRight(usize),
    LineStart,
    FirstNonBlank,
    LineEnd,
    WordForward(usize),
    WordBackward(usize),
    WordEnd { count: usize, big: bool },
    ViewTop,
    ViewMiddle,
    ViewBottom,
    GoToLine(usize),
    GoToLastLine,
    DeleteChar(usize),
    DeleteLine(usize),
    DeleteWord(usize),
    DeleteToLineEnd,
    ChangeWord(usize),
    ChangeInnerWord,
    ChangeToLineEnd,
    SubstituteLine,
    ReplaceChar(char),
    JoinLines(usize),
    OpenBelow,
    OpenAbove,
    Paste { before: bool, count: usize },
    Yank(usize),
    YankInnerWord,
    Indent { remove: bool, count: usize },
    Search,
    SearchNext { reverse: bool },
    Undo,
    Redo,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExCommand {
    Write { path: Option<String>, force: bool },
    WriteQuit { path: Option<String>, force: bool },
    Open { path: Option<String>, force: bool },
    NewTab,
    SaveAs { path: String, force: bool },
    Quit { force: bool },
    QuitAll { force: bool },
    WriteQuitAll { force: bool },
    Help,
}

impl ExCommand {
    pub const fn opens_document_for_editing(&self) -> bool {
        matches!(self, Self::Open { .. } | Self::NewTab)
    }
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

    let (command, force) = command
        .strip_suffix('!')
        .map_or((command, false), |command| (command, true));

    match command {
        "w" => Ok(ExCommand::Write {
            path: argument,
            force,
        }),
        "wq" | "x" => Ok(ExCommand::WriteQuit {
            path: argument,
            force,
        }),
        "o" | "e" => Ok(ExCommand::Open {
            path: argument,
            force,
        }),
        "new" | "tabnew" if argument.is_none() && !force => Ok(ExCommand::NewTab),
        "saveas" if argument.is_some() => Ok(ExCommand::SaveAs {
            path: argument.unwrap(),
            force,
        }),
        "q" if argument.is_none() => Ok(ExCommand::Quit { force }),
        "qa" if argument.is_none() => Ok(ExCommand::QuitAll { force }),
        "wqa" if argument.is_none() => Ok(ExCommand::WriteQuitAll { force }),
        "help" | "h" if argument.is_none() && !force => Ok(ExCommand::Help),
        _ => Err("Unknown command. Try :help for the supported command list."),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Pending {
    Go,
    Delete,
    Yank,
    YankInner,
    Change,
    ChangeInner,
    Indent,
    Unindent,
    Replace,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct VimState {
    pub mode: VimMode,
    pending: Option<Pending>,
    count: Option<usize>,
}

impl VimState {
    pub fn handle(&mut self, key: char, control: bool) -> Option<VimCommand> {
        if key == '\u{1b}' {
            self.enter_normal();
            return Some(VimCommand::EnterNormal);
        }
        if self.mode == VimMode::Insert {
            return None;
        }
        if control && key == 'r' {
            return Some(VimCommand::Redo);
        }
        if let Some(pending) = self.pending.take() {
            let count = self.count.take().unwrap_or(1);
            return match (pending, key) {
                (Pending::Go, 'g') => Some(VimCommand::GoToLine(count)),
                (Pending::Delete, 'd') => Some(VimCommand::DeleteLine(count)),
                (Pending::Delete, 'w') => Some(VimCommand::DeleteWord(count)),
                (Pending::Delete, '$') => Some(VimCommand::DeleteToLineEnd),
                (Pending::Yank, 'y') => Some(VimCommand::Yank(count)),
                (Pending::Yank, 'i') => {
                    self.pending = Some(Pending::YankInner);
                    None
                }
                (Pending::YankInner, 'w') => Some(VimCommand::YankInnerWord),
                (Pending::Change, 'c') => Some(VimCommand::SubstituteLine),
                (Pending::Change, 'w') => Some(VimCommand::ChangeWord(count)),
                (Pending::Change, 'i') => {
                    self.pending = Some(Pending::ChangeInner);
                    None
                }
                (Pending::ChangeInner, 'w') => Some(VimCommand::ChangeInnerWord),
                (Pending::Indent, '>') => Some(VimCommand::Indent {
                    remove: false,
                    count,
                }),
                (Pending::Unindent, '<') => Some(VimCommand::Indent {
                    remove: true,
                    count,
                }),
                (Pending::Replace, replacement) => Some(VimCommand::ReplaceChar(replacement)),
                _ => None,
            };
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
            self.pending = Some(Pending::Go);
            return None;
        }
        let count = self.count.take().unwrap_or(1);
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
            'h' => VimCommand::MoveLeft(count),
            'j' => VimCommand::MoveDown(count),
            'k' => VimCommand::MoveUp(count),
            'l' => VimCommand::MoveRight(count),
            '0' => VimCommand::LineStart,
            '^' => VimCommand::FirstNonBlank,
            '$' => VimCommand::LineEnd,
            'w' => VimCommand::WordForward(count),
            'b' => VimCommand::WordBackward(count),
            'e' => VimCommand::WordEnd { count, big: false },
            'E' => VimCommand::WordEnd { count, big: true },
            'H' => VimCommand::ViewTop,
            'M' => VimCommand::ViewMiddle,
            'L' => VimCommand::ViewBottom,
            'x' => VimCommand::DeleteChar(count),
            'D' => VimCommand::DeleteToLineEnd,
            'C' => VimCommand::ChangeToLineEnd,
            'S' => VimCommand::SubstituteLine,
            'r' => {
                self.pending = Some(Pending::Replace);
                return None;
            }
            'J' => VimCommand::JoinLines(count),
            'o' => VimCommand::OpenBelow,
            'O' => VimCommand::OpenAbove,
            'p' => VimCommand::Paste {
                before: false,
                count,
            },
            'P' => VimCommand::Paste {
                before: true,
                count,
            },
            '/' => VimCommand::Search,
            'n' => VimCommand::SearchNext { reverse: false },
            'N' => VimCommand::SearchNext { reverse: true },
            'u' => VimCommand::Undo,
            'd' => {
                self.count = Some(count);
                self.pending = Some(Pending::Delete);
                return None;
            }
            'y' => {
                self.count = Some(count);
                self.pending = Some(Pending::Yank);
                return None;
            }
            'c' => {
                self.count = Some(count);
                self.pending = Some(Pending::Change);
                return None;
            }
            '>' => {
                self.count = Some(count);
                self.pending = Some(Pending::Indent);
                return None;
            }
            '<' => {
                self.count = Some(count);
                self.pending = Some(Pending::Unindent);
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

    pub fn enter_normal(&mut self) {
        self.mode = VimMode::Normal;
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
        assert!(!VimMode::Normal.presents_markdown());
        assert!(!VimMode::Visual.presents_markdown());
        assert!(VimMode::Insert.presents_markdown());
    }

    #[test]
    fn explicit_command_return_clears_pending_normal_state() {
        let mut state = VimState {
            mode: VimMode::Visual,
            pending: Some(Pending::Delete),
            count: Some(3),
        };

        state.enter_normal();

        assert_eq!(state.mode, VimMode::Normal);
        assert_eq!(state.pending, None);
        assert_eq!(state.count, None);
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
        assert_eq!(state.handle('h', false), Some(VimCommand::MoveLeft(1)));
        assert_eq!(state.handle('d', false), None);
        assert_eq!(state.handle('d', false), Some(VimCommand::DeleteLine(1)));
        assert_eq!(state.handle('y', false), None);
        assert_eq!(state.handle('y', false), Some(VimCommand::Yank(1)));
    }

    #[test]
    fn common_motion_edit_search_and_count_commands_parse() {
        let mut state = VimState {
            mode: VimMode::Normal,
            ..VimState::default()
        };
        assert_eq!(state.handle('3', false), None);
        assert_eq!(state.handle('j', false), Some(VimCommand::MoveDown(3)));
        assert_eq!(
            state.handle('E', false),
            Some(VimCommand::WordEnd {
                count: 1,
                big: true
            })
        );
        assert_eq!(state.handle('d', false), None);
        assert_eq!(state.handle('$', false), Some(VimCommand::DeleteToLineEnd));
        assert_eq!(state.handle('c', false), None);
        assert_eq!(state.handle('i', false), None);
        assert_eq!(state.handle('w', false), Some(VimCommand::ChangeInnerWord));
        assert_eq!(state.handle('>', false), None);
        assert_eq!(
            state.handle('>', false),
            Some(VimCommand::Indent {
                remove: false,
                count: 1
            })
        );
        assert_eq!(state.handle('/', false), Some(VimCommand::Search));
        assert_eq!(
            state.handle('N', false),
            Some(VimCommand::SearchNext { reverse: true })
        );

        for (key, expected) in [
            ('D', VimCommand::DeleteToLineEnd),
            ('C', VimCommand::ChangeToLineEnd),
            ('S', VimCommand::SubstituteLine),
            ('J', VimCommand::JoinLines(1)),
            (
                'P',
                VimCommand::Paste {
                    before: true,
                    count: 1,
                },
            ),
        ] {
            assert_eq!(state.handle(key, false), Some(expected));
        }
        assert_eq!(state.handle('r', false), None);
        assert_eq!(state.handle('Z', false), Some(VimCommand::ReplaceChar('Z')));
        assert_eq!(state.handle('y', false), None);
        assert_eq!(state.handle('i', false), None);
        assert_eq!(state.handle('w', false), Some(VimCommand::YankInnerWord));
        assert_eq!(state.handle('<', false), None);
        assert_eq!(
            state.handle('<', false),
            Some(VimCommand::Indent {
                remove: true,
                count: 1,
            })
        );
        assert_eq!(state.handle('c', false), None);
        assert_eq!(state.handle('c', false), Some(VimCommand::SubstituteLine));
    }

    #[test]
    fn counted_yank_and_paste_commands_preserve_their_counts() {
        let mut state = VimState {
            mode: VimMode::Normal,
            ..VimState::default()
        };
        assert_eq!(state.handle('3', false), None);
        assert_eq!(state.handle('y', false), None);
        assert_eq!(state.handle('y', false), Some(VimCommand::Yank(3)));
        assert_eq!(state.handle('4', false), None);
        assert_eq!(
            state.handle('p', false),
            Some(VimCommand::Paste {
                before: false,
                count: 4,
            })
        );
        assert_eq!(state.handle('2', false), None);
        assert_eq!(
            state.handle('P', false),
            Some(VimCommand::Paste {
                before: true,
                count: 2,
            })
        );
    }

    #[test]
    fn insert_mode_leaves_text_input_unhandled() {
        let mut state = VimState::default();
        assert_eq!(state.handle('j', false), None);
        assert_eq!(state.mode, VimMode::Insert);
    }

    #[test]
    fn only_distinctive_emacs_sequences_trigger_the_easter_egg() {
        let mut prefix = false;
        assert!(!distinctive_emacs_sequence(&mut prefix, 's', true, false));
        assert!(!distinctive_emacs_sequence(&mut prefix, 'x', true, false));
        assert!(prefix);
        assert!(distinctive_emacs_sequence(&mut prefix, 'f', true, false));
        assert!(!prefix);
        assert!(distinctive_emacs_sequence(&mut prefix, 'x', false, true));
        assert!(distinctive_emacs_sequence(&mut prefix, 'g', true, false));
        assert!(!distinctive_emacs_sequence(&mut prefix, 'a', true, false));
    }

    #[test]
    fn ex_commands_parse_bounded_write_and_quit_forms() {
        assert_eq!(
            parse_ex_command(":w"),
            Ok(ExCommand::Write {
                path: None,
                force: false
            })
        );
        assert_eq!(
            parse_ex_command(":w notes.md"),
            Ok(ExCommand::Write {
                path: Some("notes.md".into()),
                force: false
            })
        );
        assert_eq!(
            parse_ex_command("wq! notes.md"),
            Ok(ExCommand::WriteQuit {
                path: Some("notes.md".into()),
                force: true
            })
        );
        assert_eq!(parse_ex_command(":q!"), Ok(ExCommand::Quit { force: true }));
        assert_eq!(
            parse_ex_command(":o! testfile"),
            Ok(ExCommand::Open {
                path: Some("testfile".into()),
                force: true
            })
        );
        assert_eq!(
            parse_ex_command(":e"),
            Ok(ExCommand::Open {
                path: None,
                force: false
            })
        );
        assert_eq!(parse_ex_command(":tabnew"), Ok(ExCommand::NewTab));
        assert_eq!(
            parse_ex_command(":saveas! notes.md"),
            Ok(ExCommand::SaveAs {
                path: "notes.md".into(),
                force: true
            })
        );
        assert_eq!(
            parse_ex_command(":qa!"),
            Ok(ExCommand::QuitAll { force: true })
        );
        assert_eq!(
            parse_ex_command(":wqa!"),
            Ok(ExCommand::WriteQuitAll { force: true })
        );
        assert!(parse_ex_command(":new!").is_err());
        assert!(parse_ex_command(":help!").is_err());
        assert!(parse_ex_command(":set number").is_err());
    }

    #[test]
    fn document_opening_commands_enter_editing_while_other_ex_commands_do_not() {
        assert!(
            parse_ex_command(":o README.md")
                .unwrap()
                .opens_document_for_editing()
        );
        assert!(
            parse_ex_command(":new")
                .unwrap()
                .opens_document_for_editing()
        );
        assert!(!parse_ex_command(":w").unwrap().opens_document_for_editing());
        assert!(
            !parse_ex_command(":help")
                .unwrap()
                .opens_document_for_editing()
        );
    }
}
