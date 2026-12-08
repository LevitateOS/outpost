#![forbid(unsafe_code)]

mod tokens;

use std::{
    cell::RefCell,
    error::Error,
    f64::consts::PI,
    fs::{self, File},
    path::Path,
    rc::Rc,
    time::Duration,
};

use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, DrawingArea, DropDown,
    EventControllerKey, GestureClick, Label, Orientation,
    cairo::{
        Antialias, Context, FontFace, FontOptions, Format, HintMetrics, HintStyle, ImageSurface,
    },
    gdk, glib,
    prelude::*,
};
use outpost_experience_model::{
    Experience, FocusPolicy, LayoutMode, Rect, SurfaceState, overview_viewports, tiled_rects,
};

const APP_ID: &str = "org.resf.outpost.ExperiencePrototype";
const FRAME_WIDTH: i32 = 1440;
const FRAME_HEIGHT: i32 = 900;
const FONT_REGULAR: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");
const FONT_BOLD: &[u8] = include_bytes!("../assets/DejaVuSans-Bold.ttf");

thread_local! {
    static FONT_FACES: (FontFace, FontFace) = load_font_faces();
}

fn load_font_faces() -> (FontFace, FontFace) {
    let library = cairo::freetype::Library::init().expect("initialize bundled font library");
    let regular = library
        .new_memory_face(FONT_REGULAR.to_vec(), 0)
        .expect("load bundled regular font");
    let bold = library
        .new_memory_face(FONT_BOLD.to_vec(), 0)
        .expect("load bundled bold font");
    (
        FontFace::create_from_ft(&regular).expect("create regular Cairo font face"),
        FontFace::create_from_ft(&bold).expect("create bold Cairo font face"),
    )
}

struct PrototypeState {
    experience: Experience,
    frames: Vec<Option<(u64, ImageSurface)>>,
}

impl Default for PrototypeState {
    fn default() -> Self {
        let experience = Experience::default();
        Self {
            frames: vec![None; experience.workspaces.len()],
            experience,
        }
    }
}

impl PrototypeState {
    fn frame(&mut self, index: usize) -> ImageSurface {
        let workspace = &self.experience.workspaces[index];
        let revision = workspace.revision
            + (self.experience.layout_mode as u64) * 10_000
            + (self.experience.focus_policy as u64) * 20_000;
        if let Some((cached_revision, surface)) = &self.frames[index]
            && *cached_revision == revision
        {
            return surface.clone();
        }

        let surface = ImageSurface::create(Format::ARgb32, FRAME_WIDTH, FRAME_HEIGHT)
            .expect("create authoritative Workspace framebuffer");
        let context = Context::new(&surface).expect("create Workspace render context");
        render_workspace(&context, FRAME_WIDTH, FRAME_HEIGHT, index, &self.experience);
        surface.flush();
        self.frames[index] = Some((revision, surface.clone()));
        surface
    }
}

fn main() -> glib::ExitCode {
    let arguments = std::env::args().collect::<Vec<_>>();
    if arguments.len() == 3 && arguments[1] == "--export" {
        if let Err(error) = export_references(Path::new(&arguments[2])) {
            eprintln!("reference export failed: {error}");
            return glib::ExitCode::FAILURE;
        }
        return glib::ExitCode::SUCCESS;
    }
    if arguments.len() == 4 && arguments[1] == "--compare" {
        if let Err(error) = compare_references(Path::new(&arguments[2]), Path::new(&arguments[3])) {
            eprintln!("reference comparison failed: {error}");
            return glib::ExitCode::FAILURE;
        }
        return glib::ExitCode::SUCCESS;
    }

    let application = Application::builder().application_id(APP_ID).build();
    application.connect_activate(build_ui);
    application.run()
}

