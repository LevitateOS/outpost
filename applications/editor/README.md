# Outpost Editor

Outpost Editor is a native GTK 4, Markdown-first editor. The saved file is
always ordinary Markdown source. Live Rendering hides completed delimiters and
styles their content only after the caret leaves that span. An active block,
including a heading or list item, stays entirely raw until the caret leaves its
line. The window menu can show the complete raw document at any time.

## Current interaction

- `Ctrl+N` or `Ctrl+T`: new tab
- `Ctrl+O`: open a Markdown or text file
- `Ctrl+S`: save
- `Ctrl+Shift+S`: save as
- `Ctrl+F`: find text
- `Ctrl+Z`, `Ctrl+Shift+Z`, `Ctrl+Y`: undo and redo
- `Tab`, `Shift+Tab`: indent and unindent using the visible indentation policy
- `Enter`: retain ordinary indentation; add one configured indentation level
  after an opening `{`; continue bullets, tasks, and numbered lists; an empty
  list item exits the list
- Typing `}` on an otherwise blank indented line removes one configured
  indentation level before inserting the brace
- `(`, `[`, `"`, and `'` insert a matching single-line closer when appropriate;
  typing an existing closer steps over it, and `Ctrl+E` jumps to the line end
- Typing a third opening backtick inserts a matching three-backtick fence;
  optional language text can be entered before pressing Enter, which expands
  the pair into a multiline code block with the caret inside
- `Escape`: enter Command mode
- Command mode: `h/j/k/l`, `0`, `$`, `w`, `b`, `gg`, `G`, `{number}G`, `i`,
  `a`, `I`, `A`, `o`, `O`, `x`, `dd`, `yy`, `p`, `u`, and `Ctrl+R`
- Command-line actions: `:w`, `:w filename`, `:wq`, `:q`, `:q!`, and `:help`
- `v`: enter Vim Visual mode; movement commands extend the selection
- A primary mouse click places the caret normally and returns to Insert mode,
  so pointer use never requires knowledge of Vim commands

The left side of the native title bar contains one compact Menu dropdown for
document actions, Live Rendering, and indentation settings. When multiple
documents are open, filename tabs appear immediately beside it; the tab strip
remains hidden for one document. The centered window title stays simply
`Editor` rather than duplicating the active filename.

Insert mode has no bottom bar. Command mode shows one vi-style line beginning
with `:`, followed by command text or concise help, and clickable Insert, Save,
Open, Help, and Quit actions on the right. Help lists the complete supported
subset. A relative
`:w filename` saves beside an opened document or in the user's home directory
for an untitled document. Vim behavior is intentionally bounded; Outpost Editor
remains an ordinary graphical editor rather than a full Vim implementation.

Open and Save As use an in-process GTK chooser rather than depending on a
desktop portal. The chooser starts beside the active document, or in the user's
home for an untitled document; Save As initially suggests `Untitled.md`.

## Build and verify

```sh
cargo test --manifest-path applications/editor/Cargo.toml --locked
cargo clippy --manifest-path applications/editor/Cargo.toml --locked \
    --all-targets -- -D warnings
cargo run --manifest-path applications/editor/Cargo.toml --locked
```

Gate verification is available through `make editor-check`.

## Format boundary

Markdown is the only format implemented in Gate 5.1 and is explicitly detected
as the default for new, recognized, and unknown filenames. Completed fenced
blocks use a continuous paragraph background and monospace presentation rather
than inline-code fragments. The authoritative document model and derived
presentation are separated so a later approved gate can add another plain-text
format without creating another editor architecture.
