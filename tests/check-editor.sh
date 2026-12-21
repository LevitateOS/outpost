#!/bin/sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
cd "$project_root"

manifest=applications/editor/Cargo.toml

test -s "$manifest"
test -s applications/editor/Cargo.lock
test -s applications/editor/data/org.resf.Outpost.Editor.desktop
grep -q '^Name=Editor$' applications/editor/data/org.resf.Outpost.Editor.desktop
grep -q '^Icon=outpost-editor$' applications/editor/data/org.resf.Outpost.Editor.desktop
grep -q '^X-Outpost-Application-ID=text-editor$' applications/editor/data/org.resf.Outpost.Editor.desktop
test -s crates/outpost-shell/resources/icons/scalable/apps/outpost-editor.svg
grep -Fq 'icons/scalable/apps/outpost-editor.svg' \
    crates/outpost-shell/resources/outpost-shell.gresource.xml
grep -Fq '"outpost-editor"' crates/outpost-shell/src/workflows.rs
grep -Fq '"outpost-editor"' crates/outpost-compositor/src/main.rs

if grep -RniE --include='Cargo.toml' --include='*.rs' \
    'webkit|webview|html.*renderer' applications/editor >/dev/null; then
    printf '%s\n' 'editor check failed: browser rendering dependency found' >&2
    exit 1
fi

grep -Fq 'hidden_markers' applications/editor/src/markdown.rs
if grep -Fq '.invisible(true)' applications/editor/src/ui.rs; then
    printf '%s\n' \
        'editor check failed: invisible text can corrupt GTK visible-line hit testing' >&2
    exit 1
fi
sed -n '/.name("hidden")/,/.build()/p' applications/editor/src/ui.rs |
    grep -Fq '.foreground_rgba(&gdk::RGBA::new(0.0, 0.0, 0.0, 0.0))'
sed -n '/.name("hidden")/,/.build()/p' applications/editor/src/ui.rs |
    grep -Fq '.scale(0.01)'
grep -Fq 'Live rendering' applications/editor/src/ui.rs
grep -Fq 'setting_switch_row("Live rendering"' applications/editor/src/ui.rs
grep -Fq 'setting_switch_row("Auto-indent"' applications/editor/src/ui.rs
grep -Fq 'setting_switch_row(' applications/editor/src/ui.rs
grep -Fq '.editor-command-shelf switch {{ min-width: 26px; min-height: 14px; padding: 1px;' \
    applications/editor/src/ui.rs
grep -Fq '.editor-command-shelf switch slider {{ min-width: 10px; min-height: 10px;' \
    applications/editor/src/ui.rs
grep -Fq 'gtk::STYLE_PROVIDER_PRIORITY_USER + 1' applications/editor/src/ui.rs
grep -Fq 'shared Outpost GTK stylesheet deliberately owns ordinary control' \
    applications/editor/src/ui.rs
grep -Fq 'gtk::Label::new(Some("Wrapping"))' applications/editor/src/ui.rs
if grep -Fq 'gtk::WrapMode::None' applications/editor/src/ui.rs; then
    printf '%s\n' 'editor check failed: wrapping can still be disabled' >&2
    exit 1
