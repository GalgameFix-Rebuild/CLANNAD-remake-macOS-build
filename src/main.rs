#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]
mod audio;
mod bindings;
mod fonts;
#[cfg(target_os = "macos")]
mod macos_resources;
mod render;
mod settings;
mod ui;
mod title_lettering;
mod window_size;
use anyhow::{Context, Result};
use clannad_remake::story::{OPENING_SHOTS, Scene};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use ui::{Action, Signal, Ui, View};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition},
    event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{CursorIcon, Fullscreen, ResizeDirection, Window, WindowId},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum WindowGrip {
    #[default]
    Content,
    Move,
    Resize(ResizeDirection),
}

impl WindowGrip {
    // AppKit provides resize and move hit testing on a normal decorated window.
    // winit's drag_resize_window() is unsupported on macOS.
    #[cfg(target_os = "macos")]
    fn at(_window: &Window, _position: PhysicalPosition<f64>) -> Self {
        Self::Content
    }

    #[cfg(not(target_os = "macos"))]
    fn at(window: &Window, position: PhysicalPosition<f64>) -> Self {
        if window.fullscreen().is_some() {
            return Self::Content;
        }
        let scale = window.scale_factor();
        let pos = position.to_logical::<f64>(scale);
        let size = window.inner_size().to_logical::<f64>(scale);
        const EDGE: f64 = 5.;
        const DRAG_BAND_HEIGHT: f64 = 32.;
        use ResizeDirection::*;
        let edge = match (
            pos.x < EDGE,
            pos.x >= size.width - EDGE,
            pos.y < EDGE,
            pos.y >= size.height - EDGE,
        ) {
            (true, _, true, _) => Some(NorthWest),
            (_, true, true, _) => Some(NorthEast),
            (true, _, _, true) => Some(SouthWest),
            (_, true, _, true) => Some(SouthEast),
            (true, _, _, _) => Some(West),
            (_, true, _, _) => Some(East),
            (_, _, true, _) => Some(North),
            (_, _, _, true) => Some(South),
            _ => None,
        };
        if let Some(direction) = edge
            && !window.is_maximized()
        {
            Self::Resize(direction)
        } else if pos.y < DRAG_BAND_HEIGHT {
            Self::Move
        } else {
            Self::Content
        }
    }

    fn cursor(self) -> CursorIcon {
        match self {
            Self::Content => CursorIcon::Default,
            Self::Move => CursorIcon::Grab,
            Self::Resize(direction) => direction.into(),
        }
    }
}

