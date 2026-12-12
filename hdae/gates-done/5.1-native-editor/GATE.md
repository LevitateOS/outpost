# Native editor

## Source
Direct project-owner request on 2026-12-10.

## Goal
Deliver an Outpost-native, Markdown-first text editor that keeps plain-text
source authoritative while rendering completed Markdown inline, reveals the
literal source when the user clicks into formatted content, and supports
multiple document tabs, configurable indentation, automatic list continuation,
and practical Vim-style editing.

## Approved scope
- Add the editor under `applications/editor/` in the Outpost repository.
- Use native GTK 4 and the shared Outpost visual tokens; do not introduce a
  browser, WebView, second desktop rendering path, or upstream patch.
- Keep the saved document as ordinary Markdown. Live rendering is enabled by
  default, can be disabled from the window menu, and never rewrites
  Markdown syntax merely to display formatting.
- Render completed Markdown inline. Clicking or placing the caret inside a
  rendered span reveals its literal source delimiters until editing leaves that
  span.
- Support multiple document tabs in the first gate.
- Provide new, open, save, save-as, dirty-state protection, undo/redo, and
  search workflows.
- Provide automatic indentation, tabs-versus-spaces selection, configurable
  indentation width, selection indent/unindent, unordered and ordered list
  continuation, nested list indentation, and empty-item termination.
- Provide visible Insert, Normal, and Visual Vim modes with a bounded,
  documented set of navigation and editing commands while retaining ordinary
  GTK shortcuts.
- Keep the document/rendering boundary format-extensible. Provide per-tab
  Automatic, Document, Code, Config, and DSL modes: Document owns Markdown
  presentation; Code owns ordinary source; Config covers JSON, YAML, TOML, and
  INI-like structures; DSL covers domain languages such as SQL, GraphQL,
  Makefiles, and Dockerfiles. Automatic detection uses filename before content,
  and unknown input defaults to Document. Syntax coloring remains derived
  presentation, not a second rich-document format.
- Color code as soon as the editor recognizes code: use fenced-language hints
  first, filename extensions for source documents, and conservative content
  detection for unlabeled fences and untitled code.
- Extend Document mode with source-authoritative GitHub-flavored Markdown
  tables and image references. Completed table rows receive derived native
  presentation while the active row remains literal source; Enter and Tab keep
  table editing structurally continuous. Image syntax presents its alt text and
  target clearly without fetching remote content or mutating the source.
- Add deterministic model tests, native build checks, and a runnable Rocky
  Linux QEMU demonstration.

## Non-goals
- Terminal or game implementation.
- Rich-text file formats, HTML editing, collaborative editing, plugins, an IDE,
  or a full Vim clone.
- Changing compositor, Workspace isolation, agent-policy, or Gate 6 behavior.
- Automatically closing, merging, pushing, publishing, or releasing the gate.

## Completed work
- [x] Confirm the live-inline Markdown interaction and raw-source invariant.
- [x] Confirm multiple document tabs in the first gate.
- [x] Confirm automatic indentation, tabs/spaces, width, and list continuation.
- [x] Confirm a dedicated branch and worktree isolated from active Gate 6 work.
- [x] Implement and test the document, Markdown span, indentation, list,
  settings, atomic-storage, and Vim-mode models.
- [x] Implement the native GTK 4 editor, multiple tabs, Live Rendering toggle,
  raw-source reveal, file workflows, search, indentation controls, persisted
  preferences, Vim mode indicator, and dirty-state protection.
- [x] Add the application metadata, isolated build/test entry point, Outpost
  Applications entry, launcher command, and QEMU build/install path.
- [x] Apply the shared Outpost semantic colors, native GTK widget semantics,
  keyboard focus behavior, visible mode/status state, and control tooltips.
- [x] Build and launch the optimized native editor locally.
- [x] Integrate the editor onto the current Gate 6 branch, retain its Workspace
  isolation launch path, and replace GNOME Text Editor in the supervisor.
- [x] Replace the editor toolbar with one compact window-menu control and hide
  the document tab strip unless more than one document is open.
- [x] Keep the complete active Markdown block in literal source form until the
  caret leaves that heading, quote, list item, or fenced block.
- [x] Place the compact menu on the right of the native title bar, add bounded
  Vim write/quit commands with contextual tips, and indent after an opening
  code brace using the configured indentation policy.
- [x] Present Vim Normal behavior as user-facing Command mode, add the common
  `i`, `a`, `I`, `A`, `o`, and `O` insertion paths, return mouse users to
  Insert mode automatically, and hide the assistance bar during Insert mode.
- [x] Resolve relative command-save names against the document directory or
  user home, add Open and Help to the Command bar, and support `gg`, `G`, and
  counted line jumps such as `42G`.
- [x] Treat a trailing Ex-command `!` as a force modifier for write,
  write-and-quit, open/edit, save-as, quit, quit-all, and write-all-and-quit;
  preserve force-aware path completion and reject bangs on commands with
  nothing to force.
- [x] Replace the hamburger with a left-side File dropdown, persist the active
  filename or Untitled state in the centered title, unify Command mode into one
  `:` line with right-side actions, dedent closing braces, and add bounded
  single-line delimiter pairing with `Ctrl+E` line-end navigation.
- [x] Replace the portal-dependent Open and Save As chooser with an in-process
  GTK chooser that starts in the document directory or user home.
- [x] Pair opening backtick fences, expand them around the caret on Enter,
  render completed fenced content as one paragraph-level code block, and make
  Markdown format detection explicit as the default for every filename.
- [x] Use the concise Editor name in both desktop metadata and the Outpost
  Applications catalog, keep the window title fixed, and place filename tabs
  beside a refined Menu dropdown in the native title bar.
- [x] Keep the single filename tab visible, expose every file in Open, expand
  the approved practical Vim command set, add the distinctive-sequence Emacs
  Easter egg, and expand a third opening backtick immediately into a fenced
  block with a matching closer.
- [x] Present Menu and every document as one flat title-tab family, and refine
  completed fenced blocks into a quiet document-aligned code surface.
- [x] Add automatic, Unicode-safe syntax coloring for hinted, detected, generic,
  incomplete, and actively edited fenced code plus recognized source documents.
- [x] Use `Outpost Editor` for the centered window title while retaining
  `Editor` as the concise application-launcher name.
- [x] Refine bullet, task, and numbered-list presentation with source-driven
  indentation, accented markers, and compact vertical rhythm; make Tab and
  Shift+Tab nest or unnest the entire active list item and preserve nested
  continuation on Enter.