fn compare_references(expected_dir: &Path, actual_dir: &Path) -> Result<(), Box<dyn Error>> {
    let names = [
        "overview-live.png",
        "workspace-active.png",
        "workspace-empty.png",
        "workspace-error.png",
        "workspace-modal.png",
        "workspace-normal.png",
        "workspace-offline.png",
        "workspace-recovery.png",
    ];
    for name in names {
        let mut expected_file = File::open(expected_dir.join(name))?;
        let mut actual_file = File::open(actual_dir.join(name))?;
        let mut expected = ImageSurface::create_from_png(&mut expected_file)?;
        let mut actual = ImageSurface::create_from_png(&mut actual_file)?;
        let expected_geometry = (expected.width(), expected.height(), expected.stride());
        let actual_geometry = (actual.width(), actual.height(), actual.stride());
        if expected_geometry != actual_geometry {
            return Err(format!(
                "{name} geometry differs: expected {expected_geometry:?}, actual {actual_geometry:?}"
            )
            .into());
        }
        let expected_data = expected.data()?;
        let actual_data = actual.data()?;
        if expected_data.as_ref() != actual_data.as_ref() {
            let mut differing_bytes = 0usize;
            let mut maximum_delta = 0u8;
            for (expected_byte, actual_byte) in expected_data.iter().zip(actual_data.iter()) {
                if expected_byte != actual_byte {
                    differing_bytes += 1;
                    maximum_delta = maximum_delta.max(expected_byte.abs_diff(*actual_byte));
                }
            }
            return Err(format!(
                "{name} pixels differ in {differing_bytes} channel bytes; maximum delta {maximum_delta}"
            )
            .into());
        }
    }
    println!("Canonical Outpost references match decoded pixels");
    Ok(())
}

fn export_references(directory: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(directory)?;
    let mut state = PrototypeState::default();
    let states = [
        ("normal", SurfaceState::Normal),
        ("active", SurfaceState::Active),
        ("empty", SurfaceState::Empty),
        ("offline", SurfaceState::Offline),
        ("modal", SurfaceState::Modal),
        ("error", SurfaceState::Error),
        ("recovery", SurfaceState::Recovery),
    ];

    for (name, surface_state) in states {
        state.experience.set_active_state(surface_state);
        let surface = state.frame(state.experience.active_workspace);
        write_png(&surface, &directory.join(format!("workspace-{name}.png")))?;
    }

    state.experience.set_active_state(SurfaceState::Normal);
    state.experience.show_overview();
    let overview = ImageSurface::create(Format::ARgb32, FRAME_WIDTH, FRAME_HEIGHT)?;
    let context = Context::new(&overview)?;
    render_overview(&context, FRAME_WIDTH, FRAME_HEIGHT, &mut state);
    overview.flush();
    write_png(&overview, &directory.join("overview-live.png"))?;
    println!(
        "Exported Outpost Gate 2 references to {}",
        directory.display()
    );
    Ok(())
}

fn write_png(surface: &ImageSurface, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut file = File::create(path)?;
    surface.write_to_png(&mut file)?;
    Ok(())
}