struct App {
    renderer: Option<render::Renderer>,
    ui: Ui,
    next_frame: Instant,
    smoke: bool,
    stage: usize,
    stage_started: Instant,
    smoke_position: String,
    error: Option<String>,
    #[cfg(target_os = "macos")]
    external_resource_error: bool,
    occluded: bool,
    font_ime: Option<[i32; 4]>,
    window_grip: WindowGrip,
    resize_direction: Option<ResizeDirection>,
    native_aspect: bool,
    consumed_window_press: bool,
    audio_setup: Option<ui::audio_setup::State>,
    background_import: audio::setup::BackgroundImport,
    awaiting_startup_title: bool,
    audio_config: std::path::PathBuf,
    force_original: bool,
    launch_actions: Vec<Action>,
    setup_smoke: Option<std::path::PathBuf>,
    setup_smoke_stage: u8,
    smoke_started: Instant,
}
impl App {
    fn setup_event(&mut self, event: &WindowEvent, events: &ActiveEventLoop) -> bool {
        let Some(setup) = &mut self.audio_setup else {
            return false;
        };
        match event {
            WindowEvent::KeyboardInput { .. } | WindowEvent::Ime(_) | WindowEvent::MouseWheel { .. }
                if self.awaiting_startup_title => {}
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(renderer) = &self.renderer {
                    setup.pointer(renderer.logical_pointer(position.x as f32, position.y as f32));
                    self.window_grip = WindowGrip::at(&renderer.window, *position);
                    renderer
                        .window
                        .set_cursor(if self.window_grip != WindowGrip::Content {
                            self.window_grip.cursor()
                        } else if setup.input_hover() {
                            CursorIcon::Text
                        } else if setup.button_hover() {
                            CursorIcon::Pointer
                        } else {
                            CursorIcon::Default
                        });
                }
            }
            WindowEvent::CursorLeft { .. } => {
                setup.pointer((-1., -1.));
                self.window_grip = WindowGrip::Content;
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if self.window_grip != WindowGrip::Content {
                    return false;
                }
                setup.mouse_down();
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                if self.consumed_window_press {
                    return false;
                }
                if setup.mouse_up() {
                    events.exit();
                }
            }
            WindowEvent::MouseInput { .. } => {}
            WindowEvent::ModifiersChanged(modifiers) => setup.modifiers(modifiers.state()),
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed && setup.key(&event.logical_key) {
                    events.exit();
                }
            }
            WindowEvent::Ime(Ime::Commit(text)) => setup.insert(text),
            WindowEvent::Ime(Ime::Preedit(text, _)) => setup.preedit(text.clone()),
            WindowEvent::Ime(Ime::Disabled) => setup.preedit(String::new()),
            WindowEvent::MouseWheel { delta, .. } => setup.wheel(match delta {
                MouseScrollDelta::LineDelta(_, y) => *y,
                MouseScrollDelta::PixelDelta(p) => (p.y / 30.) as f32,
            }),
            WindowEvent::Focused(focused) => {
                setup.focused(*focused);
                return false;
            }
            _ => return false,
        }
        true
    }
    fn signal(&mut self, signal: Signal, events: &ActiveEventLoop) {
        match signal {
            Signal::Quit => events.exit(),
            Signal::Fullscreen => {
                self.ui.settings.fullscreen = !self.ui.settings.fullscreen;
                self.ui.save_settings();
                self.apply_window_settings();
            }
            Signal::ApplyWindowSettings => self.apply_window_settings(),
            Signal::None => {}
        }
    }
    fn apply_window_settings(&mut self) {
        if let Some(renderer) = &self.renderer {
            let fullscreen = self.ui.settings.fullscreen;
            self.window_grip = WindowGrip::Content;
            self.resize_direction = None;
            renderer.window.set_cursor(CursorIcon::Default);
            renderer
                .window
                .set_fullscreen(fullscreen.then_some(Fullscreen::Borderless(None)));
        }
    }
    fn smoke_step(&mut self, events: &ActiveEventLoop) {
        if !self.smoke || self.stage_started.elapsed() < Duration::from_millis(650) {
            return;
        }
        match self.stage {
            0 => {
                self.ui.perform(Action::Jump("prologue.1000160".into()));
                assert_eq!(self.ui.engine.node().scene, Scene::Snow);
            }
            1 => {
                self.ui.perform(Action::Jump("hill.00040".into()));
            }
            2 => {
                self.ui.perform(Action::Jump("hill.00160".into()));
            }
            3 => {
                self.ui.perform(Action::Jump("hill.sigh".into()));
                assert!(self.ui.audio.speaking());
            }
            4 => {
                self.ui.perform(Action::Start(true));
            }
            5 => {
                self.ui.perform(Action::Jump("hill.nod".into()));
            }
            6 => {
                // Advance once per real frame. Tight-loop clicks cannot finish
                // a transition when the reading preference forbids skipping it.
                if self.ui.engine.node().id != "hill.question" {
                    self.ui.perform(Action::Advance);
                    return;
                }
                assert_eq!(self.ui.engine.node().id, "hill.question");
                assert!(self.ui.audio.speaking());
                self.smoke_position = self.ui.engine.node().id.clone();
                self.ui.save(1);
            }
            7 => {
                self.ui.perform(Action::Jump("hill.surprised".into()));
                assert_eq!(self.ui.engine.node().scene, Scene::NagisaD);
            }
            8 => {
                self.ui.perform(Action::Advance);
                self.ui.perform(Action::Advance);
                self.ui.load(1);
                assert_eq!(self.ui.engine.node().id, self.smoke_position);
            }
            9 => {
                self.ui.perform(Action::Jump("hill.breeze".into()));
                assert_eq!(self.ui.engine.node().scene, Scene::NagisaE);
                assert!(!self.ui.audio.speaking());
            }
            10 => {
                self.ui.perform(Action::Jump("hill.uphill".into()));
                assert_eq!(self.ui.engine.node().scene, Scene::Uphill);
                assert_eq!(self.ui.director.state.resource, "BG011");
            }
            11 => {
                self.ui.load(1);
                assert_eq!(self.ui.engine.node().id, self.smoke_position);
                self.ui.perform(Action::Open(View::History));
            }
            12 => {
                self.ui.perform(Action::Back);
                self.ui.perform(Action::Open(View::Settings));
            }
            13 => {
                self.ui.perform(Action::Back);
                self.ui.perform(Action::Rollback);
            }
            14 => {
                self.ui.perform(Action::Open(View::Scenes));
            }
            15 => {
                println!(
                    "SMOKE_OK shots=10 adapter={:?} audio={} node={}",
                    self.renderer.as_ref().unwrap().adapter_name,
                    self.ui.audio.available(),
                    self.ui.engine.node().id
                );
                events.exit();
            }
            _ => {}
        }
        if self.stage <= 10 {
            eprintln!(
                "SMOKE_SHOT stage={} scene={:?}",
                self.stage,
                self.ui.engine.node().scene
            );
        }
        self.stage += 1;
        self.stage_started = Instant::now();
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.renderer.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("CLANNAD")
            .with_decorations(cfg!(target_os = "macos"))
            .with_inner_size({
                let (width, height) = settings::WINDOW_SIZES[self.ui.settings.window_size];
                LogicalSize::new(width, height)
            })
            .with_fullscreen(
                self.ui
                    .settings
                    .fullscreen
                    .then_some(Fullscreen::Borderless(None)),
            )
            .with_min_inner_size(window_size::MIN_SIZE)
            .with_visible(false);
        let result = (|| -> Result<render::Renderer> {
            #[cfg(target_os = "linux")]
            let attributes = {
                // X11 reads the window icon; Wayland shells resolve the matching
                // desktop entry by app ID instead.
                const APP_ID: &str = "org.springhill.clannad-remake";
                let image = image::load_from_memory(include_bytes!("../assets/branding/app-icon.png"))
                    .context("decode Linux application icon")?
                    .thumbnail(256, 256)
                    .into_rgba8();
                let (width, height) = image.dimensions();
                let icon = winit::window::Icon::from_rgba(image.into_raw(), width, height)?;
                let attributes = attributes.with_window_icon(Some(icon));
                if winit::platform::x11::ActiveEventLoopExtX11::is_x11(events) {
                    winit::platform::x11::WindowAttributesExtX11::with_name(
                        attributes, APP_ID, "clannad-remake",
                    )
                } else {
                    winit::platform::wayland::WindowAttributesExtWayland::with_name(
                        attributes, APP_ID, "clannad-remake",
                    )
                }
            };
            let window = Arc::new(events.create_window(attributes)?);
            #[cfg(target_os = "linux")]
            if winit::platform::x11::ActiveEventLoopExtX11::is_x11(events) {
                match window_size::set_x11_aspect(&window) {
                    Ok(()) => self.native_aspect = true,
                    Err(error) => eprintln!("X11 window aspect hint: {error}"),
                }
            }
            pollster::block_on(render::Renderer::new(window, events))
        })();
        match result {
            Ok(renderer) => {
                if let Some(setup) = &mut self.audio_setup {
                    setup.set_window(Arc::clone(&renderer.window));
                }
                self.ui.set_available_fonts(renderer.font_families());
                // Decode/upload the scene library before starting real-time audio.
                if self.audio_setup.is_none() {
                    self.ui.start_audio();
                }
                eprintln!("Renderer: {}", renderer.adapter_name);
                self.ui.reset_frame_clock();
                renderer.window.set_visible(true);
                renderer.window.request_redraw();
                self.renderer = Some(renderer);
            }
            Err(error) => {
                #[cfg(target_os = "macos")]
                {
                    self.external_resource_error = error.downcast_ref::<
                        clannad_remake::resource_image::ExternalImageFailure
                    >().is_some();
                }
                self.error = Some(format!("{error:#}"));
                events.exit();
            }
        }
    }
    fn window_event(&mut self, events: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if self.setup_event(&event, events) {
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                drop(self.audio_setup.take());
                self.background_import = Default::default();
                events.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(r) = &mut self.renderer {
                    let size = if self.native_aspect {
                        size
                    } else {
                        window_size::constrain(&r.window, size, self.resize_direction)
                    };
                    r.resize(size.width, size.height);
                }
            }
            WindowEvent::Occluded(value) => {
                self.occluded = value;
                self.next_frame = Instant::now();
            }
            WindowEvent::Focused(focused) => {
                self.ui.audio.set_focused(focused);
                if !focused {
                    self.ui.blur_text_search();
                    self.ui.clear_held_inputs();
                    self.ui.finish_slider();
                    self.ui.set_settings_shift(false);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(r) = &self.renderer {
                    let pointer = r.logical_pointer(position.x as f32, position.y as f32);
                    let mut grip = WindowGrip::at(&r.window, position);
                    if grip == WindowGrip::Move && (self.ui.gallery_hit(pointer) || self.ui.timeline_header_hit(pointer)) {
                        grip = WindowGrip::Content;
                    }
                    if grip != self.window_grip {
                        r.window.set_cursor(grip.cursor());
                        self.window_grip = grip;
                    }
                    self.ui.pointer_moved(pointer);
                }
            }
            WindowEvent::CursorLeft { .. } => {
                if let Some(r) = &self.renderer
                    && self.window_grip != WindowGrip::Content
                {
                    r.window.set_cursor(CursorIcon::Default);
                }
                self.window_grip = WindowGrip::Content;
                self.ui.pointer_moved((-1., -1.));
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button,
                ..
            } => {
                if button == MouseButton::Left
                    && let Some(r) = &self.renderer
                {
                    self.resize_direction = None;
                    self.consumed_window_press = match self.window_grip {
                        _ if self.ui.is_fast_forwarding() => false,
                        WindowGrip::Move => r.window.drag_window().is_ok(),
                        WindowGrip::Resize(direction) => {
                            let started = r.window.drag_resize_window(direction).is_ok();
                            if started {
                                self.resize_direction = Some(direction);
                            }
                            started
                        }
                        WindowGrip::Content => false,
                    };
                    if self.consumed_window_press {
                        return;
                    }
                }
                self.ui.mouse_pressed(button);
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.ui.set_settings_shift(modifiers.state().shift_key())
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button,
                ..
            } => {
                if button == MouseButton::Left && std::mem::take(&mut self.consumed_window_press) {
                    self.resize_direction = None;
                    return;
                }
                let artwork = self
                    .renderer
                    .as_ref()
                    .map_or(&[][..], render::Renderer::presented_artwork);
                let signal = self.ui.mouse_released(button, artwork);
                self.signal(signal, events);
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let y = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) if self.ui.view == View::Timeline => (p.y / 60.) as f32,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32,
                };
                let signal = self.ui.wheel(y);
                self.signal(signal, events);
            }
            WindowEvent::Ime(Ime::Commit(text)) => self.ui.type_search_query(&text),
            WindowEvent::Ime(Ime::Preedit(text, _)) => self.ui.search_preedit(text),
            WindowEvent::Ime(Ime::Disabled) => self.ui.search_preedit(String::new()),
            WindowEvent::KeyboardInput { event, .. } => {
                let held = ui::HeldInput::Key(event.physical_key);
                if event.state == ElementState::Released {
                    if event.logical_key == Key::Named(NamedKey::Space) {
                        self.ui.release_gallery_space();
                    }
                    self.ui.release_input(held);
                    return;
                }
                if event.repeat
                    && !self.ui.text_search_active()
                    && !(matches!(self.ui.view, View::Settings | View::Fonts)
                        && matches!(
                            event.logical_key,
                            Key::Named(
                                NamedKey::ArrowLeft
                                    | NamedKey::ArrowRight
                                    | NamedKey::ArrowUp
                                    | NamedKey::ArrowDown
                                    | NamedKey::Home
                                    | NamedKey::End
                            )
                        ))
                {
                    return;
                }
                if !event.repeat
                    && let Some(name) = bindings::keyboard(&event.logical_key)
                    && self.ui.hold_skip_input(&name, held)
                {
                    return;
                }
                let signal = self.ui.key_pressed(&event.logical_key);
                self.signal(signal, events);
            }
            WindowEvent::RedrawRequested => {
                if self.audio_setup.is_none()
                    && let Some(error) = audio::take_source_failure()
                {
                    self.background_import = Default::default();
                    self.ui.clear_held_inputs();
                    self.ui.audio = audio::Audio::inactive();
                    self.audio_setup = Some(ui::audio_setup::State::recover(
                        self.audio_config.clone(),
                        self.force_original,
                        error,
                    ));
                    if let (Some(setup), Some(renderer)) = (&mut self.audio_setup, &self.renderer) {
                        setup.set_window(Arc::clone(&renderer.window));
                    }
                }
                if let Some(setup) = &mut self.audio_setup
                    && let Some(verified) = setup.poll()
                {
                    if self.setup_smoke.is_some() {
                        assert_eq!(self.setup_smoke_stage, 2);
                        assert_eq!(
                            audio::setup::remembered(&self.audio_config).unwrap().map(|s|s.original_directory),
                            verified.root
                        );
                        println!(
                            "SMOKE_AUDIO_SETUP_OK invalid_path=rejected auto_enter=verified remembered=verified"
                        );
                        self.setup_smoke = None;
                    }
                    let warning = setup.warning.take();
                    self.ui.artwork_directory(
                        verified
                            .root
                            .as_deref()
                            .or_else(|| setup.selected_directory()),
                    );
                    self.ui.resume_artwork();
                    self.background_import = audio::setup::install(verified);
                    self.audio_setup = None;
                    self.awaiting_startup_title = false;
                    for action in std::mem::take(&mut self.launch_actions) {
                        self.ui.perform(action);
                    }
                    self.ui.start_audio();
                    if let Some(warning) = warning {
                        self.ui.notify(warning);
                    }
                    self.stage_started = Instant::now();
                }
                let showing_setup = self.audio_setup.is_some() && !self.awaiting_startup_title;
                let frame = if let Some(setup) = &mut self.audio_setup && showing_setup {
                    let title = (self.ui.view == View::Title).then(|| self.ui.frame());
                    setup.frame(self.ui.settings.hd_art, title)
                } else {
                    self.ui.update();
                    self.ui.frame()
                };
                if let Some(renderer) = &mut self.renderer {
                    let text_rect = if self.awaiting_startup_title {
                        None
                    } else {
                        self.audio_setup.as_ref().map_or_else(
                            || self.ui.text_search_rect(),
                            ui::audio_setup::State::text_rect,
                        )
                    };
                    let ime_rect = text_rect.map(|[x, y, w, h]| {
                        let (scale, ox, oy) = renderer.geometry();
                        [ox + x * scale, oy + y * scale, w * scale, h * scale]
                            .map(|v| v.round() as i32)
                    });
                    if self.font_ime != ime_rect {
                        if self.font_ime.is_some() != ime_rect.is_some() {
                            renderer.window.set_ime_allowed(ime_rect.is_some());
                        }
                        if let Some([x, y, w, h]) = ime_rect {
                            renderer.window.set_ime_cursor_area(
                                winit::dpi::PhysicalPosition::new(x, y),
                                winit::dpi::PhysicalSize::new(w as u32, h as u32),
                            );
                        }
                        self.font_ime = ime_rect;
                    }
                    renderer
                        .window
                        .set_cursor_visible(self.audio_setup.is_some() || self.ui.cursor_visible());
                    match renderer.draw(&frame) {
                        Ok(true) => {}
                        Ok(false) => return,
                        Err(error) => {
                            #[cfg(target_os = "macos")]
                            {
                                self.external_resource_error = error.downcast_ref::<
                                    clannad_remake::resource_image::ExternalImageFailure
                                >().is_some();
                                // Match normal close autosave rules; inspection
                                // does not replace the player's continue slot.
                                if self.external_resource_error && !self.smoke {
                                    self.ui.autosave_on_exit();
                                }
                            }
                            self.error = Some(format!("{error:#}"));
                            events.exit();
                            return;
                        }
                    }
                    if self.audio_setup.is_none()
                        && (self.ui.view != View::Title || self.ui.title_menu_ready())
                        && let Some(message) = self.background_import.after_present(&self.audio_config)
                    {
                        self.ui.notify(message);
                    }
                    if self.awaiting_startup_title && self.ui.title_menu_ready() {
                        self.awaiting_startup_title = false;
                        if self.setup_smoke.is_some() {
                            println!("SMOKE_TITLE_MENU_PRESENTED");
                        }
                    }
                }
                if showing_setup
                    && let (Some(root), Some(setup)) = (&self.setup_smoke, &mut self.audio_setup)
                {
                    if self.setup_smoke_stage == 0
                        && self.stage_started.elapsed() > Duration::from_millis(650)
                    {
                        println!("SMOKE_AUDIO_SETUP_CARD_PRESENTED");
                        setup.set_input(
                            self.audio_config
                                .with_extension("missing-installation")
                                .to_string_lossy()
                                .into_owned(),
                        );
                        setup.check_path();
                        self.setup_smoke_stage = 1;
                    } else if self.setup_smoke_stage == 1 && !setup.checking() {
                        assert!(setup.failed());
                        setup.set_input(root.to_string_lossy().into_owned());
                        setup.check_path();
                        self.setup_smoke_stage = 2;
                    }
                }
                if self.audio_setup.is_none() {
                    self.smoke_step(events);
                }
                self.next_frame = Instant::now() + self.frame_interval();
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if self.smoke && self.smoke_started.elapsed() > Duration::from_secs(60) {
            self.error = Some("游戏烟雾测试超时，已退出，避免测试进程持续运行。".into());
            events.exit();
            return;
        }
        if self.occluded {
            events.set_control_flow(ControlFlow::Wait);
            return;
        }
        if Instant::now() >= self.next_frame {
            if let Some(renderer) = &self.renderer {
                renderer.window.request_redraw();
            }
            self.next_frame = Instant::now() + self.frame_interval();
        }
        events.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
    }

    fn exiting(&mut self, _events: &ActiveEventLoop) {
        // AppKit's Quit / Cmd+Q can end the event loop without a
        // CloseRequested event. All ordinary exit paths save here once.
        // Renderer failures retain their separate recovery policy above.
        if !self.smoke && self.error.is_none() {
            self.ui.autosave_on_exit();
        }
    }
}
impl App {
    fn frame_interval(&self) -> Duration {
        Duration::from_millis(if self.ui.settings.reduce_cpu { 33 } else { 16 })
    }
}
fn main() -> Result<()> {
    #[cfg(target_os = "macos")]
    if std::env::args_os().any(|arg| arg == "--resource-descriptors") {
        clannad_remake::asset_data::manifest::write_external_inventory(
            std::io::stdout().lock(),
            clannad_remake::assets::CHAPTER_ART.iter().map(|art| art.bytes),
        )?;
        return Ok(());
    }
    if std::env::args().any(|arg| arg == "--audio-policy") {
        println!(
            "{{\"schema\":1,\"policy\":\"CLANNAD_AUDIO_POLICY_EXTERNAL_ORIGINAL_V1\",\"original_audio_embedded\":false,\"local_audio_directory\":\"assets/audio\"}}"
        );
        return Ok(());
    }
    if std::env::args().any(|arg| arg == "--version" || arg == "-V") {
        println!("CLANNAD {} — {}", env!("CARGO_PKG_VERSION"), env!("CARGO_PKG_AUTHORS"));
        return Ok(());
    }
    let arguments: Vec<_> = std::env::args_os().collect();
    let original_directory = if let Some(position) = arguments.iter().position(|a| a == "--original-audio") {
        let path = arguments.get(position + 1).context("--original-audio 后需要原版游戏目录")?;
        anyhow::ensure!(!path.to_string_lossy().starts_with("--"), "--original-audio 后需要原版游戏目录");
        Some(std::path::PathBuf::from(path))
    } else { None };
    let check_original = arguments.iter().any(|a| a == "--check-original-audio");
    let force_original = check_original || arguments.iter().any(|a| a == "--force-original-audio");
    if check_original || arguments.iter().any(|a| a == "--check-audio-playback") {
        audio::configure_sources(original_directory.clone(), force_original)?;
    }
    if check_original {
        return audio::check_original_audio();
    }
    if arguments.iter().any(|a| a == "--check-audio-playback") {
        return audio::check_audio_playback();
    }
    if arguments.iter().any(|a| a == "--check-audio-setup") {
        return audio::setup::check_headless(original_directory, force_original);
    }
    #[cfg(target_os = "macos")]
    if !macos_resources::select_and_configure(&arguments)? {
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    render::hd_art::start_restore();
    let smoke = std::env::args().any(|a| a == "--smoke-test");
    anyhow::ensure!(
        !(std::env::args().any(|a| a == "--x11") && std::env::args().any(|a| a == "--wayland")),
        "请只选择一种 Linux 窗口后端：--x11 或 --wayland"
    );
    let save_dir = if smoke {
        std::env::temp_dir().join(format!("clannad-runtime-smoke-{}", std::process::id()))
    } else {
        clannad_remake::persistence::save_directory()?
    };
    let mut ui = Ui::new(save_dir.clone())?;
    let audio_config = save_dir.join("audio-sources.json");
    let show_audio_setup = arguments.iter().any(|a| a == "--setup-original-audio");
    // Explicit arguments, existing choices and imports take precedence.
    // Only first-time portable testing discovers adjacent original data.
    // Do not change the signed .app or skip any audio availability checks.
    #[cfg(target_os = "macos")]
    let original_directory = original_directory.or_else(|| {
        if smoke || show_audio_setup
            || !matches!(audio::setup::remembered(&audio_config), Ok(None))
            || audio::setup::startup_directory(None).is_some()
        {
            return None;
        }
        std::env::current_exe().ok().as_deref()
            .and_then(audio::setup::adjacent_original_directory)
    });
    let setup_smoke = if smoke && show_audio_setup {
        original_directory.clone()
    } else {
        None
    };
    let remembered_art_root = audio::setup::remembered(&audio_config)
        .ok()
        .flatten()
        .map(|s| s.original_directory);
    ui.artwork_directory(
        original_directory
            .as_deref()
            .or(remembered_art_root.as_deref()),
    );
    let audio_setup = Some(ui::audio_setup::State::new(
        audio_config.clone(),
        original_directory,
        force_original,
        show_audio_setup,
    ));
    let mut launch_actions = Vec::new();
    if std::env::args().any(|a| a == "--preview") {
        launch_actions.push(Action::Start(true));
    }
    if std::env::args().any(|a| a == "--timeline") {
        launch_actions.push(Action::Open(View::Timeline));
    }
    if std::env::args().any(|a| a == "--gallery") {
        launch_actions.push(Action::Open(View::Scenes));
    }
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--verbose-audio") {
        ui.enable_verbose_audio_diagnostics();
    }
    if let Some(position) = args.iter().position(|a| a == "--calendar") {
        let day = args
            .get(position + 1)
            .context("--calendar 后需要四位日期，例如 0428")?;
        launch_actions.push(Action::Calendar(day.clone()));
    }
    if let Some(position) = args.iter().position(|a| a == "--shot") {
        let key = args.get(position + 1).context("--shot 后需要场景名称")?;
        let node = OPENING_SHOTS
            .iter()
            .find(|(name, _, _)| name == key)
            .map(|(_, _, node)| node.to_string())
            .or_else(|| {
                ui.engine
                    .story
                    .nodes
                    .iter()
                    .find(|n| n.id == *key)
                    .map(|n| n.id.clone())
            })
            .context("未知场景，可用开场场景名称或剧情节点编号")?;
        launch_actions.push(Action::Jump(node));
    }
    let mut builder = EventLoop::builder();
    #[cfg(target_os = "linux")]
    if std::env::args().any(|a| a == "--x11") {
        use winit::platform::x11::EventLoopBuilderExtX11;
        builder.with_x11();
    }
    #[cfg(target_os = "linux")]
    if std::env::args().any(|a| a == "--wayland") {
        use winit::platform::wayland::EventLoopBuilderExtWayland;
        builder.with_wayland();
    }
    let event_loop = builder.build().context("无法创建桌面窗口事件循环")?;
    let mut app = App {
        renderer: None,
        ui,
        next_frame: Instant::now(),
        smoke,
        stage: 0,
        stage_started: Instant::now(),
        smoke_position: String::new(),
        error: None,
        #[cfg(target_os = "macos")]
        external_resource_error: false,
        occluded: false,
        font_ime: None,
        window_grip: WindowGrip::Content,
        resize_direction: None,
        native_aspect: false,
        consumed_window_press: false,
        audio_setup,
        background_import: Default::default(),
        awaiting_startup_title: true,
        audio_config,
        force_original: force_original || show_audio_setup,
        launch_actions,
        setup_smoke,
        setup_smoke_stage: 0,
        smoke_started: Instant::now(),
    };
    event_loop.run_app(&mut app)?;
    drop(app.audio_setup.take());
    drop(app.background_import);
    if smoke {
        let _ = std::fs::remove_dir_all(save_dir);
    }
    if let Some(error) = app.error {
        #[cfg(target_os = "macos")]
        if app.external_resource_error && !smoke {
            macos_resources::report_runtime_failure(&error);
        }
        anyhow::bail!(error)
    }
    Ok(())
}