- [x] Renumber later ordered-list siblings when Enter inserts a new item,
  without changing nested child numbering or a separate following list.
- [x] Remove paragraph-margin overrides that reversed source indentation, close
  ordered-list numbering gaps after deletion, and give nested ordered sublists
  hierarchical markers such as `1.1.`, `1.2.`, and `1.1.1.`.
- [x] Reuse the active empty Untitled tab when opening a file, while preserving
  named empty documents and untitled tabs that contain text.
- [x] Keep the caret after a newly completed opening fence so the user can type
  a language hint; Enter then moves into the prebuilt body and syntax coloring
  follows the hint.
- [x] Keep completed empty fences visible as a padded one-line code surface and
  present any opening-fence hint as a small raised label above the body.
- [x] Make Command and Visual modes reveal the complete unstyled source while
  preserving the document's Live Rendering preference for Insert mode.
- [x] Add per-tab Automatic, Document, Code, Config, and DSL modes to Menu,
  using filename-first and conservative content detection with Document as the
  default.
- [x] Treat Markdown fences as Document evidence before inspecting their code,
  present the active rendering in a top-level Mode row, move choices into a
  nested submenu, and remove popover pointer artifacts.
- [x] Tighten the Command-line `:` spacing and add inline, popup, and Tab
  completion for supported commands and visible filesystem paths.
- [x] Keep path completion quiet until a filename prefix is typed, hide dotfiles
  unless explicitly requested, cap suggestions, and avoid a full-width popup.
- [x] Give every supported Ex command shell-style Tab completion: advance only
  to the longest shared command or path prefix first, then reveal ambiguous
  capped choices in a selectable popup above the Command line on the next Tab.
- [x] Flatten menu actions into quiet rows with hover-only emphasis, preserve
  native toggle and numeric-control semantics, and add a compact new-tab `+`
  between Menu and the first filename tab.
- [x] Replace the floating primary menu with a temporary full-width command
  shelf grouped into Document, Rendering, and Editing, and label its title-bar
  trigger `Editor` with a directional open-state arrow.
- [x] Replace the rejected compact utility strip with the project-owner-selected
  balanced shelf: equal Document, Rendering, and Editing columns, visible
  native switches, quiet separators, and a dedicated working-directory footer.
- [x] Refine the balanced shelf for dense, elegant use: smaller typography and
  controls, tighter vertical rhythm, aligned values, restrained hover surfaces,
  and a new-tab control allocated directly beside the first document tab.
- [x] Replace silent dirty-tab close refusal and the unstyled quit message with
  one shared Outpost unsaved-work alert offering Back, Discard, and Save actions
  for both tab and window close, including Save As for untitled documents.
- [x] Anchor explicit Command completion choices to the lower-left command
  entry and restyle Command actions as transparent text with hover-only glow.
- [x] Keep the Command entry focused while explicit completion choices are
  visible, without preventing pointer selection of a suggested path.
- [x] Restore Command-entry focus without selecting its contents, so typing
  after explicit completion choices extends the existing command.
- [x] Replace the split open/save bases with one immutable startup working
  directory for every relative path, launch the editor from home through the
  Applications menu, and show the full absolute startup directory beneath the
  fixed window title.
- [x] Present Live Rendering and Auto-indent as native switches, separate
  spaces/tabs into an explicit indentation selector with a numeric size and
  visual tab stop, use a block overwrite cursor for raw Command/Visual modes,
  and make counted Vim yanks, cuts, and pastes share an internal register plus
  the Outpost clipboard.
- [x] Preserve complete rendering whenever the caret occupies absolute
  top-left offset zero, and add a persisted per-tab Line wrapping switch to
  Menu.
- [x] Enter Insert mode with live presentation when `:o`, `:e`, `:new`, or
  `:tabnew` opens an editable document, while preserving Command mode after
  non-opening Ex commands such as `:w`.
- [x] Forward wheel and trackpad scrolling from clickable rendered-table
  overlays to the document scroller without weakening whole-table click-to-edit.
- [x] Keep the insertion caret inside the visible viewport after Enter and
  subsequent movement, with a persistent one-line-equivalent space below the
  final document line.
- [x] Restyle rendered unordered-list markers as compact dot-like bullets while
  preserving the exact Markdown marker in source and raw modes.
- [x] Remove the visible centered title from the single-row window bar, move
  the absolute startup directory into Menu, constrain filename tabs to a
  horizontally scrollable viewport, and reveal a tab chooser only on overflow
  while keeping native window controls permanently reserved at the right edge.
- [x] Apply the project-owner-selected Document ledge treatment: quiet inactive
  filenames, one shallow raised active-document surface, and an active-only
  amber status dot without turning the title bar into browser-style tab boxes.
- [x] Capture distinctive Emacs chords before GTK text handling, retain the
  `Ctrl+X` prefix for its second chord, and rotate the humorous intervention
  messages without intercepting unrelated single-key shortcuts.
- [x] Give the pending `Ctrl+X` prefix immediate visible feedback in the status
  bar, then clear that hint when the chord completes or is abandoned.
- [x] Ellipsize filename tabs in the middle after 15 characters while exposing
  the full current filename in a hover tooltip and the overflow tab chooser.
- [x] Increase rendered unordered-list markers from half-size to 65 percent and
  recenter their baseline while preserving the literal source marker.
- [x] Parse and present GFM table headers, delimiters, alignment markers, and
  body rows while preserving exact source and active-row editing.
- [x] Render completed table structure as aligned native columns with subdued
  separators and a hidden delimiter row, while keeping the active row literal.
- [x] Keep the table raw through its final pipe and next row-start line, and
  make every part of the rendered native grid return to source editing.
- [x] Replace the generic monochrome editor icon with one dedicated full-color
  icon shared by the rail, Applications catalog, and desktop launcher.
- [x] Continue table rows with the established column count and support
  cell-wise Tab and Shift+Tab navigation.
- [x] Parse and present Markdown images with explicit local/remote fallback
  behavior and no implicit network access.
- [x] Add Setext headings, thematic breaks, nested block-quote markers, and
  web/email autolinks through the same source-authoritative presentation model.
- [x] On application quit, close every saved or unchanged tab, retain every
  modified tab, and present one modal alert listing the unsaved documents.
- [x] Keep Code, Config, and DSL documents in the same monospace font across
  Insert, Command, and Visual modes while raw modes suppress syntax coloring.