fn build_ui(application: &Application) {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(&tokens::stylesheet());
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().expect("GTK display"),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let state = Rc::new(RefCell::new(PrototypeState::default()));
    let window = ApplicationWindow::builder()
        .application(application)
        .title("Outpost — Gate 2 Experience Prototype")
        .default_width(1440)
        .default_height(900)
        .build();

    let root = GtkBox::new(Orientation::Vertical, 0);
    let toolbar = GtkBox::new(Orientation::Horizontal, 8);
    toolbar.add_css_class("outpost-toolbar");

    let title = Label::new(Some("Outpost experience"));
    title.set_margin_end(12);
    toolbar.append(&title);

    let overview = Button::with_label("Overview");
    overview.set_tooltip_text(Some("Show every live Workspace (Super+O)"));
    overview.add_css_class("suggested-action");
    toolbar.append(&overview);

    let mut workspace_buttons = Vec::new();
    for index in 0..3 {
        let button = Button::with_label(&format!("Workspace {}", index + 1));
        button.set_tooltip_text(Some(&format!("Enter Workspace {}", index + 1)));
        toolbar.append(&button);
        workspace_buttons.push(button);
    }

    let separator = Label::new(Some("  Window behavior"));
    separator.add_css_class("outpost-caption");
    toolbar.append(&separator);

    let tiled = CheckButton::with_label("Tiled");
    let floating = CheckButton::with_label("Floating");
    floating.set_group(Some(&tiled));
    tiled.set_active(true);
    tiled.set_tooltip_text(Some("Windows fill the complete work area"));
    floating.set_tooltip_text(Some("Windows keep an explicit movable stack"));
    toolbar.append(&tiled);
    toolbar.append(&floating);

    let click_focus = CheckButton::with_label("Click focus");
    let pointer_focus = CheckButton::with_label("Pointer focus");
    pointer_focus.set_group(Some(&click_focus));
    click_focus.set_active(true);
    click_focus.set_tooltip_text(Some("Focus and raise a window when it is clicked"));
    pointer_focus.set_tooltip_text(Some("Focus a window when the pointer enters it"));
    toolbar.append(&click_focus);
    toolbar.append(&pointer_focus);

    let state_names = [
        "Normal", "Active", "Empty", "Offline", "Modal", "Error", "Recovery",
    ];
    let state_picker = DropDown::from_strings(&state_names);
    state_picker.set_tooltip_text(Some("Change the active Workspace demonstration state"));
    toolbar.append(&state_picker);

    let reduced_motion = CheckButton::with_label("Reduced motion");
    reduced_motion.set_tooltip_text(Some("Replace spatial motion with a short cross-fade"));
    toolbar.append(&reduced_motion);

    let canvas = DrawingArea::new();
    canvas.set_hexpand(true);
    canvas.set_vexpand(true);
    canvas.set_focusable(true);
    canvas.set_tooltip_text(Some(
        "Work uses one whole Workspace framebuffer; Overview scales those same framebuffers",
    ));

    root.append(&toolbar);
    root.append(&canvas);
    window.set_child(Some(&root));

    {
        let state = Rc::clone(&state);
        canvas.set_draw_func(move |_, context, width, height| {
            let mut state = state.borrow_mut();
            if state.experience.overview_visible {
                render_overview(context, width, height, &mut state);
            } else {
                let active = state.experience.active_workspace;
                let frame = state.frame(active);
                paint_surface(context, &frame, Rect::new(0, 0, width, height));
            }
        });
    }

    {
        let state = Rc::clone(&state);
        let canvas = canvas.clone();
        overview.connect_clicked(move |_| {
            state.borrow_mut().experience.show_overview();
            canvas.queue_draw();
        });
    }
    for (index, button) in workspace_buttons.iter().enumerate() {
        let state = Rc::clone(&state);
        let canvas = canvas.clone();
        button.connect_clicked(move |_| {
            state.borrow_mut().experience.select_workspace(index);
            canvas.queue_draw();
        });
    }
    connect_choice(&tiled, &state, &canvas, |experience| {
        experience.set_layout_mode(LayoutMode::Tiled);
    });
    connect_choice(&floating, &state, &canvas, |experience| {
        experience.set_layout_mode(LayoutMode::Floating);
    });
    connect_choice(&click_focus, &state, &canvas, |experience| {
        experience.set_focus_policy(FocusPolicy::Click);
    });
    connect_choice(&pointer_focus, &state, &canvas, |experience| {
        experience.set_focus_policy(FocusPolicy::Pointer);
    });

    {
        let state = Rc::clone(&state);
        let canvas = canvas.clone();
        state_picker.connect_selected_notify(move |picker| {
            let selected = match picker.selected() {
                0 => SurfaceState::Normal,
                1 => SurfaceState::Active,
                2 => SurfaceState::Empty,
                3 => SurfaceState::Offline,
                4 => SurfaceState::Modal,
                5 => SurfaceState::Error,
                _ => SurfaceState::Recovery,
            };
            state.borrow_mut().experience.set_active_state(selected);
            canvas.queue_draw();
        });
    }
    {
        let state = Rc::clone(&state);
        reduced_motion.connect_toggled(move |button| {
            state.borrow_mut().experience.reduced_motion = button.is_active();
        });
    }

    let click = GestureClick::new();
    {
        let state = Rc::clone(&state);
        let canvas = canvas.clone();
        click.connect_released(move |_, _, x, y| {
            let mut state = state.borrow_mut();
            if !state.experience.overview_visible {
                return;
            }
            let allocation = canvas.allocation();
            let viewports = overview_viewports(
                Rect::new(0, 0, allocation.width(), allocation.height()),
                state.experience.workspaces.len(),
            );
            if let Some(index) = viewports.iter().position(|rect| {
                x >= rect.x as f64
                    && x < rect.right() as f64
                    && y >= rect.y as f64
                    && y < rect.bottom() as f64
            }) {
                state.experience.select_workspace(index);
                canvas.queue_draw();
            }
        });
    }
    canvas.add_controller(click);

    let keys = EventControllerKey::new();
    {
        let state = Rc::clone(&state);
        let canvas = canvas.clone();
        keys.connect_key_pressed(move |_, key, _, modifiers| {
            if key == gdk::Key::Escape {
                state.borrow_mut().experience.overview_visible = false;
                canvas.queue_draw();
                return glib::Propagation::Stop;
            }
            if modifiers.contains(gdk::ModifierType::SUPER_MASK)
                && let Some(character) = key.to_unicode()
            {
                if character.eq_ignore_ascii_case(&'o') {
                    state.borrow_mut().experience.show_overview();
                    canvas.queue_draw();
                    return glib::Propagation::Stop;
                }
                if let Some(number) = character.to_digit(10)
                    && number > 0
                    && state
                        .borrow_mut()
                        .experience
                        .select_workspace(number as usize - 1)
                {
                    canvas.queue_draw();
                    return glib::Propagation::Stop;
                }
            }
            glib::Propagation::Proceed
        });
    }
    window.add_controller(keys);

    {
        let state = Rc::clone(&state);
        let canvas = canvas.clone();
        glib::timeout_add_local(Duration::from_millis(800), move || {
            let count = state.borrow().experience.workspaces.len();
            for index in 0..count {
                state.borrow_mut().experience.update_workspace(index);
            }
            canvas.queue_draw();
            glib::ControlFlow::Continue
        });
    }

    window.present();
    canvas.grab_focus();
}