fi
grep -Fq '"Soft — Window"' applications/editor/src/ui.rs
grep -Fq '"Hard — 80 columns"' applications/editor/src/ui.rs
grep -Fq 'hard_wrap_markdown' applications/editor/src/ui.rs
grep -Fq 'hard_wrap_characters' applications/editor/src/ui.rs
grep -Fq 'gtk::WrapMode::Word' applications/editor/src/ui.rs
grep -Fq 'gtk::WrapMode::Char' applications/editor/src/ui.rs
grep -Fq 'format-version=3' applications/editor/src/settings.rs
grep -Fq 'Self::Document => "document"' applications/editor/src/settings.rs
grep -Fq 'Self::Code => "code"' applications/editor/src/settings.rs
grep -Fq 'Self::Config => "config"' applications/editor/src/settings.rs
grep -Fq 'Self::Dsl => "dsl"' applications/editor/src/settings.rs
grep -Fq 'const CARET_BOTTOM_SPACE_PX: i32 = 48' applications/editor/src/ui.rs
grep -Fq '.bottom_margin(CARET_BOTTOM_SPACE_PX)' applications/editor/src/ui.rs
grep -Fq 'render_pending: Cell<bool>' applications/editor/src/ui.rs
grep -Fq 'tab.queue_render()' applications/editor/src/ui.rs
grep -Fq 'glib::idle_add_local_once(move || {' applications/editor/src/ui.rs
if sed -n '/connect_cursor_position_notify/,/^        });/p' \
    applications/editor/src/ui.rs | grep -Fq 'tab.render();'; then
    printf '%s\n' \
        'editor check failed: cursor notification renders synchronously inside GTK layout' >&2
    exit 1
fi
grep -Fq 'tab.keep_cursor_visible()' applications/editor/src/ui.rs
grep -Fq '.scroll_to_mark(&tab.buffer.get_insert(), margin, false, 0.0, 0.0)' \
    applications/editor/src/ui.rs
grep -Fq 'presentation_cursor(document.cursor)' applications/editor/src/ui.rs
grep -Fq 'detected_format_name(document.path(), source, effective_mode)' applications/editor/src/ui.rs
grep -Fq 'format_toast.set_reveal_child(true)' applications/editor/src/ui.rs
grep -Fq 'Duration::from_millis(2600)' applications/editor/src/ui.rs
grep -Fq '.editor-format-toast' applications/editor/src/ui.rs
grep -Fq 'gtk::DropDown::from_strings(&["Spaces", "Tabs"])' applications/editor/src/ui.rs
grep -Fq 'tab.view.set_overwrite(mode != VimMode::Insert)' applications/editor/src/ui.rs
grep -Fq 'counted_yank_and_paste_commands_preserve_their_counts' applications/editor/src/vim.rs
grep -Fq 'tab.view.clipboard().set_text(&text)' applications/editor/src/ui.rs
grep -Fq 'IndentStyle::Tabs' applications/editor/src/ui.rs
grep -Fq 'NewlineAction::EndList' applications/editor/src/ui.rs
grep -Fq 'is_list_item(&line)' applications/editor/src/ui.rs
grep -Fq 'normalize_ordered_lists(&text)' applications/editor/src/ui.rs
grep -Fq '.name("list-bullet-marker")' applications/editor/src/ui.rs
sed -n '/.name("list-bullet-marker")/,/.build()/p' applications/editor/src/ui.rs |
    grep -Fq '.foreground_rgba(&gdk::RGBA::new(0.0, 0.0, 0.0, 0.0))'
sed -n '/.name("list-bullet-marker")/,/.build()/p' applications/editor/src/ui.rs |
    grep -Fq '.build()'