- [x] Return every completed Ex command to Command mode without implicitly
  entering Insert mode, including writes, opens, new tabs, and failed commands.
- [x] Match Vim linewise register and paste behavior: `dd` stores only the
  deleted line content, and repeated `p` keeps the cursor on each pasted line
  without accumulating blank lines.
- [x] Wrap Document-mode prose to a stable reading column, dynamically
  reflowing visual lines after insertions and deletions without changing the
  authoritative Markdown source.
- [x] Let the persisted Document wrap target use the available Window width or
  a measured 80-, 100-, or 120-column reading width, defaulting to Window.
- [x] Consolidate wrapping into one always-on choice: Soft wraps visually to
  the Window, while Hard 80/100/120 inserts source newlines and continuously
  reflows ordinary prose without rewriting Markdown structures.
- [x] Persist independent Document, Code, Config, and DSL preference profiles
  for indentation, tab width, auto-indent, and wrapping; Automatic mode follows
  its detected profile. Document wrapping breaks on whitespace, while Code,
  Config, and DSL wrap at character boundaries.
- [x] Scale the command-shelf pill switches to the compact settings density
  without changing switches elsewhere in Outpost.
- [x] Remove the rendered code-block surface while the caret is anywhere in a
  fenced block, while retaining derived syntax coloring and restoring the
  surface after the caret leaves the complete fence.
- [x] Inset rendered bullet, numbered, and task lists from the normal document
  margin and derive an additional visual step from each nested item's literal
  source indentation.
- [x] Reveal an entire contiguous list as raw Markdown while the caret is in any
  parent or nested item, then restore presentation after a blank-line or
  ordinary-paragraph boundary is crossed.
- [x] Defer caret-triggered presentation updates until GTK's next idle cycle so
  clicking into or out of layout-changing Markdown cannot invalidate the text
  layout during pointer-position calculation.
- [x] Keep hidden Markdown marker bytes addressable in GTK's line layout by
  replacing the `invisible` text property with a transparent, collapsed,
  highest-priority marker tag.
- [x] Defer actual local-image bitmap previews to Gate 5.2 so this accepted
  editor checkpoint retains safe source-preserving image references without
  expanding its completed scope.

## Remaining work
None. The project owner accepted the runnable Rocky editor on 2026-12-12 and
authorized its inclusion in the current pull request.

## Acceptance criteria
- A document containing `**foobar** ` retains those exact source bytes while
  displaying `foobar` in bold after the trailing space moves the caret outside
  the completed span.
- A heading such as `## header` remains completely literal and unstyled while
  the caret is on that line; it renders only after Enter or navigation moves
  the caret to another line. Nested inline markup follows the same block rule.
- Clicking or moving the caret into rendered content reveals its Markdown
  delimiters; leaving the span renders it again without changing source text.
- A non-empty document renders completely whenever the caret occupies absolute
  top-left offset zero. That one position is a persistent safe rendered space;
  every other caret position uses normal source reveal, and returning to offset
  zero renders the first line again.
- Turning Live Rendering off reveals the complete raw source; turning it on
  renders every complete supported construct while preserving source text.
- Entering Command or Visual mode temporarily reveals the same complete raw
  source without changing the Live Rendering toggle. Returning to Insert mode
  restores presentation only when that saved preference is enabled. The text
  cursor changes from the Insert caret to a block overwrite cursor while raw
  Command or Visual mode is active.
- Running an Ex command from Command mode leaves the active document in Command
  mode after the command completes. Commands such as `:w`, failed commands,
  file opens, and new tabs never enter Insert mode implicitly; only an explicit
  Insert action or Vim insert command does so.
- Markdown headings, emphasis, strong emphasis, strikethrough, inline code,
  links, unordered and ordered lists, task lists, block quotes, and fenced code
  have deterministic inline presentation and raw-source editing behavior.
- A valid GFM table requires a header row followed by a matching delimiter row.
  Completed headers and body rows form a bordered native grid with shared
  column sizing, structural delimiter rows collapse from presentation, and
  clicking anywhere on the grid reveals the complete literal Markdown table.
  The raw edit region includes the final pipe and one following blank or
  pipe-led line for starting a new row, but does not capture a following prose
  paragraph. Escaped and code-span pipes do not create extra columns. Enter at
  the end of a table row inserts a row with the same column count, while Enter
  after a new header creates its delimiter and first body row. Tab and
  Shift+Tab move between cells, and forward Tab from the final body cell creates
  the next row without changing unrelated pipe-containing prose.
- Markdown image syntax preserves its exact source. Completed images present
  the alt text and target as a distinct native image reference; active images,
  missing local files, unsupported targets, and remote URLs remain safely
  editable and never trigger an implicit network request.
- Setext headings, thematic breaks, repeated block-quote markers, and web or
  email autolinks receive the same derived presentation and active-source
  reveal behavior as their existing ATX-heading, quote, and link counterparts.
- Rendered unordered lists use compact dot-like bullet markers at every nesting
  level rather than enlarged star-shaped asterisks; raw source continues to
  show and save the original `*`, `-`, or `+` marker unchanged.
- The third opening backtick at the start of a line immediately creates a blank
  code line and matching closing fence, preserves indentation, and leaves the
  caret after the opening fence for an optional language hint. Enter moves into
  the prebuilt body without adding an extra line, syntax coloring follows a
  recognized hint, and a genuine closing fence is not paired again. Completed
  fenced content renders with a quiet, document-aligned continuous monospace
  paragraph background and neutral text while both marker lines remain
  reconstructible source. An empty fence retains one visible code line, and a
  non-empty fence hint remains visible as a compact raised label at its top.
- New documents, recognized Markdown names, and unknown filename extensions all
  resolve to Document mode. Recognized source, configuration, and DSL names
  resolve to Code, Config, and DSL respectively; conservative content detection
  applies only when the filename does not decide. Markdown fences and document
  markers take precedence over code signatures inside them. A manual Menu
  selection overrides Automatic independently for each tab.
- Fenced code is syntax-colored while it is being typed without hiding or
  rewriting source. A fence language hint wins; an unlabeled fence uses
  conservative content detection and falls back to generic code coloring.
- Recognized source filenames and confidently detected untitled source are
  syntax-colored as code documents. Keywords, types, strings, comments,
  numbers, and constants use deterministic shared tags with Unicode-safe
  character offsets; ordinary Markdown outside fences is not misclassified.
  Code, Config, and DSL documents retain one monospace font when switching
  between Insert, Command, and Visual modes; interaction mode changes only
  derived coloring and cursor behavior, never document typography.