fn connect_choice<F>(
    button: &CheckButton,
    state: &Rc<RefCell<PrototypeState>>,
    canvas: &DrawingArea,
    update: F,
) where
    F: Fn(&mut Experience) + 'static,
{
    let state = Rc::clone(state);
    let canvas = canvas.clone();
    button.connect_toggled(move |button| {
        if button.is_active() {
            update(&mut state.borrow_mut().experience);
            canvas.queue_draw();
        }
    });
}

fn render_overview(context: &Context, width: i32, height: i32, state: &mut PrototypeState) {
    tokens::CANVAS.set(context);
    context.paint().expect("paint Overview background");
    draw_text(
        context,
        "Overview",
        32.0,
        44.0,
        tokens::TYPE_DISPLAY,
        tokens::TEXT,
        true,
    );
    draw_text(
        context,
        "Every view below is the complete live Workspace framebuffer.",
        32.0,
        72.0,
        tokens::TYPE_BODY,
        tokens::TEXT_MUTED,
        false,
    );

    let viewports = overview_viewports(
        Rect::new(0, 0, width, height),
        state.experience.workspaces.len(),
    );
    for (index, viewport) in viewports.into_iter().enumerate() {
        rounded_rect(
            context,
            viewport.x as f64 - 2.0,
            viewport.y as f64 - 2.0,
            viewport.width as f64 + 4.0,
            viewport.height as f64 + 4.0,
            tokens::RADIUS_MEDIUM,
        );
        if index == state.experience.active_workspace {
            tokens::FOCUS.set(context);
        } else {
            tokens::BORDER.set(context);
        }
        context.set_line_width(tokens::STROKE_SELECTION);
        context.stroke().expect("stroke Workspace viewport");

        let frame = state.frame(index);
        paint_surface(context, &frame, viewport);
        let workspace = &state.experience.workspaces[index];
        draw_text(
            context,
            &workspace.name,
            viewport.x as f64,
            (viewport.bottom() + 25) as f64,
            tokens::TYPE_LABEL,
            tokens::TEXT,
            true,
        );
        draw_text(
            context,
            state_label(workspace.state),
            (viewport.right() - 110) as f64,
            (viewport.bottom() + 25) as f64,
            tokens::TYPE_CAPTION,
            state_color(workspace.state),
            false,
        );
    }
}