grep -Fq 'bullet.set_draw_func' applications/editor/src/ui.rs
grep -Fq '.width_request(8)' applications/editor/src/ui.rs
grep -Fq '.name("list-number-marker")' applications/editor/src/ui.rs
grep -Fq '.name("list-task-marker")' applications/editor/src/ui.rs
grep -Fq 'SpanKind::TableHeader => "table-header"' applications/editor/src/ui.rs
grep -Fq 'SpanKind::TableDelimiter => "table-delimiter"' applications/editor/src/ui.rs
grep -Fq 'SpanKind::TableRow => "table-row"' applications/editor/src/ui.rs
grep -Fq 'table_layouts(source, &spans)' applications/editor/src/ui.rs
grep -Fq 'grid.add_css_class("markdown-table")' applications/editor/src/ui.rs
grep -Fq 'label.add_css_class("markdown-table-cell")' applications/editor/src/ui.rs
grep -Fq '.markdown-table-header-cell' applications/editor/src/ui.rs
grep -Fq 'grid.set_can_target(true)' applications/editor/src/ui.rs
grep -Fq 'gtk::EventControllerScrollFlags::BOTH_AXES' applications/editor/src/ui.rs
grep -Fq 'let unit = controller.unit();' applications/editor/src/ui.rs
grep -Fq 'forward_scroll(&vertical_adjustment, dy, unit)' applications/editor/src/ui.rs
grep -Fq 'gdk::ScrollUnit::Surface => delta' applications/editor/src/ui.rs
grep -Fq 'rendered_table_scroll_is_forwarded_and_bounded' applications/editor/src/ui.rs
grep -Fq 'gtk::GestureClick::new()' applications/editor/src/ui.rs
grep -Fq 'buffer.place_cursor(&iter)' applications/editor/src/ui.rs
grep -Fq 'table_editing_end' applications/editor/src/markdown.rs
grep -Fq 'self.root.add_overlay(&widget)' applications/editor/src/ui.rs
grep -Fq '"table-source-hidden"' applications/editor/src/ui.rs
grep -Fq 'SpanKind::Image => "image"' applications/editor/src/ui.rs
grep -Fq 'SpanKind::ImageTarget => "image-target"' applications/editor/src/ui.rs
grep -Fq 'SpanKind::ThematicBreak => "thematic-break"' applications/editor/src/ui.rs
grep -Fq 'table_newline(&source_before_line, &line, &line_after)' applications/editor/src/ui.rs
grep -Fq 'table_tab_action(&source, cursor, reverse)' applications/editor/src/ui.rs
grep -Fq 'const DOCUMENT_SIDE_MARGIN_PX: i32 = 20;' applications/editor/src/ui.rs
grep -Fq 'const LIST_BASE_MARGIN_PX: i32 = 40;' applications/editor/src/ui.rs
grep -Fq 'const LIST_INDENT_COLUMN_PX: i32 = 6;' applications/editor/src/ui.rs
grep -Fq 'list_left_margin(source, marker.start, tab_width)' applications/editor/src/ui.rs
grep -Fq 'fn apply_list_margin(' applications/editor/src/ui.rs
grep -Fq 'active_list_block_range(source, spans, caret)' applications/editor/src/markdown.rs
grep -Fq 'active_list_reveals_the_complete_contiguous_list_block' applications/editor/src/markdown.rs
if sed -n '/.name("list")/,/.build()/p' applications/editor/src/ui.rs | grep -Eq '\.indent'; then
    printf '%s\n' 'editor check failed: list tag replaces source indentation' >&2
    exit 1
fi
grep -Fq 'VimMode::Visual' applications/editor/src/ui.rs
grep -Fq '!self.vim.borrow().mode.presents_markdown()' applications/editor/src/ui.rs
grep -Fq 'Raw source • Commands:' applications/editor/src/ui.rs
grep -Fq 'outpost_tokens::CANVAS.css()' applications/editor/src/ui.rs
grep -Fq '.tooltip_text(' applications/editor/src/ui.rs
grep -Fq '.show_tabs(false)' applications/editor/src/ui.rs
grep -Fq 'self.header_tabs.set_visible(true)' applications/editor/src/ui.rs
grep -Fq 'let window_bar = gtk::HeaderBar::new()' applications/editor/src/ui.rs
grep -Fq 'window_bar.pack_start(&menu_button)' applications/editor/src/ui.rs
grep -Fq 'tab_strip.append(&new_tab_button)' applications/editor/src/ui.rs
grep -Fq 'tab_strip.append(&self.header_scroll)' applications/editor/src/ui.rs
grep -Fq 'tab_strip.append(&self.tab_overflow_button)' applications/editor/src/ui.rs
grep -Fq 'window_bar.set_title_widget(Some(&tab_strip))' applications/editor/src/ui.rs
grep -Fq 'window_bar.set_show_title_buttons(true)' applications/editor/src/ui.rs
grep -Fq '.min_content_width(0)' applications/editor/src/ui.rs
grep -Fq '.propagate_natural_width(false)' applications/editor/src/ui.rs
grep -Fq 'window_bar.set_decoration_layout(Some(":minimize,maximize,close"))' applications/editor/src/ui.rs
if grep -Fq 'window_bar.pack_end(&self.tab_overflow_button)' applications/editor/src/ui.rs; then
    printf '%s\n' \
        'editor check failed: tab overflow displaces native right-edge window controls' >&2
    exit 1