- Multiple tabs independently retain text, path, dirty state, cursor state, and
  rendering state. The filename tab remains visible for one document and every
  additional tab appears beside it. Closing dirty tabs or the window cannot
  silently lose work. A normal application quit closes all saved and unchanged
  tabs, keeps only modified tabs open, and presents one modal alert naming the
  remaining unsaved documents. Dirty tab and window close use the shared Outpost
  alert surface and offer Back to Editor, explicit destructive discard, and a
  preferred Save or Save All action. Saving an untitled document opens Save As;
  closing continues only after every requested save succeeds. A forced quit
  remains the explicit discard path.
- The main window has no editor toolbar or exposed document-action buttons. One
  `Editor` control on the left side of the native window bar reveals a balanced
  full-width shelf containing Document, Rendering, and Editing columns.
  The first row shows only the effective renderer, such as `Markdown`, and
  opens a nested Mode submenu offering Automatic, Document (Markdown), Code,
  Config, and DSL. Automatic remains selectable without cluttering the summary.
  The nested Mode popover displays no pointer artifact or rounded chrome. The
  visible window bar omits a redundant centered title; the system window title
  remains `Outpost Editor`, the full absolute startup directory appears inside
  shelf's quiet footer, and the application launcher remains `Editor`.
  Filenames and modified state belong only to the always-visible tabs beside
  Menu. A compact `+` between Menu and the first filename tab creates a new
  document without opening the shelf. Editor and document tabs share one flat
  baseline and hover treatment. The active document uses a shallow ledge and a
  small round amber status dot rather than a heavy underline or expanding bar.
  The tab viewport shrinks and scrolls horizontally as tabs accumulate, shows
  a chooser only when its content overflows, and never displaces the reserved
  native minimize, maximize, or close controls.
  Inside the shelf, document actions are borderless rows with hover-only
  emphasis; headings, toggles, and indentation controls retain distinct native
  semantics instead of all appearing as boxed buttons. Live Rendering and
  Auto-indent use compact native switches. Wrapping is always enabled through
  one persisted Soft Window or Hard 80/100/120 choice per effective mode.
  Document wrapping prefers whitespace, while Code, Config, and DSL wrap at
  character boundaries. `Indent with` selects Spaces or Tabs, while `Indent
  size` controls both spaces per level and the visual tab stop. Shelf typography
  and controls remain compact enough to preserve clear column rhythm at the
  default window width. The new-tab `+`
  and tab viewport share one allocation container so no artificial gap opens
  before the first document tab.
- Open, save, save-as, undo, redo, and search operate on the active tab and
  report failures without corrupting the document.
- Open and Save As do not depend on a desktop portal. Their in-process chooser
  starts in the immutable startup working directory, shows every file including
  extensionless and unknown names, suggests `Untitled.md` for a new save, and
  closes cleanly on cancel.
- Opening a file replaces the active tab only when that tab is both untitled
  and empty; otherwise the opened document receives a new tab.
- Tabs/spaces and indentation width are visible settings. Enter, Tab, and
  Shift+Tab preserve indentation, continue or terminate lists correctly, and
  increment ordered-list markers deterministically. Inserting an ordered item
  renumbers later siblings at the same level while preserving nested children
  and separate lists. Deleting an item closes numbering gaps, list presentation
  derives depth-aware margins from literal source indentation without rewriting
  it, and Tab creates hierarchical ordered children such as `1.1.` and
  `1.1.1.`. Enter after a line ending in `{` adds one configured indentation
  level.
- Typing `}` on an otherwise blank indented line removes one configured level
  before inserting the brace. Single-line `()`, `[]`, `""`, and `''` pairs are
  inserted contextually, existing closers are stepped over, apostrophes in a
  word remain ordinary text, and `Ctrl+E` moves to the line end.
- Insert, underlying Normal, and Visual behavior has deterministic state and the
  documented core navigation/editing commands do not block ordinary non-Vim
  editing. User-facing Command mode exposes `:w`, `:w filename`, `:wq`, `:q`,
  `:q!`, and `:help`, including filename and unsaved-change guidance; Insert
  mode is communicated by the absence of the Command assistance bar.
- The UI calls Vim Normal behavior `COMMAND`. Its bottom assistance bar provides
  clickable Insert, Save, Open, and Help actions and common command tips; the
  bar is absent in Insert mode. Help shows the complete supported Vim subset. A
  primary click in the document places the caret normally and returns to Insert
  mode without requiring Vim knowledge.
- The Command interface is one bottom line beginning with `:`. Command input
  sits directly beside it and replaces its concise hint in place. Supported
  commands and filesystem paths complete inline and in a suggestion popup while
  typing; Tab accepts the longest unambiguous prefix. Path suggestions remain
  hidden for a blank name or immediately after a directory separator, expose
  dotfiles only after a leading `.`, and show at most eight compact results.
  Pressing Tab advances only to the next unambiguous command, shared filename
  prefix, or directory boundary. A second Tab at an ambiguous stopping point
  reveals the capped choices in a selectable popup above the input. This same
  behavior applies to command names and every supported Ex command that accepts
  a filesystem argument (`:e`, `:o`, `:saveas`, `:w`, `:wq`, and `:x`).
  The choice popover is anchored above the left edge of the command entry, not
  centered over the document. It is non-modal, and neither it nor its
  pointer-selectable rows enters the keyboard focus chain. Typing continues in
  the command entry while choices are visible, without selecting or replacing
  the existing command text. Pointer-selecting a completion preserves the same
  collapsed caret behavior. Insert, Save, Open, Help, and Quit remain on the
  right as transparent text controls with a restrained surface, underline, and
  text glow only on hover; Insert mode continues to hide the entire line.
- The editor captures one immutable startup working directory. Shell launches
  retain their actual current directory, while the Applications menu launches
  the editor with the user's full home directory as its current directory.
  Relative paths and completion for every file-taking Ex command (`:e`, `:o`,
  `:saveas`, `:w`, `:wq`, and `:x`) resolve from that captured directory even
  after another document opens; absolute paths remain unchanged. Saving an
  already named document without a new path still writes that document.
- `gg`, `G`, and `{number}G` jump to the first, last, or requested document line
  and keep the resulting caret visible.
