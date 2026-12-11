# Outpost Editor

Outpost Editor is a native GTK 4, Markdown-first editor. The saved file is
always ordinary Markdown source. Live Rendering hides completed delimiters and
styles their content only after the caret leaves that span. An active block,
including a heading or list item, stays entirely raw until the caret leaves its
line. The window menu can show the complete raw document at any time.

## Current interaction

- `Ctrl+N` or `Ctrl+T`: new tab
- `Ctrl+O`: open a Markdown or text file
  (an active empty Untitled tab is replaced instead of leaving a spare tab)
- `Ctrl+S`: save
- `Ctrl+Shift+S`: save as
- `Ctrl+F`: find text
- `Ctrl+Z`, `Ctrl+Shift+Z`, `Ctrl+Y`: undo and redo
- `Tab`, `Shift+Tab`: indent and unindent using the visible indentation policy
  (on a bullet, task, or numbered item this creates or removes a positively
  indented nested level; numbered children use hierarchical markers such as
  `1.1.`, `1.2.`, and `1.1.1.`)
- Rendered lists retain the source indentation exactly and use distinct bullet,
  number, and task-marker treatments; source markers reappear unchanged whenever
  the caret enters the list item
- `Enter`: retain ordinary indentation; add one configured indentation level
  after an opening `{`; continue bullets, tasks, numbered lists, and their
  nested levels; numbered siblings are normalized after insertion, deletion,
  or nesting so gaps close automatically; an empty list item exits the list
- Typing `}` on an otherwise blank indented line removes one configured
  indentation level before inserting the brace
- `(`, `[`, `"`, and `'` insert a matching single-line closer when appropriate;
  typing an existing closer steps over it, and `Ctrl+E` jumps to the line end
- Typing a third opening backtick at the start of a line immediately creates a
  blank code line and matching three-backtick closing fence while leaving the
  caret after the opening fence for an optional language hint; Enter then moves
  into the code body, whose syntax coloring follows that hint. When the caret
  leaves the fence, even an empty body remains a visible one-line code surface
  and any hint appears as a small raised label at its top
- `Escape`: enter Command mode and reveal the complete unstyled Markdown source;
  returning to Insert mode restores the document's Live Rendering preference
- Command mode includes counted movement, `h/j/k/l`, `w/b/e/E`, `0/^/$`,
  `H/M/L`, `gg`, `G`, `{number}G`, `i/a/I/A/o/O`, `x`, `dd/dw/d$/D`,
  `cc/cw/ciw/C/S`, `r`, `J`, `yy/yiw`, `p/P`, `>>/<<`, `/`, `n/N`, `u`,
  and `Ctrl+R`
- Command-line actions include `:o`/`:e`, `:new`, `:tabnew`, `:w`,
  `:saveas`, `:wq`, `:q`/`:q!`, `:qa`/`:qa!`, `:wqa`, and `:help`
- `v`: enter Vim Visual mode; movement commands extend the selection
- A primary mouse click places the caret normally and returns to Insert mode,
  so pointer use never requires knowledge of Vim commands

The left side of the native title bar presents Menu as the first flat title
tab, followed immediately by filename tabs even when only one document is
open. Menu and document tabs share the same baseline, hover treatment, and
active underline rather than using raised button chrome. Menu contains document
actions, mode selection, Live Rendering, and indentation settings. Its first
row reports the active rendering, such as `Automatic · Markdown`, and opens a
nested Mode menu containing Automatic, Document (Markdown), Code, Config, and
DSL. Automatic checks the filename first, then conservatively examines the
content; Markdown fences and document markers take precedence over code found
inside them, and a manual choice overrides detection only for that tab. The
menu popovers use flat edges without a pointer artifact. The centered window title
is `Outpost Editor` and does not duplicate the active filename; the application
launcher remains the concise `Editor`.

Insert mode has no bottom bar. Command mode shows one vi-style line beginning
with `:`, followed by command text or concise help, and clickable Insert, Save,
Open, Help, and Quit actions on the right. Help lists the complete supported
subset. A relative
`:w filename` saves beside an opened document or in the user's home directory
for an untitled document. Vim behavior is intentionally bounded; Outpost Editor
remains an ordinary graphical editor rather than a full Vim implementation.

Open and Save As use an in-process GTK chooser rather than depending on a
desktop portal. The chooser starts beside the active document, or in the user's
home for an untitled document; Save As initially suggests `Untitled.md`. Open
always displays extensionless and unknown file types.

Distinctive Emacs sequences (`Ctrl+X Ctrl+F`, `Ctrl+X Ctrl+S`,
`Ctrl+X Ctrl+C`, `Alt+X`, and `Ctrl+G`) reveal a rotating, harmless joke.
Ordinary editor shortcuts such as `Ctrl+A`, `Ctrl+E`, `Ctrl+S`, and `Ctrl+W`
retain their normal behavior.

## Build and verify

```sh
cargo test --manifest-path applications/editor/Cargo.toml --locked
cargo clippy --manifest-path applications/editor/Cargo.toml --locked \
    --all-targets -- -D warnings
cargo run --manifest-path applications/editor/Cargo.toml --locked
```

Gate verification is available through `make editor-check`.

## Mode boundary

Document mode provides the Markdown-first inline presentation. Code mode keeps
the complete source visible and applies syntax coloring. Config mode covers
structured configuration such as JSON, YAML, TOML, and INI; DSL mode is
reserved for domain languages such as SQL, GraphQL, Makefiles, and Dockerfiles.
Automatic mode chooses from the filename before examining content, while
unknown or empty input defaults to Document mode. Markdown fences are explicit
Document evidence, so their contents never turn an extensionless document into
a Code document. Completed fenced
blocks use a quiet, document-aligned continuous background with neutral
monospace text rather than inline-code fragments or a bright full-width slab.
Code inside a fence is syntax-colored immediately, including while its source
and fence markers are visible. A fence language hint such as `rust`, `python`,
or `javascript` takes priority; unlabeled and incomplete fences use conservative
content detection and then generic code coloring. Recognized source filenames
and confidently detected untitled code use the same live syntax engine across
keywords, types, strings, comments, numbers, constants, and functions. The
engine is native, dependency-free, and preserves Unicode character offsets and
the exact source bytes.

The authoritative document model and derived
presentation are separated so a later approved gate can add another plain-text
format without creating another editor architecture.