fi
grep -Fq 'visible_titlebar_tabs(self.window.width(), tabs.len())' applications/editor/src/ui.rs
grep -Fq 'tab.tab_header.set_visible(visible[index])' applications/editor/src/ui.rs
grep -Fq 'tabs.iter().any(|tab| !tab.tab_header.is_visible())' applications/editor/src/ui.rs
grep -Fq 'self.tab_overflow_list.append(&tab.overflow_button)' applications/editor/src/ui.rs
grep -Fq 'directory_label.set_xalign(0.0)' applications/editor/src/ui.rs
grep -Fq 'directory_label.set_hexpand(true)' applications/editor/src/ui.rs
grep -Fq '.editor-tab-viewport' applications/editor/src/ui.rs
grep -Fq '.editor-tab-overflow' applications/editor/src/ui.rs
grep -Fq 'new_tab_button.connect_clicked' applications/editor/src/ui.rs
grep -Fq 'gtk::Label::new(Some("Editor"))' applications/editor/src/ui.rs
grep -Fq 'gtk::Image::from_icon_name("pan-down-symbolic")' applications/editor/src/ui.rs
grep -Fq '"pan-up-symbolic"' applications/editor/src/ui.rs
grep -Fq 'menu_button.add_css_class("editor-title-tab")' applications/editor/src/ui.rs
grep -Fq 'gtk::RevealerTransitionType::SlideDown' applications/editor/src/ui.rs
grep -Fq 'menu_revealer.set_reveal_child(button.is_active())' applications/editor/src/ui.rs
grep -Fq 'content.append(&menu_revealer)' applications/editor/src/ui.rs
grep -Fq 'let document_group = menu_group("Document")' applications/editor/src/ui.rs
grep -Fq 'let rendering_group = menu_group("Rendering")' applications/editor/src/ui.rs
grep -Fq 'let editing_group = menu_group("Editing")' applications/editor/src/ui.rs
grep -Fq 'let new_button = menu_action("New tab", "Ctrl+N")' applications/editor/src/ui.rs
grep -Fq 'shelf_groups.append(&shelf_separator())' applications/editor/src/ui.rs
grep -Fq 'menu_shelf.append(&shelf_groups)' applications/editor/src/ui.rs
grep -Fq 'menu_shelf.append(&directory_row)' applications/editor/src/ui.rs
grep -Fq '.editor-command-shelf-group' applications/editor/src/ui.rs
grep -Fq '.editor-working-directory' applications/editor/src/ui.rs
grep -Fq '.editor-command-shelf .editor-menu-action .dim-label' applications/editor/src/ui.rs
grep -Fq '.editor-shelf-choice, .editor-shelf-stepper' applications/editor/src/ui.rs
grep -Fq '.editor-working-directory-icon' applications/editor/src/ui.rs
grep -Fq '.editor-shelf-choice button' applications/editor/src/ui.rs
grep -Fq 'spinbutton.editor-shelf-stepper button' applications/editor/src/ui.rs
grep -Fq 'switch.set_valign(gtk::Align::Center)' applications/editor/src/ui.rs
grep -Fq '.editor-command-shelf switch:checked' applications/editor/src/ui.rs
if grep -Fq 'editor-settings-band' applications/editor/src/ui.rs; then
    printf '%s\n' 'editor check failed: rejected utility strip remains' >&2
    exit 1