- The approved practical Vim subset includes counted `h/j/k/l`, `w/b/e/E`,
  `0/^/$`, `H/M/L`, `gg/G`, `D/C/S/r/J`, `dd/dw/d$`, `cc/cw/ciw`, `yy/yiw`,
  `p/P`, `>>/<<`, `/` and `n/N`, plus `:o`/`:e`, `:new`, `:tabnew`, `:saveas`,
  `:qa`/`:qa!`, and `:wqa`; `:help` documents the complete supported set.
  Counts apply to line yanks and pastes (`3yy`, `4p`, `2P`). Yanks copy to the
  internal Vim register and Outpost clipboard; delete and change operations cut
  to both, so subsequent Vim paste is deterministic and other applications can
  consume the same clipboard text.
- Only distinctive Emacs sequences (`Ctrl+X Ctrl+F`, `Ctrl+X Ctrl+S`,
  `Ctrl+X Ctrl+C`, `Alt+X`, and `Ctrl+G`) rotate through the humorous
  intervention messages. Ordinary editor chords including Ctrl+A, Ctrl+E,
  Ctrl+S, and Ctrl+W retain their normal behavior.
- The editor is a normal unprivileged GTK 4 Wayland client and receives no
  compositor, shell, cross-Workspace, or ambient privileged authority.
- Local tests and strict Clippy pass; the optimized AArch64 build and runnable
  Rocky QEMU editor complete without regressing the accepted core checks.

## Verification plan
- `cargo test --manifest-path applications/editor/Cargo.toml --locked` -> all
  document, Markdown, indentation, list, tab, and Vim-model tests pass.
- `cargo clippy --manifest-path applications/editor/Cargo.toml --locked
  --all-targets -- -D warnings` -> no warnings.
- `cargo fmt --manifest-path applications/editor/Cargo.toml -- --check` -> no
  formatting differences.
- `./tests/check-editor.sh` -> source audit, dependency audit, tests, strict
  Clippy, and release build pass.
- Syntax model tests -> language hint, filename, and content detection plus
  representative token classes and Unicode offsets pass without adding a
  parser or browser dependency.
- Markdown table and image model tests -> valid and malformed tables, alignment
  delimiters, escaped/code-span pipes, Unicode offsets, row continuation,
  cell navigation, and local/remote image references preserve source exactly.
- Rocky AArch64 editor build and deterministic model suite -> pass with locked
  dependencies.
- Runnable Rocky QEMU demonstration -> project owner can create tabs, type and
  reveal inline Markdown, toggle raw source, change indentation policy,
  continue and terminate lists, use Vim modes, save/reopen files, and reject
  or preserve dirty-tab closure.
- Relevant existing Outpost regression checks -> pass after reconciliation
  onto the active Gate 6 checkout.

## Evidence
- Gate alignment approved by the project owner on 2026-12-10.
- Dedicated worktree `/Users/gmk/git/desktop/outpost-editor` created from
  `main` commit `868f75f`; it remains the original isolated implementation
  record.
- At the project owner's request on 2026-12-11, the editor commits were
  reconciled onto `hdae/6-isolation-agents-policy` for immediate QEMU review.
  Gate 6's Workspace supervisor now launches `outpost-editor` rather than
  `gnome-text-editor` without changing the isolation policy or launch protocol.
- `make editor-check` -> 30 deterministic tests, strict all-target Clippy,
  locked offline release build, formatting, and source/dependency audits pass.
- The editor source audit confirms one window-menu control, no document toolbar
  icons, the menu packed on the title bar's right side, and tab-strip visibility
  driven strictly by an active count above one.
- The Vim command parser tests the bounded write/quit forms, and the indentation
  model tests spaces and tabs after an opening brace.
- Vim model tests distinguish `i`, `a`, `I`, `A`, `o`, and `O` cursor intent
  and prove pointer entry clears a pending command and restores Insert mode.
  The source audit confirms the Insert-mode bar is hidden and the primary-click
  controller restores Insert mode.
- Live QEMU inspection found the editor process working directory was `/` while
  the user home was `/home/outpost`, reproducing the screenshot's permission
  failure. The path-resolution test proves untitled `:w testfile` resolves to
  `/home/outpost/testfile`, existing-document relative names resolve beside the
  document, and absolute names remain unchanged.
- Vim model tests prove `gg`, `G`, `42G`, and `10gg` parsing; the source audit
  confirms Open and Help Command-bar controls and jump-command wiring.
- Editing-model tests prove configured spaces and tabs dedent one level before
  a closing brace, and pairing inserts or skips the appropriate single-line
  delimiter without treating a word apostrophe as an opener. The source audit
  confirms the left File dropdown, persistent title widget, one-line `:`
  command UI, Quit action, pairing, and closing-brace wiring.
- The source audit requires `FileChooserDialog`, its explicit starting folder,
  and the complete absence of `FileChooserNative`; local build and strict
  Clippy pass with the portal-independent path.
- Fence-editing tests prove an opener pairs once, a closer does not re-pair, and
  Enter expands an indented language fence with the caret inside. Markdown
  parsing tests prove code-block content excludes both fence lines. The source
  audit requires the dedicated paragraph-background code-block tag and explicit
  Markdown-default format detection.
- The shell workflow test requires the Applications catalog title `Editor`,
  while the editor source audit requires the same desktop-entry name, fixed
  window title, Menu label, and header-bar filename-tab container.
- `make editor-check`, strict shell Clippy, shell formatting, the foundation
  validator, and the QEMU harness contract pass after the launcher and title-bar
  refinement; all 30 editor tests and 20 shell tests pass.
- `make editor-check` -> all 32 editor tests, strict all-target Clippy, locked
  release build, formatting, source audits, and the unfiltered-chooser audit
  pass after the Vim, Emacs-sequence, single-tab, and fenced-block refinement.
  The foundation validator and QEMU harness contract also pass.
- `make editor-check` -> all 32 editor tests, strict all-target Clippy, locked
  optimized build, formatting, and source audits pass after the shared flat
  title-tab and code-block visual refinement. The source audit requires the
  common Menu/tab class and interaction selectors, plus the quiet neutral code
  surface and corrected document-column margin.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after commit `81fdb97`. No running QEMU process was changed.
- `make editor-check` -> all 35 tests, strict all-target Clippy, locked optimized
  build, formatting, source audits, and dependency audits pass after automatic
  syntax coloring. Tests cover hint/path/content detection, incomplete fences,
  Markdown non-detection, representative token classes, and Unicode offsets.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after syntax-coloring commit `81f4cf4`. No QEMU process was changed.