fn render_workspace(
    context: &Context,
    width: i32,
    height: i32,
    workspace_index: usize,
    experience: &Experience,
) {
    tokens::CANVAS.set(context);
    context.paint().expect("paint Workspace background");
    draw_rail(
        context,
        height,
        workspace_index,
        experience.workspaces.len(),
    );

    let workspace = &experience.workspaces[workspace_index];
    let work_area = Rect::new(tokens::RAIL_WIDTH, 0, width - tokens::RAIL_WIDTH, height);
    if workspace.state == SurfaceState::Empty || workspace.window_count == 0 {
        draw_empty_state(context, work_area, workspace);
    } else {
        let windows = match experience.layout_mode {
            LayoutMode::Tiled => tiled_rects(work_area, workspace.window_count),
            LayoutMode::Floating => floating_rects(work_area, workspace.window_count),
        };
        for (index, rect) in windows.into_iter().enumerate() {
            draw_application(
                context,
                rect,
                index,
                workspace.revision,
                workspace.state == SurfaceState::Active && index == 0,
            );
        }
    }

    draw_state(context, work_area, workspace.state);
}

fn draw_rail(context: &Context, height: i32, active: usize, count: usize) {
    tokens::SURFACE.set(context);
    context.rectangle(0.0, 0.0, tokens::RAIL_WIDTH as f64, height as f64);
    context.fill().expect("fill rail");

    draw_text(
        context,
        "O",
        26.0,
        42.0,
        tokens::TYPE_SECTION,
        tokens::ACCENT,
        true,
    );
    for index in 0..count {
        let y = 88.0 + index as f64 * 58.0;
        if index == active {
            rounded_rect(context, 12.0, y - 30.0, 48.0, 44.0, tokens::RADIUS_SMALL);
            tokens::ACCENT_SOFT.set(context);
            context.fill().expect("fill active rail item");
        }
        draw_text(
            context,
            &(index + 1).to_string(),
            30.0,
            y,
            tokens::TYPE_LABEL_STRONG,
            if index == active {
                tokens::TEXT
            } else {
                tokens::TEXT_MUTED
            },
            true,
        );
    }
    draw_text(
        context,
        "●",
        27.0,
        (height - 34) as f64,
        tokens::TYPE_BODY,
        tokens::SUCCESS,
        false,
    );
}

fn draw_application(context: &Context, rect: Rect, index: usize, revision: u64, focused: bool) {
    let inset = if rect.width > 500 { 3.0 } else { 2.0 };
    rounded_rect(
        context,
        rect.x as f64 + inset,
        rect.y as f64 + inset,
        rect.width as f64 - inset * 2.0,
        rect.height as f64 - inset * 2.0,
        tokens::RADIUS_SMALL,
    );
    [
        tokens::SURFACE_RAISED,
        tokens::SURFACE,
        tokens::SURFACE_SOFT,
    ][index % 3]
        .set(context);
    context.fill_preserve().expect("fill application surface");
    if focused {
        tokens::FOCUS.set(context);
        context.set_line_width(tokens::STROKE_FOCUS);
    } else {
        tokens::BORDER.set(context);
        context.set_line_width(tokens::STROKE_HAIRLINE);
    }
    context.stroke().expect("stroke application surface");

    tokens::CANVAS.set(context);
    context.rectangle(
        rect.x as f64 + inset,
        rect.y as f64 + inset,
        rect.width as f64 - inset * 2.0,
        42.0,
    );
    context.fill().expect("fill application titlebar");
    let title = ["Browser", "Terminal", "Notes", "Files"][index % 4];
    draw_text(
        context,
        title,
        rect.x as f64 + 18.0,
        rect.y as f64 + 30.0,
        tokens::TYPE_BODY,
        tokens::TEXT,
        true,
    );

    let content_x = rect.x as f64 + 20.0;
    let content_y = rect.y as f64 + 72.0;
    match index % 3 {
        0 => {
            draw_text(
                context,
                "Project dashboard",
                content_x,
                content_y,
                tokens::TYPE_HEADLINE,
                tokens::TEXT,
                true,
            );
            for row in 0..4 {
                let y = content_y + 30.0 + row as f64 * 30.0;
                rounded_rect(
                    context,
                    content_x,
                    y,
                    (rect.width as f64 * 0.62).max(80.0),
                    12.0,
                    6.0,
                );
                if row as u64 == revision % 4 {
                    tokens::ACCENT.set(context);
                } else {
                    tokens::BORDER.set(context);
                }
                context.fill().expect("fill browser content");
            }
        }
        1 => {
            for row in 0..6 {
                draw_text(
                    context,
                    &format!(
                        "outpost  {:02}  workspace event {}",
                        row + 1,
                        revision % 100
                    ),
                    content_x,
                    content_y + row as f64 * 25.0,
                    tokens::TYPE_BODY_SMALL,
                    if row == 5 {
                        tokens::ACCENT
                    } else {
                        tokens::TEXT_MUTED
                    },
                    false,
                );
            }
        }
        _ => {
            draw_text(
                context,
                "Today",
                content_x,
                content_y,
                tokens::TYPE_HEADLINE,
                tokens::TEXT,
                true,
            );
            for row in 0..5 {
                let y = content_y + 32.0 + row as f64 * 34.0;
                tokens::TEXT_MUTED.set(context);
                context.rectangle(content_x, y, (rect.width as f64 * 0.55).max(70.0), 3.0);
                context.fill().expect("fill note line");
            }
        }
    }
}