fi
grep -Fq 'tab_header.add_css_class("editor-title-tab")' applications/editor/src/ui.rs
grep -Fq 'tab_status_dot.add_css_class("editor-tab-status-dot")' applications/editor/src/ui.rs
grep -Fq 'tab.tab_status_dot.set_visible(Some(index) == active)' applications/editor/src/ui.rs
grep -Fq 'label.set_max_width_chars(15)' applications/editor/src/ui.rs
grep -Fq 'label.set_tooltip_text(Some(&title))' applications/editor/src/ui.rs
grep -Fq '.editor-menu-button:checked' applications/editor/src/ui.rs
grep -Fq '.editor-header-tab-group.active' applications/editor/src/ui.rs
grep -Fq 'border-radius: 7px 7px 0 0' applications/editor/src/ui.rs
grep -Fq 'tab_status_dot.set_size_request(7, 7)' applications/editor/src/ui.rs
grep -Fq 'tab_status_dot.set_vexpand(false)' applications/editor/src/ui.rs
grep -Fq '.editor-menu-action, .editor-menu-action > button' applications/editor/src/ui.rs
grep -Fq '.editor-header-tab-group:hover' applications/editor/src/ui.rs
grep -Fq '.title("Outpost Editor")' applications/editor/src/ui.rs
grep -Fq 'self.window.set_title(Some("Outpost Editor"))' applications/editor/src/ui.rs
grep -Fq 'title: "Editor"' crates/outpost-shell/src/workflows.rs
grep -Fq 'parse_ex_command' applications/editor/src/ui.rs
grep -Fq 'command.opens_document_for_editing()' applications/editor/src/ui.rs
grep -Fq ".strip_suffix('!')" applications/editor/src/vim.rs
grep -Fq 'force: bool' applications/editor/src/vim.rs
grep -Fq 'command.strip_suffix(' applications/editor/src/completion.rs
grep -Fq 'forced_file_commands_keep_path_completion' applications/editor/src/completion.rs
grep -Fq 'No file name. Use :w filename.md' applications/editor/src/ui.rs
grep -Fq "ends_with('{')" applications/editor/src/editing.rs
grep -Fq 'mode_bar.set_visible(false)' applications/editor/src/ui.rs
grep -Fq 'gtk::GestureClick::new()' applications/editor/src/ui.rs
grep -Fq 'tab.vim.borrow_mut().enter_insert()' applications/editor/src/ui.rs
grep -Fq 'VimCommand::EnterInsertLineEnd' applications/editor/src/ui.rs
grep -Fq 'resolve_working_path' applications/editor/src/ui.rs
grep -Fq 'starting_directory' applications/editor/src/ui.rs
grep -Fq 'self.working_directory.display().to_string()' applications/editor/src/ui.rs
grep -Fq 'command_open_button' applications/editor/src/ui.rs
grep -Fq 'is_empty_untitled()' applications/editor/src/ui.rs
grep -Fq 'replace_tab_document(&tab, document)' applications/editor/src/ui.rs
grep -Fq 'command_help_button' applications/editor/src/ui.rs
grep -Fq 'VimCommand::GoToLastLine' applications/editor/src/ui.rs
grep -Fq 'dedent_closing_prefix' applications/editor/src/ui.rs
grep -Fq 'pair_action' applications/editor/src/ui.rs
grep -Fq 'command_quit_button' applications/editor/src/ui.rs
grep -Fq 'let modified = editor.prepare_quit();' applications/editor/src/ui.rs
grep -Fq 'self.show_unsaved_tab_alert(tab)' applications/editor/src/ui.rs
grep -Fq '"Discard Changes"' applications/editor/src/ui.rs
grep -Fq '"Discard All"' applications/editor/src/ui.rs
grep -Fq '"Save All"' applications/editor/src/ui.rs
grep -Fq 'editor.save_tab_then(tab, false' applications/editor/src/ui.rs
grep -Fq 'editor.save_tabs_then_quit(tabs)' applications/editor/src/ui.rs
grep -Fq 'css.push_str(&outpost_tokens::alert_stylesheet())' applications/editor/src/ui.rs
grep -Fq '.outpost-alert-surface' crates/outpost-tokens/src/lib.rs
if grep -Fq 'This tab has unsaved changes. Save it before closing.' applications/editor/src/ui.rs; then
    printf '%s\n' 'editor check failed: dirty tab close still silently refuses' >&2
    exit 1