- `make editor-check` -> all 35 tests, title source audits, strict Clippy,
  formatting, and the optimized build pass after the centered window title
  changed to `Outpost Editor`; launcher metadata remains `Editor`.
- `make editor-check` -> all 43 tests, strict Clippy, formatting, mode/menu
  source audits, and the optimized build pass after per-tab editor modes.
  Detection tests cover filename precedence, conservative content fallback,
  Document defaulting, and manual override. `./tests/check-foundation.sh` and
  `./tests/check-qemu-harness.sh` also pass; no QEMU process was changed.
- `make editor-check` -> all 44 tests, strict Clippy, formatting, nested-menu
  source audits, and the optimized build pass after the mode review correction.
  The regression reproduces an extensionless Markdown document containing C
  only inside a fenced block and resolves it to Document. The foundation and
  QEMU harness contract checks pass; visual review remains pending and no QEMU
  process was changed.
- `make editor-check` -> all 37 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after list styling and nested-list editing.
  Model tests cover unordered, ordered, and task-list continuation at nested
  space and tab indentation, marker preservation, and indent/unindent symmetry.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after the list refinement. No running QEMU process was changed.
- `make editor-check` -> all 38 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after ordered-list sibling renumbering. The
  regression test covers later siblings, nested children, and a separate list
  after a blank line.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after ordered-list sibling renumbering. No running QEMU process was changed.
- `make editor-check` -> all 38 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after the fence-caret refinement. Editing tests
  cover hinted and indented openers moving into the prebuilt body, while syntax
  tests confirm language hints take precedence for coloring.
- `make editor-check` -> all 39 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after correcting list indentation and continuous
  ordered-list normalization. Regression coverage closes gaps after deletion,
  preserves custom starts and separate lists, and identifies newly nested
  ordered sublists. This behavior was superseded by hierarchical numbering.
- `make editor-check` -> all 40 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after adding empty-Untitled tab replacement.
  Regression coverage distinguishes the reusable placeholder from a named empty
  file and from an untitled document containing text.
- `make editor-check` -> all 41 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after refining empty fenced-block presentation.
  Regression coverage verifies the retained blank code line, visible arbitrary
  hint label, and hidden fence markers without changing source bytes.
- `make editor-check` -> all 41 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after removing list paragraph-margin overrides
  and adding hierarchical ordered markers. Regression coverage includes spaces,
  tabs, three nesting levels, peer continuation, deletion normalization, and
  Markdown presentation of compound markers. The source audit rejects any list
  tag that overrides literal indentation.
- `make editor-check` -> all 41 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after binding raw-source presentation to Vim
  mode. Mode tests cover Insert, Command, and Visual presentation policy, while
  source audits verify the raw-mode rendering guard and visible status hint.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after the fence-caret refinement. No running QEMU process was changed.
- The Markdown model test confirms `## heading with **bold**` stays entirely
  raw at the line end and renders both block and inline spans only after the
  caret moves to the next line.
- `./tests/check-foundation.sh` -> `Outpost foundation passed` with the twelve
  original restart gates preserved and Gate 5.1 recognized as an approved
  follow-on.
- `./tests/check-qemu-harness.sh` -> the Rocky verification path requires the
  editor suite, locked release build, install, and launcher integration.
- `cargo test --manifest-path crates/outpost-workspace/Cargo.toml --locked
  --lib` -> all 7 portable Workspace protocol and isolation-model tests pass.
- `cargo check --manifest-path crates/outpost-workspace/Cargo.toml --locked
  --target x86_64-unknown-linux-gnu --bin outpost-workspace-supervisor` -> the
  reconciled Linux supervisor compiles with the `outpost-editor` launch path.
- `cargo test` and strict Clippy for `outpost-shell` -> all 18 shell tests pass
  after the Applications entry changed to Outpost Editor.
- Native optimized editor launch on macOS -> process remained live until the
  bounded inspection ended; no crash or GTK/CSS parser error was emitted. One
  GDK skipped-frame timing warning appeared during forced process interruption.
- Rocky execution remains not run; the project owner will start QEMU for the
  runnable review. No QEMU process was started or stopped during reconciliation.
- Read-only inspection of the running guest after the project-owner screenshot
  found editor commit `4e0ee92`, before the clean-chrome commit `0b174ec`; this
  explains the obsolete left menu and visible single tab in that screenshot.
  The guest was not stopped or redeployed during this feedback implementation.
- `make editor-check` -> all 47 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after adding Command-line completion. New model
  tests cover command prefixes, relative and absolute paths, directories,
  extensionless files, and active-document-relative discovery.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after the Command-line completion refinement. No running QEMU process was
  changed.
- `make editor-check` -> all 48 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after bounding path suggestions. Regression
  coverage verifies blank paths and trailing directory separators remain quiet,
  dotfiles require an explicit dot prefix, and results stop at eight entries.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after bounding the completion popup. No running QEMU process was changed.
- `make editor-check` -> all 48 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after separating passive completion from explicit
  Tab discovery. The path model verifies Tab can enumerate the next entries at
  a trailing directory separator, while source audits require inline-selection
  acceptance and a top-positioned selectable popover.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after the explicit Tab-completion refinement. No running QEMU process was
  changed.
- `make editor-check` -> all 51 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after flattening the menu action presentation
  and adding the header `+` new-tab action. Source audits require the requested
  Menu, `+`, filename-tab ordering and the new-tab click wiring.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after the menu and title-bar refinement. No running QEMU process was changed.
- `make editor-check` -> all 51 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after left-anchoring the completion popover and
  flattening the footer actions. Source audits require the start alignment,
  explicit left-edge anchor, and hover-only Command-action style.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after the completion and footer visual correction. No running QEMU process
  was changed.
- `make editor-check` -> all 51 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after removing the completion popover and rows
  from the keyboard focus chain, disabling GTK's modal popover grab, and
  restoring entry focus after popup.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after the Command completion focus correction. No running QEMU process was
  changed.
- `make editor-check` -> all 51 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after replacing selection-producing focus with
  GTK's focus-without-selection API for both popup opening and pointer choice.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after preserving the Command completion caret. No running QEMU process was
  changed.