fn draw_empty_state(
    context: &Context,
    area: Rect,
    workspace: &outpost_experience_model::Workspace,
) {
    draw_text(
        context,
        &format!("{} is ready", workspace.name),
        area.x as f64 + 80.0,
        area.y as f64 + 180.0,
        tokens::TYPE_HERO,
        tokens::TEXT,
        true,
    );
    for (index, label) in ["Open an application", "Open a file", "Find something"]
        .iter()
        .enumerate()
    {
        let x = area.x as f64 + 80.0 + index as f64 * 310.0;
        rounded_rect(context, x, 230.0, 280.0, 150.0, tokens::RADIUS_MEDIUM);
        tokens::SURFACE_RAISED.set(context);
        context.fill_preserve().expect("fill empty action");
        tokens::BORDER.set(context);
        context.stroke().expect("stroke empty action");
        draw_text(
            context,
            label,
            x + 28.0,
            320.0,
            tokens::TYPE_TITLE,
            tokens::TEXT,
            true,
        );
    }
}

fn draw_state(context: &Context, area: Rect, state: SurfaceState) {
    match state {
        SurfaceState::Normal | SurfaceState::Active | SurfaceState::Empty => {}
        SurfaceState::Modal => {
            tokens::SCRIM.set(context);
            context.rectangle(
                area.x as f64,
                area.y as f64,
                area.width as f64,
                area.height as f64,
            );
            context.fill().expect("fill modal scrim");
            let width = 440.0;
            let height = 210.0;
            let x = area.x as f64 + (area.width as f64 - width) / 2.0;
            let y = (area.height as f64 - height) / 2.0;
            rounded_rect(context, x, y, width, height, tokens::RADIUS_MEDIUM);
            tokens::SURFACE_RAISED.set(context);
            context.fill_preserve().expect("fill modal");
            tokens::BORDER.set(context);
            context.stroke().expect("stroke modal");
            draw_text(
                context,
                "Keep this Workspace open?",
                x + 30.0,
                y + 65.0,
                tokens::TYPE_DIALOG_TITLE,
                tokens::TEXT,
                true,
            );
            draw_text(
                context,
                "Your applications and work are preserved.",
                x + 30.0,
                y + 103.0,
                tokens::TYPE_BODY,
                tokens::TEXT_MUTED,
                false,
            );
            draw_text(
                context,
                "Cancel        Keep open",
                x + 175.0,
                y + 168.0,
                tokens::TYPE_LABEL,
                tokens::ACCENT,
                true,
            );
        }
        other => {
            let (heading, detail) = match other {
                SurfaceState::Offline => (
                    "Remote services are offline",
                    "Local applications and files still work.",
                ),
                SurfaceState::Error => (
                    "One application needs attention",
                    "Your other work is unaffected.",
                ),
                SurfaceState::Recovery => (
                    "Workspace state was preserved",
                    "Resume when you are ready.",
                ),
                _ => unreachable!(),
            };
            rounded_rect(
                context,
                area.x as f64 + 32.0,
                area.bottom() as f64 - 104.0,
                (area.width - 64) as f64,
                72.0,
                tokens::RADIUS_MEDIUM,
            );
            tokens::SURFACE_RAISED.set(context);
            context.fill_preserve().expect("fill status strip");
            state_color(other).set(context);
            context.set_line_width(tokens::STROKE_SELECTION);
            context.stroke().expect("stroke status strip");
            draw_text(
                context,
                heading,
                area.x as f64 + 56.0,
                area.bottom() as f64 - 66.0,
                tokens::TYPE_HEADING,
                tokens::TEXT,
                true,
            );
            draw_text(
                context,
                detail,
                area.x as f64 + 420.0,
                area.bottom() as f64 - 66.0,
                tokens::TYPE_BODY,
                tokens::TEXT_MUTED,
                false,
            );
        }
    }
}