fi
grep -Fq 'if !opens_document_for_editing' applications/editor/src/ui.rs
grep -Fq 'self.return_to_command_mode();' applications/editor/src/ui.rs
grep -Fq 'tab.vim.borrow_mut().enter_normal();' applications/editor/src/ui.rs
if sed -n '/fn return_to_command_mode/,/^    }/p' applications/editor/src/ui.rs |
    grep -Fq 'refresh_status'; then
    printf '%s\n' 'editor check failed: command result is overwritten on return to Command mode' >&2
    exit 1
fi
grep -Fq 'self.mode_label.set_label(":")' applications/editor/src/ui.rs
grep -Fq 'gtk::Box::new(gtk::Orientation::Horizontal, 4)' applications/editor/src/ui.rs
grep -Fq 'completion.set_inline_completion(true)' applications/editor/src/ui.rs
grep -Fq 'completion.set_popup_completion(false)' applications/editor/src/ui.rs
grep -Fq 'completion.set_popup_set_width(false)' applications/editor/src/ui.rs
grep -Fq 'completion.set_popup_single_match(false)' applications/editor/src/ui.rs
grep -Fq 'key == gdk::Key::Tab' applications/editor/src/ui.rs
grep -Fq 'typed_completion_input(' applications/editor/src/ui.rs
grep -Fq 'set_position(gtk::PositionType::Top)' applications/editor/src/ui.rs
grep -Fq 'set_halign(gtk::Align::Start)' applications/editor/src/ui.rs
grep -Fq 'set_pointing_to(Some(&gdk::Rectangle::new(0, 0, 1, 1)))' applications/editor/src/ui.rs
grep -Fq 'command_completion_popover.set_autohide(false)' applications/editor/src/ui.rs
grep -Fq 'command_completion_popover.set_focusable(false)' applications/editor/src/ui.rs
grep -Fq 'show_command_completion_popup' applications/editor/src/ui.rs
grep -Fq 'button.set_focus_on_click(false)' applications/editor/src/ui.rs
grep -Fq 'self.command_entry.grab_focus_without_selecting()' applications/editor/src/ui.rs
grep -Fq 'editor.command_entry.grab_focus_without_selecting()' applications/editor/src/ui.rs
grep -Fq 'insert_button.add_css_class("editor-command-action")' applications/editor/src/ui.rs
grep -Fq '.editor-command-action:hover' applications/editor/src/ui.rs
grep -Fq 'gtk::FileChooserDialog::new(' applications/editor/src/ui.rs
grep -Fq 'set_current_folder(Some(&gio::File::for_path(folder)))' applications/editor/src/ui.rs
grep -Fq 'should_pair_fence' applications/editor/src/ui.rs
grep -Fq 'paired_fence_newline' applications/editor/src/ui.rs
grep -Fq 'prebuilt_fence_body_offset' applications/editor/src/ui.rs
grep -Fq '.name("code-block")' applications/editor/src/ui.rs
grep -Fq '.name("code-label")' applications/editor/src/ui.rs
grep -Fq '.paragraph_background(' applications/editor/src/ui.rs
grep -Fq '.paragraph_background("#20292c")' applications/editor/src/ui.rs
grep -Fq '.foreground("#ddd7cf")' applications/editor/src/ui.rs
grep -Fq '.left_margin(56)' applications/editor/src/ui.rs
grep -Fq 'pub enum ModeSelection' applications/editor/src/document.rs
grep -Fq 'pub fn detect_mode' applications/editor/src/document.rs
grep -Fq 'ModeSelection::Automatic' applications/editor/src/ui.rs
grep -Fq 'gtk::Label::new(Some("Mode"))' applications/editor/src/ui.rs
grep -Fq 'gtk::Label::new(Some("Rendering mode"))' applications/editor/src/ui.rs
grep -Fq 'mode_popover.set_has_arrow(false)' applications/editor/src/ui.rs
grep -Fq 'popover.set_has_arrow(false)' applications/editor/src/ui.rs
grep -Fq 'let mode_summary = gtk::Label::new(Some("Markdown"))' applications/editor/src/ui.rs
grep -Fq 'popover.editor-menu-popover > contents' applications/editor/src/ui.rs
test "$(grep -Fc 'add_css_class("editor-menu-popover")' applications/editor/src/ui.rs)" -ge 2
if grep -Fq 'Automatic ·' applications/editor/src/ui.rs; then
  echo "editor mode summary should show only the effective renderer" >&2
  exit 1