- `make editor-check` -> all 52 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after unifying relative open, save, and
  completion paths under the immutable startup working directory. Unit tests
  cover a custom shell CWD, the root directory, missing-CWD home fallback,
  absolute paths, and every file-taking Ex command. The source audit confirms
  the full absolute directory subtitle and the supervisor's home launch CWD.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after the startup-directory refinement. No running QEMU process was changed.
- The Linux-only workspace-supervisor test binary is not host-runnable on macOS
  because it uses `signalfd`, `pipe2`, and `prctl`; the existing source-contract
  audit verifies this launcher-only change pending the Rocky build.
- `make editor-check` -> all 53 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after the menu, cursor, and Vim-register
  refinement. The source audit requires native switches, the explicit
  spaces/tabs selector, block Command cursor, and Outpost clipboard write;
  parser regression tests prove counted `yy`, `p`, and `P` retain their counts.
- `make editor-check` -> all 54 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after the initial-render safe space and wrapping
  control. The model test proves absolute offset zero remains rendered while
  every other caret position reveals source normally; settings tests cover
  persisted wrapping, and the source audit requires the Menu switch plus
  wrapped and unwrapped GTK modes.
- `make editor-check` -> all 54 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after the bullet-marker refinement. The source
  audit requires the compact marker scale and optical rise; the foundation and
  QEMU harness contract checks also pass without touching the running VM.