fn floating_rects(area: Rect, count: usize) -> Vec<Rect> {
    (0..count)
        .map(|index| {
            let width = area.width * 3 / 5;
            let height = area.height * 3 / 5;
            let offset = index as i32 * 48;
            Rect::new(area.x + 54 + offset, area.y + 52 + offset, width, height)
        })
        .collect()
}

fn paint_surface(context: &Context, surface: &ImageSurface, destination: Rect) {
    context.save().expect("save paint transform");
    context.translate(destination.x as f64, destination.y as f64);
    context.scale(
        destination.width as f64 / FRAME_WIDTH as f64,
        destination.height as f64 / FRAME_HEIGHT as f64,
    );
    context
        .set_source_surface(surface, 0.0, 0.0)
        .expect("set authoritative Workspace framebuffer");
    context
        .paint()
        .expect("paint authoritative Workspace framebuffer");
    context.restore().expect("restore paint transform");
}

fn rounded_rect(context: &Context, x: f64, y: f64, width: f64, height: f64, radius: f64) {
    let radius = radius.min(width / 2.0).min(height / 2.0);
    context.new_sub_path();
    context.arc(x + width - radius, y + radius, radius, -PI / 2.0, 0.0);
    context.arc(
        x + width - radius,
        y + height - radius,
        radius,
        0.0,
        PI / 2.0,
    );
    context.arc(x + radius, y + height - radius, radius, PI / 2.0, PI);
    context.arc(x + radius, y + radius, radius, PI, PI * 1.5);
    context.close_path();
}

fn draw_text(
    context: &Context,
    text: &str,
    x: f64,
    y: f64,
    size: f64,
    color: tokens::Color,
    bold: bool,
) {
    color.set(context);
    FONT_FACES.with(|faces| context.set_font_face(if bold { &faces.1 } else { &faces.0 }));
    let mut options = FontOptions::new().expect("create deterministic font options");
    options.set_antialias(Antialias::Gray);
    options.set_hint_metrics(HintMetrics::Off);
    options.set_hint_style(HintStyle::None);
    context.set_font_options(&options);
    context.set_font_size(size);
    context.move_to(x, y);
    context.text_path(text);
    context.fill().expect("draw text");
}

fn state_label(state: SurfaceState) -> &'static str {
    match state {
        SurfaceState::Normal => "Ready",
        SurfaceState::Active => "Focused",
        SurfaceState::Empty => "Ready",
        SurfaceState::Offline => "Offline",
        SurfaceState::Modal => "Decision",
        SurfaceState::Error => "Attention",
        SurfaceState::Recovery => "Preserved",
    }
}

fn state_color(state: SurfaceState) -> tokens::Color {
    match state {
        SurfaceState::Normal | SurfaceState::Active | SurfaceState::Empty => tokens::SUCCESS,
        SurfaceState::Offline | SurfaceState::Modal => tokens::WARNING,
        SurfaceState::Error => tokens::ERROR,
        SurfaceState::Recovery => tokens::ACCENT,
    }
}