fi
grep -Fq 'effective_mode != EditorMode::Document' applications/editor/src/ui.rs
grep -Fq 'ExCommand::Open' applications/editor/src/ui.rs
grep -Fq 'distinctive_emacs_sequence' applications/editor/src/ui.rs
grep -A8 -F 'fn connect_tab_keys' applications/editor/src/ui.rs | grep -Fq 'keys.set_propagation_phase(gtk::PropagationPhase::Capture)'
grep -A16 -F 'controlled_tab.emacs_prefix.set(prefix);' applications/editor/src/ui.rs | grep -Fq 'return glib::Propagation::Stop;'
grep -Fq 'Friends don'"'"'t let friends use Emacs.' applications/editor/src/ui.rs
grep -Fq 'fn show_emacs_prefix_hint' applications/editor/src/ui.rs
grep -Fq 'Emacs prefix detected. Friends don'"'"'t let friends finish this chord.' applications/editor/src/ui.rs
grep -Fq 'fence_block_completion' applications/editor/src/ui.rs
grep -Fq 'pub mod syntax;' applications/editor/src/lib.rs
grep -Fq '.and_then(language_from_path)' applications/editor/src/ui.rs
grep -Fq 'fenced_regions(source)' applications/editor/src/ui.rs
grep -Fq 'active_code_block_range(&spans, presentation_cursor)' applications/editor/src/ui.rs
grep -Fq 'if !editing_region {' applications/editor/src/ui.rs
grep -Fq 'highlight_syntax' applications/editor/src/ui.rs
grep -Fq '.name("syntax-keyword")' applications/editor/src/ui.rs
grep -Fq '.name("syntax-comment")' applications/editor/src/ui.rs
grep -Fq '.name("code-document")' applications/editor/src/ui.rs
grep -Fq 'if uses_code_font(effective_mode)' applications/editor/src/ui.rs
grep -Fq 'Some("Save Document")' applications/editor/src/ui.rs
if grep -Fq 'FileChooserNative' applications/editor/src/ui.rs; then
    printf '%s\n' 'editor check failed: portal-dependent native chooser remains' >&2
    exit 1
fi
if grep -Fq 'dialog.add_filter' applications/editor/src/ui.rs; then
    printf '%s\n' 'editor check failed: open dialog still hides unfiltered files' >&2
    exit 1
fi
if grep -Eq 'document-(new|open|save)-symbolic' applications/editor/src/ui.rs; then
    printf '%s\n' 'editor check failed: document toolbar buttons remain' >&2
    exit 1
fi
grep -Fq 'Command::new("outpost-editor")' \
    crates/outpost-workspace/src/bin/outpost-workspace-supervisor.rs
grep -Fq 'command.current_dir(home)' \
    crates/outpost-workspace/src/bin/outpost-workspace-supervisor.rs
grep -Fq 'applications/editor/target/release/outpost-editor' tools/qemu/run-gate4.sh
grep -Fq '/usr/share/icons/hicolor/scalable/apps/outpost-editor.svg' tools/qemu/run-gate4.sh

cargo test --manifest-path "$manifest" --locked --offline
cargo clippy --manifest-path "$manifest" --locked --offline \
    --all-targets -- -D warnings
cargo build --manifest-path "$manifest" --locked --offline --release
cargo fmt --manifest-path "$manifest" -- --check

printf '%s\n' 'Outpost Editor checks passed'