- `make editor-check` -> all 54 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after constraining tabs to the scrollable center
  viewport and reserving the window-control end region. Source audits require
  the zero-natural-width viewport, conditional overflow chooser, working
  directory menu row, and explicit native end controls.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`; and
  `./tests/check-qemu-harness.sh` -> `Outpost QEMU harness contract passed`
  after the title-bar overflow correction. No running QEMU process was changed.
- `make editor-check` -> all 54 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after moving distinctive Emacs handling into the
  capture phase and consuming its pending `Ctrl+X` prefix. The foundation and
  QEMU harness contract checks pass without changing a running QEMU process.
- `make editor-check` -> all 54 tests, strict Clippy, formatting, source audits,
  and the optimized build pass after adding immediate visible feedback for the
  pending `Ctrl+X` prefix. The foundation and QEMU harness contract checks pass
  without changing a running QEMU process.
- `make editor-check` -> all 54 library tests, both title-bar tests, strict
  Clippy, formatting, source audits, and the optimized build pass after capping
  visible filename tabs at 15 characters with middle ellipsis and full-name
  tooltip fallback. The foundation and QEMU harness contract checks pass
  without changing a running QEMU process.
- `make editor-check` -> all 54 library tests, both title-bar tests, strict
  Clippy, formatting, source audits, and the optimized build pass after raising
  unordered-list marker scale from 50 to 65 percent and recentering its
  baseline. The foundation and QEMU harness contract checks pass without
  changing a running QEMU process.
- `make editor-check` -> all 65 model tests, strict Clippy, formatting, source
  audits, and the optimized build pass after adding
  source-authoritative GFM tables, table Enter/Tab editing, Markdown image
  references, Setext headings, thematic breaks, nested quotes, and autolinks.
- `make editor-check` -> all 67 model tests, both title-bar tests, strict
  Clippy, formatting, source audits, and the optimized build pass after table
  presentation began deriving column padding from the widest source cell,
  dimming separators, and hiding the structural delimiter row. Regression
  coverage proves the source remains byte-for-byte unchanged.
- `make editor-check` -> all 68 model tests, both title-bar tests, strict
  Clippy, formatting, source audits, and the optimized build pass after table
  padding moved from cell text to the existing whitespace or separator anchor.
  Rendered tables now keep words contiguous, align compact and spaced source,
  use a ruled header and stronger column dividers, and preserve source exactly.
- Project-owner review rejected styled source rows as a table presentation. The
  correction replaces that approximation with one native GTK grid containing
  bordered header and body cells with shared column sizing. The derived grid
  handles clicks anywhere in its cells, padding, or borders by placing the
  caret in the authoritative source and revealing the complete raw table. Its
  raw edit region includes the final pipe and one following blank or pipe-led
  line so another row can be started before presentation resumes. The former
  letter-spacing presentation path has been removed.
- `make editor-check` -> all 71 model tests, both title-bar tests, strict
  Clippy, formatting, source audits, and the optimized build pass after the
  table edit boundary and full-grid click-target correction. Regression tests
  cover a blank continuation line, an incomplete pipe-led row, and a following
  paragraph that must remain outside the table edit region.
- `make editor-check` -> all 71 model tests, both title-bar allocation tests,
  strict Clippy, formatting, source audits, and the optimized build pass after
  implementing the selected Document ledge title bar. Source audits require
  the active-only status dot, ledge geometry, and permanently bounded tab
  allocation before the overflow and native window controls.
- The dedicated `outpost-editor.svg` renders successfully through librsvg and
  is embedded in the shell resource manifest, selected by running-window state
  and the Applications catalog, referenced by the desktop entry, and installed
  into the hicolor application-icon directory by the Rocky QEMU harness. Its
  final palette is deliberately restrained to charcoal, warm paper, and muted
  earth-tone details after project-owner visual feedback.
- `make editor-check` -> all 72 model tests and five UI tests, strict Clippy,
  formatting, source audits, and the optimized build pass after adding the
  multi-tab quit partition and unsaved-work modal. The regression test proves
  clean tabs close while modified tabs remain in their original order.
- `make editor-check` -> all 72 model tests and six UI tests, strict Clippy,
  formatting, source audits, and the optimized build pass after separating the
  persistent code-document font from Insert-only syntax presentation.
- `make editor-check` -> all 73 model tests and six UI tests, strict Clippy,
  formatting, source audits, and the optimized build pass after making the Ex
  command return path explicitly restore clean Command-mode state.
- `make editor-check` -> all 73 model tests and six UI tests, strict Clippy,
  formatting, updated Option A shelf source audits, and the optimized build
  pass after restoring the balanced shelf and bounded round tab indicator.
- `make editor-check` -> all 73 model tests and six UI tests, strict Clippy,
  formatting, compact-shelf and adjacent-new-tab source audits, and the
  optimized build pass after the density and alignment refinement.
- `cargo test --manifest-path crates/outpost-tokens/Cargo.toml` -> all 18 shared
  token tests pass, including destructive and suggested alert-action semantics.
- `make editor-check` -> all 73 model tests and six UI tests, strict Clippy,
  formatting, unsaved-alert action/source audits, and the optimized build pass.
- `make editor-check` -> all 73 model tests and six UI tests, strict Clippy,
  formatting, compact control source audits, and the optimized build pass after
  tightening the balanced command shelf, calming its switches, and styling its
  native choice, stepper, and working-directory controls as one visual system.
- `make editor-check` -> all 74 model tests and six UI tests, strict Clippy,
  formatting, Ex transition source audits, and the optimized build pass after
  making document-opening commands enter rendered Insert mode without changing
  the established Command-mode return for `:w` and other Ex commands.
- `make editor-check` -> all 74 model tests and seven UI tests, strict Clippy,
  formatting, rendered-table scroll source audits, and the optimized build pass
  after forwarding bounded horizontal and vertical scrolling through clickable
  table overlays.
- `make editor-check` -> all 75 model tests and seven UI tests, strict Clippy,
  formatting, active-fence source audits, and the optimized build pass after
  suppressing the rendered code surface across the complete active fence.
- `make editor-check` -> all 75 model tests and nine UI tests, strict Clippy,
  formatting, depth-aware list-margin source audits, and the optimized build
  pass after adding a 20-pixel base inset plus source-derived nesting steps.
- `make editor-check` -> all 77 model tests and nine UI tests, strict Clippy,
  formatting, active-list block source audits, and the optimized build pass
  after making contiguous lists reveal and restore as one editing unit.
- `make editor-check` -> all 77 model tests and nine UI tests, strict Clippy,
  formatting, the optimized build, and a source regression audit pass after
  coalescing caret-triggered rendering onto GTK's idle queue. The audit rejects
  any direct `render()` call from `connect_cursor_position_notify`.
- `make qemu-redeploy` -> deployment did not run because no retained Outpost VM
  was reachable on SSH port 2222. Rocky interaction verification of the crash
  fix remains pending; no replacement VM was started.
- `/tmp/outpost-editor-crash.log` and core PID 76521 -> GTK 4.16.7 aborted in
  click hit testing with `Byte index 48 is off the end of the line` after the
  `invisible` marker range changed the visible-line byte mapping.
- `make editor-check` -> all 77 model tests and nine UI tests, strict Clippy,
  formatting, optimized build, and a source audit banning GTK invisible text
  pass after retaining transparent, near-zero-width marker bytes in the layout.
- `make editor-check` -> all 82 model tests and 11 UI tests, strict Clippy,
  formatting, source audits, and the optimized build pass after correcting
  Vim linewise register/paste semantics and adding the fixed Document reading
  column.
- `make editor-check` -> all 82 model tests and 11 UI tests, strict Clippy,
  formatting, source audits, and the optimized build pass after adding the
  persisted Window/80/100/120-column wrap selector.
- `make editor-check` -> all 84 model tests and 10 UI tests, strict Clippy,
  formatting, source audits, and the optimized build pass after replacing the
  wrapping switch and visual-width choices with Soft Window and source-changing
  Hard 80/100/120 modes.
- `make editor-check` -> all 86 model tests and 12 UI tests, strict Clippy,
  formatting, source audits, and the optimized build pass after adding four
  persisted mode profiles, legacy-config migration, automatic profile changes,
  and mode-specific word/character wrapping.
- `make editor-check` -> all 86 model tests and 12 UI tests, strict Clippy,
  formatting, source audits, and the optimized build pass after reducing only
  the editor command-shelf switch track and thumb geometry.
- `make editor-check` -> all 86 model tests and 12 UI tests, strict Clippy,
  formatting, source audits, and the optimized build pass after placing the
  shelf-only compact geometry above the shared user-priority GTK switch rule.
- `make qemu-redeploy` -> commit `f2948f9` rebuilt and installed the optimized
  editor in the retained Rocky VM at 2026-12-12 18:08:45 UTC. The session and
  network-broker services are active, and deployed source contains no
  `invisible(true)` marker tag. Project-owner heading-click retest is pending.

## Decisions and limitations
- Gate 5.1 is a follow-on to the accepted Gate 5 application platform. It does
  not reopen or alter Gate 5. Its current-branch reconciliation changes only
  editor build, installation, metadata, and the existing Text Editor launch
  target; Gate 6 isolation policy and protocol remain unchanged.
- The source buffer and saved file remain authoritative. Inline presentation
  is derived state and must be reconstructible at any time.
- Clicking or caret entry reveals source; pointer hover alone does not change
  layout.
- The Live Rendering menu setting is enabled by default and switches the entire
  active document between derived presentation and raw source.
- The first format is Markdown. Future formats require separate approved work
  and plug into the document/rendering boundary rather than adding another
  editor architecture.
- GTKSourceView is not present in the confirmed local dependency baseline, so
  the gate uses GTK 4 plus an Outpost-owned, deterministically tested model
  instead of installing or patching the active environment.
- Syntax coloring uses that same Outpost-owned derived-presentation boundary.
  It adds no parser dependency, never mutates source, and falls back to generic
  string, comment, number, constant, and function coloring when a fenced
  language cannot be identified.

## Delivery strategy
- Working branch: `hdae/6-isolation-agents-policy`, reconciled from the original
  `hdae/5.1-native-editor` branch at the project owner's request
- Intended base: `main` at merged Gate 5 commit `868f75f`; the editor is
  integrated with the current Gate 6 branch by project-owner direction
- Pull request: authorized by the project owner on 2026-12-12 as part of the
  current branch checkpoint
- Planned commits: gate and architecture; document/editor model; native GTK
  interface; file/settings integration; Rocky/QEMU integration and evidence
- Actual current-branch commits: `554a082`, `af51d22`, `9877f3b`, `f40ab95`,
  `f9f70ea`, `297543a`, `6c52161`, `dd874b3`, `4e0ee92`, `0b174ec`, plus the
  signed feedback checkpoint, `d70c7e0`, `4dc728c`, `c68cec8`, `8628a90`, and
  `1a0a703`, `de944ae`, `f1617aa`, `74f7747`, `d414031`, `10e2810`, and
  `e1c6c4e`, `cd82582`, `84aca04`, `87ee8ea`, `1aaec6b`, and visual-refinement
  commit `81fdb97`, plus syntax-coloring commit `81f4cf4`

## Review policy and outcome
Human runnable Rocky QEMU checkpoint. The project owner accepted the editor on
2026-12-12 after iterative Rocky interaction and visual review, authorized a
pull request containing the complete current branch, and directed work to
return to Gate 6. Gate 5.1 is closed; local bitmap previews remain explicitly
deferred to Gate 5.2.
