use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use cat_core::{CatWorld, GlobalInput, tr, tr_format};
#[cfg(target_os = "macos")]
use cat_render::CatRenderer;
use cat_render::{DotStyle, SkinSource};
#[cfg(target_os = "windows")]
mod audio;
#[cfg(windows)]
mod ball_ui;
#[cfg(target_os = "windows")]
mod layered;
#[cfg(windows)]
mod nest;
#[cfg(windows)]
mod toy;
#[cfg(windows)]
mod visits;
#[cfg(target_os = "windows")]
mod volume;
use crossbeam_channel::{Receiver, Sender, unbounded};
use tracing::{info, warn};
use winit::{
    application::ApplicationHandler,
    dpi::{PhysicalPosition, PhysicalSize},
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowAttributes, WindowId, WindowLevel},
};

use crate::config::AppConfig;
use crate::tray::{TrayCommand, TrayController};

#[cfg(target_os = "macos")]
mod macos_display;

#[cfg(target_os = "windows")]
#[derive(Default)]
struct FrameClock {
    previous: Option<(cat_core::CatAction, bool, bool)>,
    last: Option<Instant>,
    pos: (f32, f32),
    phase: usize,
    low: bool,
    fast: bool,
    idle_motion: bool,
}
#[cfg(target_os = "windows")]
impl FrameClock {
    fn due(&mut self, s: &cat_core::RenderState, now: Instant, force: bool) -> bool {
        use cat_core::CatAction::*;
        let key = (s.action, s.show_cat, s.show_dot);
        let changed = self.previous != Some(key);
        let elapsed = self
            .last
            .map_or(1., |last| now.duration_since(last).as_secs_f32());
        let phase = (s.action_progress * 30.) as usize;
        let moving = s.cursor_pos != self.pos;
        let visible = s.show_cat || s.show_dot;
        let draw = force
            || changed
            || visible
                && ((s.ripples.iter().any(Option::is_some))
                    || match s.action {
                        Sleep => moving || phase != self.phase,
                        _ if self.fast
                            && !self.low
                            && (self.idle_motion || moving || !matches!(s.action, Sit | Idle)) =>
                        {
                            true
                        }
                        Sit | Idle if !moving && s.anim_time > 0.4 => {
                            elapsed >= if self.low { 0.19 } else { 0.079 }
                        }
                        LieDown => elapsed >= 0.047,
                        PawLeft | PawRight | PawBoth | SpinFall | Purr360 | Roll => true,
                        _ => elapsed >= 0.030,
                    });
        if draw {
            self.last = Some(now);
            self.previous = Some(key);
            self.pos = s.cursor_pos;
            self.phase = phase;
        }
        draw
    }
}

#[cfg(windows)]
#[derive(Default)]
struct LoadingTrigger {
    opened: bool,
    busy_since: Option<Instant>,
    automatic: bool,
}
#[cfg(windows)]
impl LoadingTrigger {
    fn update(
        &mut self,
        now: Instant,
        busy: bool,
        state: &cat_core::RenderState,
    ) -> Option<GlobalInput> {
        use cat_core::CatAction::*;
        if !state.has_cursor || !state.show_cat {
            self.busy_since = None;
            self.automatic = false;
            return None;
        }
        let first = !self.opened;
        self.opened = true;
        let eligible = matches!(state.action, Idle | Sit | Sleep | LieDown);
        if !busy {
            self.busy_since = None;
            if std::mem::take(&mut self.automatic) && state.action == Loading {
                return Some(GlobalInput::Loading(false));
            }
        }
        if first && state.action == Idle {
            return Some(GlobalInput::Loading(true));
        }
        if !busy {
            return None;
        }
        if !eligible {
            if state.action != Loading {
                self.busy_since = None;
                self.automatic = false;
            }
            return None;
        }
        let since = *self.busy_since.get_or_insert(now);
        if now.duration_since(since) >= Duration::from_millis(160) {
            self.automatic = true;
            return Some(GlobalInput::Loading(true));
        }
        None
    }
}

struct WinMacApp {
    #[cfg(windows)]
    visits: visits::Visits,
    config: AppConfig,
    config_path: Option<PathBuf>,
    world: CatWorld,
    dot_style: DotStyle,
    input_tx: Sender<GlobalInput>,
    input_rx: Receiver<GlobalInput>,

    window: Option<Arc<Window>>,
    #[cfg(target_os = "macos")]
    renderer: Option<CatRenderer<'static>>,
    #[cfg(target_os = "windows")]
    renderer: Option<layered::Overlay>,
    #[cfg(target_os = "windows")]
    loading: LoadingTrigger,
    #[cfg(windows)]
    frame_clock: FrameClock,
    #[cfg(windows)]
    toy: toy::Toy,
    #[cfg(windows)]
    nest: nest::Nest,
    #[cfg(windows)]
    groom_preview: Option<Instant>,
    #[cfg(windows)]
    hotkey_active: bool,
    #[cfg(windows)]
    preferences: Option<Receiver<[u8; 3]>>,
    #[cfg(target_os = "windows")]
    monitor: Option<volume::Monitor>,
    #[cfg(target_os = "windows")]
    audio: audio::Audio,
    #[cfg(target_os = "windows")]
    test_start: Option<Instant>,
    #[cfg(target_os = "windows")]
    replay: Option<Instant>,
    pending_frame: bool,
    reveal_at: Option<(Instant, u8)>,
    delays: Option<(u64, u64)>,
    bridge: Option<crossbeam_channel::Receiver<String>>,
    tray: Option<TrayController>,
    #[cfg(target_os = "windows")]
    window_origin_logical: (f32, f32),
    #[cfg(target_os = "macos")]
    active_display: Option<macos_display::Display>,
    scale_factor: f32,
    last_tick: Instant,
    next_tick: Option<(Instant, Duration)>,
    variant: u8,
    toy_variant: u8,
    rebound: Option<f32>,

    #[cfg(target_os = "macos")]
    _mac_monitor: Option<macos_native::GlobalMouseMonitor>,
}

fn next_frame(was: Option<(Instant, Duration)>, now: Instant, step: Duration) -> Instant {
    if let Some((due, prev)) = was {
        if prev == step {
            if now < due {
                return due;
            }
            let next = due + step;
            // Drop missed frames instead of asking for a burst of catch-up paints.
            if next > now {
                return next;
            }
        }
    }
    now + step
}
impl WinMacApp {
    #[cfg(windows)]
    fn extensions(&mut self, v: &serde_json::Value) {
        self.variant = v["pet_variant"].as_u64().unwrap_or(0).min(25) as u8;
        self.nest.configure(
            v["room_size"].as_u64().unwrap_or(80).clamp(50, 120) as u8,
            self.variant,
        );
        self.toy_variant = v["toy_variant"].as_u64().unwrap_or(0).min(8) as u8;
        self.visits.adaptive = v["adaptive"].as_bool().unwrap_or(false);
        self.visits.enabled = v["world"].as_bool().unwrap_or(false);
        self.rebound = Some(match v["extras"]["bounce"].as_i64() {
            Some(0) => 0.32,
            Some(2) => 0.93,
            _ => 0.68,
        });
        self.frame_clock.idle_motion = v["extras"]["idle_motion"].as_i64() == Some(1);
    }
    fn new(config: AppConfig, config_path: Option<PathBuf>) -> Self {
        #[cfg(windows)]
        let config = english_default(config);
        let (input_tx, input_rx) = unbounded();
        let mut world = CatWorld::new(config.to_physics_params());
        world.show_cat = config.display.show_cat;
        world.dot_mode = config.resolved_dot_mode();
        world.coat = config.resolved_coat();
        let dot_style = config.to_dot_style();
        Self {
            config,
            config_path,
            world,
            dot_style,
            input_tx,
            input_rx,
            window: None,
            renderer: None,
            #[cfg(target_os = "windows")]
            loading: LoadingTrigger::default(),
            #[cfg(windows)]
            frame_clock: FrameClock::default(),
            #[cfg(windows)]
            visits: Default::default(),
            #[cfg(windows)]
            toy: Default::default(),
            #[cfg(windows)]
            nest: Default::default(),
            #[cfg(windows)]
            groom_preview: None,
            #[cfg(windows)]
            hotkey_active: false,
            #[cfg(windows)]
            preferences: None,
            #[cfg(target_os = "windows")]
            monitor: None,
            #[cfg(target_os = "windows")]
            audio: audio::Audio::default(),
            #[cfg(target_os = "windows")]
            test_start: std::env::var_os("CAT_TEST_10S").map(|_| Instant::now()),
            #[cfg(target_os = "windows")]
            replay: (crate::benchmark() || std::env::var_os("CAT_ECO_REPLAY").is_some())
                .then(Instant::now),
            pending_frame: false,
            reveal_at: None,
            delays: None,
            bridge: if crate::managed() {
                let (tx, rx) = crossbeam_channel::unbounded();
                std::thread::spawn(move || {
                    for line in std::io::stdin().lines().map_while(Result::ok) {
                        if tx.send(line).is_err() {
                            return;
                        }
                    }
                    let _ = tx.send("quit".to_string());
                });
                Some(rx)
            } else {
                None
            },
            tray: None,
            #[cfg(target_os = "windows")]
            window_origin_logical: (0.0, 0.0),
            #[cfg(target_os = "macos")]
            active_display: None,
            scale_factor: 1.0,
            last_tick: Instant::now(),
            next_tick: None,
            variant: 0,
            toy_variant: 0,
            rebound: None,
            #[cfg(target_os = "macos")]
            _mac_monitor: None,
        }
    }

    fn reload_config(&mut self) {
        let (reloaded, path) = AppConfig::load(self.config_path.as_deref());
        self.config_path = path;
        #[cfg(windows)]
        let reloaded = english_default(reloaded);
        self.apply_options(reloaded);
    }
    fn apply_options(&mut self, reloaded: AppConfig) {
        cat_core::i18n::set_locale(reloaded.display.language.resolve());
        self.config = reloaded;
        self.world.params = self.config.to_physics_params();
        self.world.set_scale(self.world.params.cat_scale);
        self.world.show_cat = self.config.display.show_cat;
        self.world.dot_mode = self.config.resolved_dot_mode();
        self.world.coat = self.config.resolved_coat();
        self.dot_style = self.config.to_dot_style();
        if let Some(renderer) = self.renderer.as_mut() {
            let base_dir = self.config_path.as_deref().and_then(Path::parent);
            renderer.reload_skin(self.config.load_skin(base_dir));
        }
        if let Some(tray) = self.tray.as_ref() {
            tray.set_active_coat(self.world.coat);
            #[cfg(windows)]
            if let Some(t) = self.tray.as_ref() {
                t.ball_visible(self.config.skin.ball[0] < 5);
            }
            tray.set_active_dot_mode(self.world.dot_mode);
            tray.set_active_language(self.config.display.language, self.world.params.cat_scale);
        }
    }

    fn poll_platform_input(&mut self) {
        #[cfg(target_os = "windows")]
        if let Some(start) = self.replay {
            let t = start
                .elapsed()
                .as_secs_f32()
                .min(if crate::benchmark() { 4. } else { 8. });
            self.world.push_input(GlobalInput::PointerMove {
                x: 600. + 270. * (t * 3.).sin(),
                y: 380. + 140. * (t * 4.).cos(),
            });
            return;
        }
        // Deliver the event's own position before its button state, even
        // when a click and the crossing land in the same redraw interval.
        while let Ok(input) = self.input_rx.try_recv() {
            #[cfg(windows)]
            if !matches!(input, GlobalInput::PointerMove { .. }) {
                self.nest.input = true;
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.swim_input(input);
                }
                if self.world.show_cat && cat_render::layer::reef::marine(self.variant)
                    && let GlobalInput::MouseDown(button) = input {
                    self.audio.aquatic(button == cat_core::MouseButton::Right);
                }
            }
            match input {
                GlobalInput::PointerMove { x, y } => self.pointer_moved(x, y),
                #[cfg(windows)]
                GlobalInput::MouseUp(cat_core::MouseButton::Left) => {
                    if let Some(renderer) = self.renderer.as_ref() {
                        renderer.release_yarn();
                    }
                    self.world
                        .push_input(GlobalInput::MouseUp(cat_core::MouseButton::Left));
                }
                other => self.world.push_input(other),
            }
        }
        #[cfg(target_os = "macos")]
        let pos = macos_native::query_cursor_top_left_logical();
        #[cfg(target_os = "windows")]
        let pos = windows_native::query_cursor_physical();
        if let Some((x, y)) = pos {
            self.pointer_moved(x, y);
        }
    }

    #[cfg(target_os = "windows")]
    fn pointer_moved(&mut self, x: f32, y: f32) {
        self.world.push_input(GlobalInput::PointerMove {
            x: x / self.scale_factor - self.window_origin_logical.0,
            y: y / self.scale_factor - self.window_origin_logical.1,
        });
    }

    #[cfg(target_os = "macos")]
    fn pointer_moved(&mut self, x: f32, y: f32) {
        let Some(hit) = macos_display::at(x, y) else {
            return;
        };
        let (Some(window), Some(renderer)) = (&self.window, &mut self.renderer) else {
            return;
        };
        let display = hit.display;
        let (x, y) = hit.local;
        // A single transparent window and Metal surface follow the active
        // screen. Avoid a virtual desktop texture spanning different DPIs.
        macos_native::fit_overlay(window, display.frame);
        self.scale_factor = display.scale;
        let (width, height) = display.pixel_size();
        renderer.resize(width, height, display.scale);
        let (left, top, w, h) = hit.safe_area;
        renderer.set_safe_area(left, top, w, h);

        if self.active_display != Some(display) {
            self.active_display = Some(display);
            let (w, h) = renderer.viewport_logical();
            self.world.switch_screen(w, h, x, y);
            renderer.reset_motion();
        } else {
            self.world.push_input(GlobalInput::PointerMove { x, y });
        }
    }
}

impl ApplicationHandler for WinMacApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let monitor = event_loop
            .primary_monitor()
            .or_else(|| event_loop.available_monitors().next());
        let (pos, size, _scale) = match monitor {
            Some(m) => (m.position(), m.size(), m.scale_factor() as f32),
            None => (
                PhysicalPosition::new(0, 0),
                PhysicalSize::new(1920, 1080),
                1.0,
            ),
        };

        #[allow(unused_mut)]
        let mut attrs = WindowAttributes::default()
            .with_title("cat-cursor")
            .with_transparent(cfg!(target_os = "macos"))
            .with_visible(cfg!(target_os = "macos"))
            .with_decorations(false)
            .with_resizable(false)
            .with_window_level(WindowLevel::AlwaysOnTop)
            .with_position(pos)
            .with_inner_size(if cfg!(target_os = "windows") {
                PhysicalSize::new(1, 1)
            } else {
                size
            })
            .with_active(false);

        #[cfg(target_os = "macos")]
        {
            use winit::platform::macos::WindowAttributesExtMacOS;
            attrs = attrs.with_has_shadow(false);
        }

        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(err) => {
                warn!(%err, "{}", tr!(
                    "创建透明悬浮窗口失败",
                    "透明なオーバーレイウィンドウを作成できませんでした",
                    "Could not create the transparent overlay window",
                ));
                event_loop.exit();
                return;
            }
        };

        if let Err(err) = window.set_cursor_hittest(false) {
            warn!(%err, "{}", tr!(
                "set_cursor_hittest(false) 调用失败",
                "set_cursor_hittest(false) の呼び出しに失敗しました",
                "The call to set_cursor_hittest(false) failed",
            ));
        }

        self.scale_factor = window.scale_factor() as f32;
        #[cfg(target_os = "windows")]
        {
            self.window_origin_logical = (
                pos.x as f32 / self.scale_factor,
                pos.y as f32 / self.scale_factor,
            );
            windows_native::configure_overlay_window(&window);
        }

        #[cfg(target_os = "macos")]
        {
            macos_native::configure_overlay_window(&window);
            self._mac_monitor = Some(macos_native::GlobalMouseMonitor::install(
                self.input_tx.clone(),
            ));
        }

        #[cfg(target_os = "windows")]
        if self.replay.is_none() {
            self.monitor = Some(volume::Monitor::start());
            event_loop.listen_device_events(winit::event_loop::DeviceEvents::Never);
            if !windows_native::register_mouse(&window) {
                warn!("Mouse registration failed. Only cursor position is available.");
            }
        }

        let inner = size;
        #[cfg(target_os = "windows")]
        {
            let base = self.config_path.as_deref().and_then(Path::parent);
            let mut renderer = layered::Overlay::new(
                Arc::clone(&window),
                (size.width.max(1) as i32, size.height.max(1) as i32),
                if crate::benchmark() {
                    (-24000, -24000)
                } else {
                    (pos.x, pos.y)
                },
                self.scale_factor,
                self.config.load_skin(base),
            );
            // Commit a transparent frame before the window can ever appear.
            if let Err(err) = renderer.render(
                &self.world.snapshot(),
                &self.dot_style,
                self.world.params.cat_scale,
            ) {
                warn!(%err,"Initial layered presentation failed");
                event_loop.exit();
                return;
            }
            self.renderer = Some(renderer);
            // Keep the message target transparent and independent from the pet visual.
            window.set_outer_position(PhysicalPosition::new(-24000, -24000));
            window.set_visible(true);
            windows_native::configure_overlay_window(&window);
            window.request_redraw();
        }
        #[cfg(target_os = "macos")]
        {
            let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
            let surface = match instance.create_surface(Arc::clone(&window)) {
                Ok(s) => s,
                Err(err) => {
                    warn!(%err, "{}", tr!(
                        "创建 wgpu 表面失败",
                        "wgpu サーフェスを作成できませんでした",
                        "Could not create the wgpu surface",
                    ));
                    event_loop.exit();
                    return;
                }
            };

            let base_dir = self.config_path.as_deref().and_then(Path::parent);
            let skin = self.config.load_skin(base_dir);
            let inner = window.inner_size();
            match CatRenderer::new(
                &instance,
                surface,
                inner.width.max(1),
                inner.height.max(1),
                self.scale_factor,
                skin,
            ) {
                Ok(renderer) => self.renderer = Some(renderer),
                Err(err) => {
                    warn!(%err, "{}", tr!(
                        "初始化渲染器失败",
                        "レンダラーを初期化できませんでした",
                        "Could not initialize the renderer",
                    ));
                    event_loop.exit();
                    return;
                }
            }
        }
        if !crate::managed() {
            self.tray = Some(TrayController::try_new(
                self.world.coat,
                self.world.dot_mode,
                self.world.params.cat_scale,
                self.config.display.language,
            ));
            #[cfg(windows)]
            #[cfg(windows)]
            if let Some(t) = self.tray.as_ref() {
                t.ball_visible(self.config.skin.ball[0] < 5);
            }
            #[cfg(windows)]
            if let Some(t) = &self.tray {
                {
                    t.refresh_options(
                        self.config.skin.groom_seconds,
                        self.world.show_cat,
                        self.hotkey_active,
                    );
                    t.set_low_power(self.config.skin.low_power);
                }
            }
            if !self.tray.as_ref().is_some_and(TrayController::available) {
                crate::startup::notify("Could not create the tray icon. Please restart the app.");
                event_loop.exit();
                return;
            }
        }
        self.window = Some(window);
        self.last_tick = Instant::now();
        info!(
            width = inner.width,
            height = inner.height,
            scale = self.scale_factor,
            "{}",
            tr!(
                "cat-cursor 透明置顶穿透窗口已启动",
                "cat-cursor のクリックを透過する最前面ウィンドウを表示しました",
                "Opened the always-on-top, click-through cat-cursor overlay"
            )
        );
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            // AppKit delivers pending geometry events after setFrame. On macOS
            // the current NSScreen geometry is applied together at redraw.
            // Windows positions the cropped bitmap each frame. Its bounds are
            // independent of the full monitor used by the physics controller.
            WindowEvent::RedrawRequested => {
                #[cfg(target_os = "windows")]
                if let Some(renderer) = self.renderer.as_ref() {
                    let (width, height) = renderer.viewport_logical();
                    self.world.set_bounds(width, height);
                }
                #[cfg(windows)]
                MOUSE_MOVED.set(false);
                self.poll_platform_input();
                #[cfg(windows)]
                self.visits
                    .input(self.world.snapshot().cursor_pos, self.nest.input);
                #[allow(unused_mut)]
                let mut cmds = self
                    .tray
                    .as_ref()
                    .map(|t| t.poll_commands())
                    .unwrap_or_default();
                #[cfg(target_os = "windows")]
                let mut direction = self
                    .monitor
                    .as_ref()
                    .and_then(|m| m.poll(self.world.coat == cat_core::CatCoat::Goose));
                #[cfg(target_os = "windows")]
                if TOGGLE.with(|v| v.replace(false)) {
                    cmds.push(TrayCommand::ToggleCat);
                }
                #[cfg(windows)]
                let mut refresh = false;
                let lines: Vec<_> = self.bridge.iter().flat_map(|rx| rx.try_iter()).collect();
                for line in lines {
                    match line.as_str() {
                        "quit" => cmds.push(TrayCommand::Quit),
                        a if a.starts_with("scene ") => self.visits.scene(
                            &a[6..],
                            self.window_origin_logical,
                            self.scale_factor,
                        ),
                        "visit" => self.visits.invite(),
                        "reef-feed" | "reef-swirl" => {
                            let button = if line=="reef-feed" {cat_core::MouseButton::Left} else {cat_core::MouseButton::Right};
                            if let Some(renderer)=self.renderer.as_mut(){
                                renderer.preview_swim(button);
                            }
                            self.visits.input(self.world.snapshot().cursor_pos,true);
                        }
                        "room" => cmds.push(TrayCommand::TestRoom),
                        "groom" => cmds.push(TrayCommand::TestGroom),
                        "meow" => cmds.push(TrayCommand::Preview(cat_core::GlobalInput::Meow)),
                        "loading" => {
                            cmds.push(TrayCommand::Preview(cat_core::GlobalInput::Loading(true)))
                        }

                        a if a.starts_with("angle") => {
                            if let Ok(v) = a[5..].parse() {
                                cmds.push(TrayCommand::LoadingAngle(v));
                            }
                        }
                        a if a.starts_with('{') => {
                            if let Ok(value) = serde_json::from_str::<serde_json::Value>(a) {
                                self.extensions(&value);
                                self.delays = Some((
                                    value["room_cat"].as_u64().unwrap_or(120).clamp(10, 600),
                                    value["room_goose"].as_u64().unwrap_or(90).clamp(10, 600),
                                ));
                                let vol = value["volume"].as_u64().unwrap_or(50).min(100) as u8;
                                if let Ok(cfg) = serde_json::from_value::<AppConfig>(value) {
                                    self.apply_options(cfg);
                                    self.audio.volume(vol);
                                    refresh = true;
                                    self.pending_frame = true;
                                    self.reveal_at = Some((Instant::now(), 0));
                                }
                            }
                        }
                        _ => {}
                    }
                }
                let force = refresh || !cmds.is_empty() || direction.is_some();
                #[cfg(windows)]
                if force {
                    self.groom_preview = None;
                }
                for cmd in cmds {
                    match cmd {
                        #[cfg(target_os = "windows")]
                        TrayCommand::Volume(v) => {
                            direction = Some(self.audio.volume(v));
                        }
                        #[cfg(windows)]
                        TrayCommand::ToggleLowPower => {
                            let on = !self.config.skin.low_power;
                            if let Err(e) = self.config.set_low_power(on, &mut self.config_path) {
                                crate::startup::notify(&format!(
                                    "Could not save low power mode: {e}"
                                ));
                            }
                        }
                        TrayCommand::SetGroom(n) => {
                            if let Err(e) = self.config.set_groom(n, &mut self.config_path) {
                                crate::startup::notify(&format!(
                                    "Could not save grooming interval: {e}"
                                ));
                            }
                        }
                        #[cfg(windows)]
                        TrayCommand::TestGroom => {
                            self.world.show_cat = true;
                            self.nest.cancel_preview();
                            self.groom_preview = Some(Instant::now());
                        }
                        #[cfg(windows)]
                        TrayCommand::TestRoom => {
                            self.world.show_cat = true;
                            self.nest.preview(Instant::now());
                        }
                        #[cfg(windows)]
                        TrayCommand::ToggleBall => {
                            let mut opts = self.config.skin.ball;
                            // 0..4 visible, 5..9 hidden with the same style.
                            opts[0] = if opts[0] < 5 {
                                opts[0] + 5
                            } else {
                                opts[0] % 5
                            };
                            if let Err(e) = self.config.set_ball(opts, &mut self.config_path) {
                                crate::startup::notify(&format!(
                                    "Could not save ball settings. {e}"
                                ));
                            }
                            if let Some(t) = &self.tray {
                                t.ball_visible(self.config.skin.ball[0] < 5);
                            }
                        }
                        #[cfg(windows)]
                        TrayCommand::BallSettings => {
                            if self.preferences.is_some() {
                                ball_ui::focus();
                            } else {
                                self.preferences = Some(ball_ui::show(self.config.skin.ball));
                            }
                        }
                        #[cfg(windows)]
                        TrayCommand::Startup => {
                            if let Some(t) = &self.tray {
                                t.toggle_startup();
                            }
                        }
                        TrayCommand::ToggleCat => self.world.show_cat = !self.world.show_cat,
                        #[cfg(windows)]
                        TrayCommand::LoadingAngle(angle) => {
                            self.loading.automatic = false;
                            self.world.preview_loading(f32::from(angle).to_radians());
                        }
                        TrayCommand::Preview(input) => {
                            #[cfg(windows)]
                            {
                                self.loading.automatic = false;
                            }
                            self.world.push_input(input)
                        }
                        TrayCommand::SetLanguage(language) => {
                            self.config.set_language(language, &mut self.config_path);
                            if let Some(tray) = &self.tray {
                                tray.set_active_language(language, self.world.params.cat_scale);
                            }
                        }
                        TrayCommand::SetScale(scale) => {
                            let active = self.config.set_scale(scale, &mut self.config_path);
                            self.world.set_scale(active);
                            if let Some(tray) = self.tray.as_ref() {
                                tray.set_active_scale(active);
                            }
                        }
                        TrayCommand::SetDotMode(mode) => {
                            self.world.dot_mode = mode;
                            if let Some(tray) = self.tray.as_ref() {
                                tray.set_active_dot_mode(mode);
                            }
                            info!(
                                ?mode,
                                "{}",
                                tr!(
                                    "切换定位圆点模式",
                                    "カーソルマーカーの表示方法を変更しました",
                                    "Changed the cursor marker mode"
                                )
                            );
                        }
                        TrayCommand::SetCoat(coat) => {
                            self.world.coat = coat;
                            if let Err(err) = self.config.set_coat(coat, &mut self.config_path) {
                                warn!(%err,"Could not save coat");
                                #[cfg(windows)]
                                crate::startup::notify(&format!(
                                    "Could not save the skin. Check config.toml.\n{err}"
                                ));
                            }
                            if let Some(renderer) = self.renderer.as_mut() {
                                renderer.reload_skin(SkinSource::ProceduralVector);
                            }
                            if let Some(tray) = self.tray.as_ref() {
                                tray.set_active_coat(coat);
                            }
                            info!(
                                coat = coat.id(),
                                "{}",
                                tr!(
                                    "切换猫咪皮肤",
                                    "猫の種類を変更しました",
                                    "Changed the cat’s coat"
                                )
                            );
                        }
                        TrayCommand::ReloadConfig => self.reload_config(),
                        TrayCommand::Quit => {
                            event_loop.exit();
                            return;
                        }
                    }
                }

                #[cfg(windows)]
                if force && let Some(t) = &self.tray {
                    {
                        t.refresh_options(
                            self.config.skin.groom_seconds,
                            self.world.show_cat,
                            self.hotkey_active,
                        );
                        t.set_low_power(self.config.skin.low_power);
                    }
                }
                let now = Instant::now();
                let dt = (now - self.last_tick).as_secs_f32();
                self.last_tick = now;
                #[cfg(target_os = "windows")]
                {
                    // Do not wake a sleeping cat with the meow animation.
                    let asleep = !self.world.coat.companion()
                        && (self.nest.arrived
                            || matches!(
                                self.world.snapshot().action,
                                cat_core::CatAction::Sleep | cat_core::CatAction::LieDown
                            ));
                    if direction.is_some() && self.world.show_cat && !asleep {
                        self.world.push_input(GlobalInput::Meow);
                    }
                }
                #[cfg(windows)]
                if self.replay.is_none() && direction.is_none() && !force {
                    let state = self.world.snapshot();
                    if let Some(input) =
                        self.loading
                            .update(now, windows_native::busy_cursor(), &state)
                    {
                        self.world.push_input(input);
                    }
                }
                #[cfg(windows)]
                {
                    if let Some(rx) = self.preferences.as_ref() {
                        match rx.try_recv() {
                            Ok(mut opts) => {
                                if opts[0] == 5 {
                                    opts[0] += self.config.skin.ball[0] % 5;
                                }
                                if let Err(e) = self.config.set_ball(opts, &mut self.config_path) {
                                    crate::startup::notify(&format!(
                                        "Could not save ball settings. {e}"
                                    ));
                                }
                                if let Some(t) = &self.tray {
                                    t.ball_visible(self.config.skin.ball[0] < 5);
                                }
                                self.preferences = None;
                            }
                            Err(crossbeam_channel::TryRecvError::Disconnected) => {
                                self.preferences = None
                            }
                            Err(_) => {}
                        }
                    }
                    if let Some(renderer) = self.renderer.as_mut() {
                        self.toy.rebound = self.rebound;
                        self.toy.grip = renderer.yarn_input();
                        self.world.chase = self.toy.step(
                            &self.world.snapshot(),
                            {
                                let mut b = self.config.skin.ball;
                                if b[0] < 5 && self.toy_variant >= 5 {
                                    b[0] = self.toy_variant + 5;
                                }
                                b
                            },
                            dt,
                            renderer.viewport_logical(),
                            self.world.params.cat_scale,
                        );
                        renderer.toy(self.toy.projected(), self.world.params.cat_scale);
                    }
                }
                #[cfg(windows)]
                nest::step_world(&mut self.world, dt);
                #[cfg(not(windows))]
                self.world.step(dt);

                #[allow(unused_mut)]
                let mut snap = self.world.snapshot();
                #[cfg(target_os = "windows")]
                if let Some(renderer) = self.renderer.as_mut() {
                    snap.groom_seconds = self.config.skin.groom_seconds;
                    if let Some(start) = self.groom_preview {
                        let elapsed = now.duration_since(start).as_secs_f32();
                        if elapsed < 6.
                            && !snap.coat.companion()
                            && snap.show_cat
                            && !self.nest.input
                        {
                            snap.action = cat_core::CatAction::Sit;
                            snap.anim_time = 8. + elapsed;
                            snap.action_progress = (elapsed / 4.).fract();
                            snap.groom_seconds = 40;
                            snap.yaw = 0.62;
                        } else {
                            self.groom_preview = None;
                        }
                    }
                    if self.world.coat.companion() {
                        self.nest.input |= force || direction.is_some();
                    }
                    let normal_scale = self.world.params.cat_scale;
                    renderer.set_habitat(self.variant, snap.coat);
                    self.nest.delays = self.delays;
                    let mut resting = self.nest.update(
                        &mut snap,
                        normal_scale,
                        now,
                        self.window_origin_logical,
                        self.scale_factor,
                        renderer.viewport_logical(),
                    );
                    let visiting = resting.is_none()
                        && self.visits.update(
                            &mut snap,
                            renderer.viewport_logical(),
                            normal_scale,
                            now,
                        );
                    if visiting {
                        resting = Some(normal_scale.min(0.82));
                    }
                    renderer.pond(snap.coat == cat_core::CatCoat::Goose, self.nest.water);
                    renderer.room(self.nest.room, now, self.nest.arrived);
                    let changed = renderer.taskbar(resting.is_some());
                    self.frame_clock.low = self.config.skin.low_power;
                    self.frame_clock.fast =
                        self.visits.pace(self.config.display.fps_limit as f64) > 33.;
                    renderer.still_room(self.config.skin.low_power);
                    let reveal = self.reveal_at.is_some_and(|(at, _)| now >= at);
                    if self.frame_clock.due(
                        &snap,
                        now,
                        visiting
                            || (cat_render::layer::reef::marine(self.variant) && snap.show_cat && snap.has_cursor)
                            || changed
                            || force
                            || reveal
                            || self.pending_frame,
                    ) && let Err(err) =
                        renderer.render(&snap, &self.dot_style, resting.unwrap_or(normal_scale))
                    {
                        warn!(%err,"Layered presentation failed");
                        event_loop.exit();
                        return;
                    }
                    if reveal || self.pending_frame {
                        let ready = !snap.show_cat || (snap.has_cursor && renderer.reveal());
                        if ready && self.pending_frame {
                            println!(
                                "applied {} {} {}",
                                self.world.coat.id(),
                                self.world.params.cat_scale,
                                self.config.display.fps_limit
                            );
                            self.pending_frame = false;
                        }
                        if reveal {
                            let n = self.reveal_at.unwrap().1;
                            self.reveal_at = (n < 2).then_some((
                                now + Duration::from_millis(if n == 0 { 350 } else { 1000 }),
                                n + 1,
                            ));
                        }
                    }
                    if self.replay.is_none() {
                        if cat_render::layer::reef::marine(self.variant) {
                            if !snap.show_cat || direction==Some(volume::Direction::Silent) {
                                self.audio.quiet();
                            } else if let Some(d)=direction {
                                self.audio.aquatic(d==volume::Direction::Down);
                            }
                        } else {
                            self.audio.update(&snap, direction);
                        }
                    } else if self.frame_clock.last == Some(now) {
                        if crate::benchmark() {
                            // Time after the layered window commit, not the scheduling deadline.
                            eprintln!(
                                "present {} {}",
                                self.replay.unwrap().elapsed().as_micros(),
                                self.variant
                            );
                        } else {
                            eprintln!("frame {:.2} {:?}", snap.total_time, snap.action);
                        }
                    }
                }
                #[cfg(target_os = "macos")]
                if let Some(renderer) = self.renderer.as_mut() {
                    match renderer.render(&snap, &self.dot_style, self.world.params.cat_scale) {
                        Ok(()) => {}
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            if let Some(win) = self.window.as_ref() {
                                let s = win.inner_size();
                                renderer.resize(s.width, s.height, self.scale_factor);
                            }
                        }
                        Err(wgpu::SurfaceError::Timeout) => {}
                        Err(err) => {
                            warn!(%err, "{}", tr!(
                                "渲染帧异常",
                                "フレームを描画できませんでした",
                                "Could not render the frame",
                            ))
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        #[cfg(target_os = "windows")]
        if self
            .test_start
            .is_some_and(|t| t.elapsed() >= Duration::from_secs(10))
            || self
                .replay
                .is_some_and(|t| t.elapsed() >= Duration::from_secs(23))
        {
            event_loop.exit();
            return;
        }
        let fps = self.config.display.fps_limit.clamp(15, 240) as f64;

        #[cfg(windows)]
        let fps = fps.min(if cfg!(feature = "eco") { 60.0 } else { 30.0 });
        #[cfg(windows)]
        let fps = if self.config.skin.low_power {
            fps.min(15.0)
        } else {
            let active = !self.input_rx.is_empty()
                || (self.world.show_cat && (self.frame_clock.idle_motion
                    || MOUSE_MOVED.get()
                    || self.renderer.as_ref().is_some_and(|r| r.swimming_gesture())));
            let pace = self.visits.pace(fps).min(fps);
            // Wake from an idle interval on a button edge, respecting the
            // selected frame limit and the game cap.
            if active && !self.visits.game_limited() { fps } else { pace }
        };
        let interval = Duration::from_secs_f64(1.0 / fps);
        let now = Instant::now();
        let due = self
            .next_tick
            .filter(|(_, step)| *step == interval)
            .map_or(self.last_tick + interval, |p| p.0);
        let next = next_frame(Some((due, interval)), now, interval);
        self.next_tick = Some((next, interval));
        if now >= due
            && let Some(win) = self.window.as_ref()
        {
            win.request_redraw();
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(next));
    }
}

pub fn run(config: AppConfig, config_path: Option<PathBuf>) -> Result<(), String> {
    let mut app = WinMacApp::new(config, config_path);
    // Build the world with the saved coat/scale before the first pointer sample.
    if let Some(rx) = &app.bridge {
        let line = rx
            .recv_timeout(Duration::from_secs(8))
            .map_err(|_| "No Smooth configuration")?;
        let value: serde_json::Value = serde_json::from_str(&line).map_err(|e| e.to_string())?;
        app.extensions(&value);
        app.delays = Some((
            value["room_cat"].as_u64().unwrap_or(120).clamp(10, 600),
            value["room_goose"].as_u64().unwrap_or(90).clamp(10, 600),
        ));
        app.audio
            .volume(value["volume"].as_u64().unwrap_or(50).min(100) as u8);
        app.apply_options(serde_json::from_value(value).map_err(|e| e.to_string())?);
        app.pending_frame = true;
        app.reveal_at = Some((Instant::now(), 0));
    }
    let mut builder = EventLoop::builder();
    #[cfg(windows)]
    if app.replay.is_none() {
        use winit::platform::windows::EventLoopBuilderExtWindows;
        let tx = app.input_tx.clone();
        let buttons = crate::platform::mouse::Buttons::default();
        builder.with_msg_hook(move |msg| {
            let m = unsafe { &*(msg as *const windows_sys::Win32::UI::WindowsAndMessaging::MSG) };
            if m.message == windows_sys::Win32::UI::WindowsAndMessaging::WM_HOTKEY
                && m.wParam == SHORTCUT_ID as usize
                && m.hwnd.is_null()
            {
                TOGGLE.with(|v| v.set(!v.get()));
                return true;
            }
            unsafe {
                windows_native::mouse_message(msg, &tx, &buttons);
            }
            false
        });
    }
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        builder.with_activation_policy(ActivationPolicy::Accessory);
    }
    let event_loop = builder.build().map_err(|e| {
        tr_format!(
            "创建事件循环失败: {e}",
            "イベントループを作成できませんでした: {e}",
            "Could not create the event loop: {e}"
        )
    })?;

    #[cfg(windows)]
    let _shortcut = if ENABLE_SHORTCUT && app.replay.is_none() {
        let key = Shortcut::register();
        app.hotkey_active = key.as_ref().is_some_and(|k| !k.0);
        if crate::managed() {
            println!(
                "shortcut {}",
                match &key {
                    Some(Shortcut(true)) => "Ctrl+Alt+Shift+M",
                    Some(_) => "Ctrl+Alt+M",
                    None => "Settings",
                }
            );
        }
        if key.is_none() {
            warn!("Ctrl+Alt+M busy. Use Show / Hide instead.");
        }
        key
    } else {
        None
    };
    event_loop.run_app(&mut app).map_err(|e| {
        tr_format!(
            "运行事件循环失败: {e}",
            "イベントループを実行できませんでした: {e}",
            "Could not run the event loop: {e}"
        )
    })
}

#[cfg(target_os = "windows")]
mod windows_native {
    use crate::platform::mouse::{self, Buttons, NOTCH};
    use cat_core::{GlobalInput, MouseButton, tr};
    use crossbeam_channel::Sender;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use tracing::info;
    use windows_sys::Win32::{
        Foundation::{HWND, POINT},
        UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL},
        UI::WindowsAndMessaging::{
            GWL_EXSTYLE, GetCursorPos, GetWindowLongPtrW, HWND_TOPMOST, SWP_FRAMECHANGED,
            SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowLongPtrW, SetWindowPos, WS_EX_LAYERED,
            WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
        },
    };
    use winit::window::Window;

    /// 设置 WS_EX_TOOLWINDOW（隐藏任务栏和 Alt-Tab）与 WS_EX_TRANSPARENT | WS_EX_LAYERED（穿透）
    pub fn configure_overlay_window(window: &Window) {
        let Ok(handle) = window.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return;
        };
        let hwnd = win32.hwnd.get() as HWND;
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let next = ex
                | (WS_EX_TOOLWINDOW
                    | WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_TOPMOST
                    | WS_EX_NOACTIVATE) as isize;
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
        info!(
            "{}",
            tr!(
                "Windows 扩展样式已设置（WS_EX_TOOLWINDOW + 置顶穿透）",
                "Windows の拡張スタイルを設定しました（WS_EX_TOOLWINDOW、最前面表示、クリック透過）",
                "Applied Windows extended styles (WS_EX_TOOLWINDOW, always on top, click-through)"
            )
        );
    }

    pub fn query_cursor_physical() -> Option<(f32, f32)> {
        let mut pt = POINT { x: 0, y: 0 };
        let ok = unsafe { GetCursorPos(&mut pt) };
        (ok != 0).then_some((pt.x as f32, pt.y as f32))
    }

    pub fn busy_cursor() -> bool {
        use std::sync::OnceLock;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            CURSOR_SHOWING, CURSORINFO, GetCursorInfo, IDC_APPSTARTING, IDC_WAIT, LoadCursorW,
        };
        static BUSY: OnceLock<[usize; 2]> = OnceLock::new();
        let handles = BUSY.get_or_init(|| unsafe {
            [IDC_WAIT, IDC_APPSTARTING].map(|id| LoadCursorW(std::ptr::null_mut(), id) as usize)
        });
        let mut ci = CURSORINFO {
            cbSize: size_of::<CURSORINFO>() as u32,
            ..Default::default()
        };
        unsafe {
            GetCursorInfo(&mut ci) != 0
                && ci.flags & CURSOR_SHOWING != 0
                && !ci.hCursor.is_null()
                && handles.contains(&(ci.hCursor as usize))
        }
    }

    fn ctrl_pressed() -> bool {
        unsafe { GetAsyncKeyState(i32::from(VK_CONTROL)) < 0 }
    }

    use windows_sys::Win32::UI::{
        Input::{
            GetRawInputData, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RAWMOUSE, RID_INPUT,
            RIDEV_INPUTSINK, RIM_TYPEMOUSE, RegisterRawInputDevices,
        },
        WindowsAndMessaging::{MSG, WM_INPUT},
    };
    fn mouse_device(hwnd: HWND) -> RAWINPUTDEVICE {
        // Generic Desktop page, Mouse usage. No keyboard, NOLEGACY or capture flags.
        RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        }
    }
    pub fn register_mouse(window: &Window) -> bool {
        let Ok(handle) = window.window_handle() else {
            return false;
        };
        let RawWindowHandle::Win32(raw) = handle.as_raw() else {
            return false;
        };
        let d = mouse_device(raw.hwnd.get() as HWND);
        unsafe { RegisterRawInputDevices(&d, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0 }
    }
    pub(super) unsafe fn mouse_message(
        msg: *const std::ffi::c_void,
        tx: &Sender<GlobalInput>,
        buttons: &Buttons,
    ) {
        if msg.is_null() {
            return;
        }
        let m = unsafe { &*msg.cast::<MSG>() };
        if m.message != WM_INPUT {
            return;
        }
        let mut data = RAWINPUT::default();
        let mut n = size_of::<RAWINPUT>() as u32;
        let got = unsafe {
            GetRawInputData(
                m.lParam as _,
                RID_INPUT,
                (&mut data as *mut RAWINPUT).cast(),
                &mut n,
                size_of::<RAWINPUTHEADER>() as u32,
            )
        };
        if got == u32::MAX
            || got < (size_of::<RAWINPUTHEADER>() + size_of::<RAWMOUSE>()) as u32
            || data.header.dwType != RIM_TYPEMOUSE
        {
            return;
        }
        let b = unsafe { data.data.mouse.Anonymous.Anonymous };
        // Only wake the clock. Even a high-polling mouse has one pending flag.
        let movement = unsafe { data.data.mouse };
        if movement.lLastX != 0 || movement.lLastY != 0 {
            super::MOUSE_MOVED.set(true);
        }
        // Motion alone is sampled once per frame. Preserve the position at
        // each button edge so even a click between two frames hits correctly.
        if b.usButtonFlags & 0x0c3f != 0 {
            if let Some((x, y)) = query_cursor_physical() {
                let _ = tx.send(GlobalInput::PointerMove { x, y });
            }
            dispatch(
                tx,
                buttons,
                b.usButtonFlags,
                b.usButtonData as i16,
                ctrl_pressed(),
            );
        }
    }
    fn dispatch(tx: &Sender<GlobalInput>, buttons: &Buttons, flags: u16, delta: i16, ctrl: bool) {
        for (down, button) in [
            (1, MouseButton::Left),
            (4, MouseButton::Right),
            (16, MouseButton::Middle),
        ] {
            if flags & down != 0 {
                let _ = tx.send(buttons.event(button, true, ctrl));
            }
            if flags & (down << 1) != 0 {
                let _ = tx.send(buttons.event(button, false, false));
            }
        }
        let step = f32::from(delta) * NOTCH / 120.;
        let dx = if flags & 0x800 != 0 { step } else { 0. };
        let dy = if flags & 0x400 != 0 { step } else { 0. };
        if let Some(input) = mouse::wheel(dx, dy, ctrl) {
            let _ = tx.send(input);
        }
    }
    #[test]
    fn only_mouse_usage_and_primary_buttons() {
        let dev = mouse_device(std::ptr::null_mut());
        assert_eq!(
            (dev.usUsagePage, dev.usUsage, dev.dwFlags),
            (1, 2, RIDEV_INPUTSINK)
        );
        let (tx, rx) = crossbeam_channel::unbounded();
        let b = Buttons::default();
        dispatch(&tx, &b, 0x3ff, 0, false);
        for key in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
            assert_eq!(rx.try_recv().unwrap(), GlobalInput::MouseDown(key));
            assert_eq!(rx.try_recv().unwrap(), GlobalInput::MouseUp(key));
        }
        assert!(rx.is_empty());
    }
    #[test]
    fn signed_scroll_and_ctrl_zoom() {
        let (tx, rx) = crossbeam_channel::unbounded();
        let b = Buttons::default();
        dispatch(&tx, &b, 0x400, -120, false);
        dispatch(&tx, &b, 0x800, 60, false);
        dispatch(&tx, &b, 0x400, 120, true);
        assert_eq!(
            rx.try_recv().unwrap(),
            GlobalInput::Scroll {
                delta_x: 0.,
                delta_y: -NOTCH
            }
        );
        assert_eq!(
            rx.try_recv().unwrap(),
            GlobalInput::Scroll {
                delta_x: NOTCH / 2.,
                delta_y: 0.
            }
        );
        assert!(rx.is_empty());
    }
}

#[cfg(target_os = "macos")]
mod macos_native {
    use crate::platform::mouse::{self, Buttons};
    use std::ptr::NonNull;

    use block2::RcBlock;
    use cat_core::{GlobalInput, MouseButton, tr};
    use crossbeam_channel::Sender;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2_app_kit::{
        NSColor, NSEvent, NSEventMask, NSEventModifierFlags, NSEventType, NSScreen, NSView,
        NSWindow, NSWindowCollectionBehavior,
    };
    use objc2_foundation::MainThreadMarker;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use tracing::info;
    use winit::window::Window;

    fn ns_window(window: &Window) -> Option<Retained<NSWindow>> {
        let handle = window.window_handle().ok()?;
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
            return None;
        };
        // SAFETY: winit owns the NSView for the lifetime of this handle.
        // Both callers run in the main-thread event loop.
        let view = unsafe { &*appkit.ns_view.cast::<NSView>().as_ptr() };
        view.window()
    }

    pub fn fit_overlay(window: &Window, frame: objc2_foundation::NSRect) {
        if let Some(window) = ns_window(window)
            && window.frame() != frame
        {
            window.setFrame_display(frame, false);
        }
    }

    /// 配置 macOS NSWindow 跨所有 Space 与全屏应用置顶、完全透明、忽略鼠标事件
    pub fn configure_overlay_window(window: &Window) {
        if let Some(ns_window) = ns_window(window) {
            ns_window.setOpaque(false);
            ns_window.setBackgroundColor(Some(&NSColor::clearColor()));
            ns_window.setHasShadow(false);
            ns_window.setIgnoresMouseEvents(true);
            ns_window.setLevel(1000);
            ns_window.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::FullScreenAuxiliary
                    | NSWindowCollectionBehavior::Stationary
                    | NSWindowCollectionBehavior::IgnoresCycle,
            );
            info!(
                "{}",
                tr!(
                    "macOS NSWindow 已启用跨 Space / 全屏置顶与完全鼠标穿透",
                    "macOS の全デスクトップとフルスクリーンで NSWindow の最前面表示とクリック透過を有効にしました",
                    "Enabled an always-on-top, click-through NSWindow across macOS Spaces and full-screen apps"
                )
            );
        }
    }

    /// 通过 AppKit NSEvent::mouseLocation 查询全局光标逻辑坐标（无需辅助功能权限即可零漂移对齐）
    pub fn query_cursor_top_left_logical() -> Option<(f32, f32)> {
        top_left(NSEvent::mouseLocation())
    }

    fn top_left(loc: objc2_foundation::NSPoint) -> Option<(f32, f32)> {
        let mtm = MainThreadMarker::new()?;
        let screens = NSScreen::screens(mtm);
        let primary = screens.firstObject()?;
        let primary_height = primary.frame().size.height;
        let x = loc.x as f32;
        let y = (primary_height - loc.y) as f32;
        Some((x, y))
    }

    fn physical_button(kind: NSEventType, number: isize) -> Option<(MouseButton, bool)> {
        match kind {
            NSEventType::LeftMouseDown => Some((MouseButton::Left, true)),
            NSEventType::LeftMouseUp => Some((MouseButton::Left, false)),
            NSEventType::RightMouseDown => Some((MouseButton::Right, true)),
            NSEventType::RightMouseUp => Some((MouseButton::Right, false)),
            NSEventType::OtherMouseDown if number == 2 => Some((MouseButton::Middle, true)),
            NSEventType::OtherMouseUp if number == 2 => Some((MouseButton::Middle, false)),
            _ => None,
        }
    }

    fn wheel(dx: f32, dy: f32, precise: bool, ctrl: bool) -> Option<GlobalInput> {
        // AppKit 横向增量向左为正。触控板直接给出点数，普通滚轮给出行数。
        let unit = if precise { 1.0 } else { 16.0 };
        mouse::wheel(-dx * unit, dy * unit, ctrl)
    }

    fn forward(event: &NSEvent, buttons: &Buttons, tx: &Sender<GlobalInput>) {
        let kind = event.r#type();
        let ctrl = event
            .modifierFlags()
            .contains(NSEventModifierFlags::Control);
        if kind == NSEventType::ScrollWheel {
            if let Some(input) = wheel(
                event.scrollingDeltaX() as f32,
                event.scrollingDeltaY() as f32,
                event.hasPreciseScrollingDeltas(),
                ctrl,
            ) {
                let _ = tx.send(input);
            }
        } else if let Some((button, down)) = physical_button(kind, event.buttonNumber()) {
            // 使用事件发生时的坐标，避免快速点击、拖动结束时取到下一帧的位置。
            let mut loc = event.locationInWindow();
            if let Some(mtm) = MainThreadMarker::new()
                && let Some(window) = event.window(mtm)
            {
                loc = window.convertPointToScreen(loc);
            }
            if let Some((x, y)) = top_left(loc) {
                let _ = tx.send(GlobalInput::PointerMove { x, y });
            }
            let _ = tx.send(buttons.event(button, down, ctrl));
        }
    }

    /// 使用 AppKit 主线程全局鼠标监听器捕获左/右/中键与滚轮（避免 rdev 在 macOS 后台线程触碰键盘 TSM 崩溃）
    pub struct GlobalMouseMonitor {
        token: Option<Retained<AnyObject>>,
    }

    impl GlobalMouseMonitor {
        pub fn install(tx: Sender<GlobalInput>) -> Self {
            let mask = NSEventMask::LeftMouseDown
                | NSEventMask::LeftMouseUp
                | NSEventMask::RightMouseDown
                | NSEventMask::RightMouseUp
                | NSEventMask::OtherMouseDown
                | NSEventMask::OtherMouseUp
                | NSEventMask::ScrollWheel;

            let buttons = Buttons::default();
            let block = RcBlock::new(move |event_ptr: NonNull<NSEvent>| {
                let event = unsafe { event_ptr.as_ref() };
                forward(event, &buttons, &tx);
            });

            let token = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &block);
            if token.is_some() {
                info!(
                    "{}",
                    tr!(
                        "macOS 全局鼠标点击与滚轮监听已注册",
                        "macOS でグローバルなマウスクリックとスクロールの監視を開始しました",
                        "Registered global mouse click and scroll events on macOS"
                    )
                );
            }
            Self { token }
        }
    }

    impl Drop for GlobalMouseMonitor {
        fn drop(&mut self) {
            if let Some(token) = self.token.take() {
                unsafe {
                    NSEvent::removeMonitor(&token);
                }
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        use cat_core::{CatAction, CatWorld};
        use cat_render::rig::ProceduralCatRig;
        use objc2_core_graphics::{
            CGEvent, CGEventFlags, CGEventType, CGMouseButton, CGScrollEventUnit,
        };

        // CGEvent 保留了 OtherMouse 的真实键号。事件只在进程内转成 NSEvent，
        // 经实际监听回调、控制器和骨骼渲染器回放，不向桌面发出鼠标操作。
        #[test]
        fn appkit_button_events_reach_the_correct_paw_and_impact_frame() {
            let mut raised = Vec::new();
            for (button, ctrl, action, hit) in [
                (0, false, CatAction::PawLeft, 11),
                (1, false, CatAction::PawRight, 11),
                (2, false, CatAction::PawBoth, 13),
                (0, true, CatAction::PawRight, 11),
                (3, false, CatAction::Idle, 0),
                (4, false, CatAction::Idle, 0),
            ] {
                let (tx, rx) = crossbeam_channel::unbounded();
                let buttons = Buttons::default();
                let kinds = match button {
                    0 => [CGEventType::LeftMouseDown, CGEventType::LeftMouseUp],
                    1 => [CGEventType::RightMouseDown, CGEventType::RightMouseUp],
                    _ => [CGEventType::OtherMouseDown, CGEventType::OtherMouseUp],
                };
                for (i, kind) in kinds.into_iter().enumerate() {
                    let event = CGEvent::new_mouse_event(
                        None,
                        kind,
                        objc2_foundation::NSPoint::new(300., 300.),
                        CGMouseButton(button),
                    )
                    .unwrap();
                    CGEvent::set_flags(
                        Some(&event),
                        if i == 0 && ctrl {
                            CGEventFlags::MaskControl
                        } else {
                            CGEventFlags::empty()
                        },
                    );
                    forward(&NSEvent::eventWithCGEvent(&event).unwrap(), &buttons, &tx);
                }
                let mut world = CatWorld::new(Default::default());
                world.push_input(GlobalInput::PointerMove { x: 300., y: 300. });
                let mut rig = ProceduralCatRig::new();
                rig.render_frame(&world.snapshot());
                for input in rx.try_iter() {
                    world.push_input(input);
                }
                assert_eq!(
                    world.snapshot().action,
                    action,
                    "button {button}, ctrl {ctrl}"
                );
                if hit == 0 {
                    continue;
                }
                for frame in 1..=hit {
                    world.step(1. / 60.);
                    let state = world.snapshot();
                    assert_eq!(state.click_ripple.is_some(), frame == hit);
                    let image = rig.render_frame(&state);
                    if frame == 7 {
                        raised.push(image.to_vec());
                    }
                }
            }
            assert!(raised[0] != raised[1] && raised[0] != raised[2] && raised[1] != raised[2]);
            assert!(raised[1] == raised[3], "Ctrl+左键应和右键显示同一帧");
        }

        #[test]
        fn appkit_scroll_reverses_the_roll_and_excludes_zoom() {
            let (tx, rx) = crossbeam_channel::unbounded();
            let buttons = Buttons::default();
            for (dx, dy, ctrl, expected) in
                [(0, 90, false, -1.), (-90, 1, false, 1.), (0, 90, true, 0.)]
            {
                let e =
                    CGEvent::new_scroll_wheel_event2(None, CGScrollEventUnit::Pixel, 2, dy, dx, 0)
                        .unwrap();
                CGEvent::set_flags(
                    Some(&e),
                    if ctrl {
                        CGEventFlags::MaskControl
                    } else {
                        CGEventFlags::empty()
                    },
                );
                forward(&NSEvent::eventWithCGEvent(&e).unwrap(), &buttons, &tx);
                let mut world = CatWorld::new(Default::default());
                world.push_input(GlobalInput::PointerMove { x: 300., y: 300. });
                for input in rx.try_iter() {
                    world.push_input(input);
                }
                world.step(1. / 60.);
                assert_eq!(world.snapshot().roll_direction, expected);
            }
        }

        #[test]
        fn appkit_wheel_normalizes_direction_and_line_units() {
            assert_eq!(
                wheel(-1.0, 2.0, false, false),
                Some(GlobalInput::Scroll {
                    delta_x: 16.0,
                    delta_y: 32.0
                })
            );
            assert_eq!(
                wheel(1.0, -2.0, true, false),
                Some(GlobalInput::Scroll {
                    delta_x: -1.0,
                    delta_y: -2.0
                })
            );
            assert_eq!(wheel(0.0, 4.0, true, true), None);
        }
    }
}

#[cfg(all(test, target_os = "windows"))]
mod eco_tests {
    use super::*;
    use cat_core::CatAction;
    #[test]
    fn startup_and_busy_loading_do_not_override_clicks() {
        let mut gate = LoadingTrigger::default();
        let mut s = CatWorld::new(Default::default()).snapshot();
        let t = Instant::now();
        s.show_cat = true;
        assert_eq!(gate.update(t, false, &s), None);
        s.has_cursor = true;
        assert_eq!(gate.update(t, false, &s), Some(GlobalInput::Loading(true)));
        assert_eq!(gate.update(t, false, &s), None);
        assert_eq!(gate.update(t, true, &s), None);
        assert_eq!(
            gate.update(t + Duration::from_millis(170), true, &s),
            Some(GlobalInput::Loading(true))
        );
        s.action = CatAction::Loading;
        assert_eq!(
            gate.update(t + Duration::from_millis(200), false, &s),
            Some(GlobalInput::Loading(false))
        );
        s.action = CatAction::PawLeft;
        assert_eq!(gate.update(t + Duration::from_secs(1), true, &s), None);
    }
    #[test]
    fn sleep_skips_redundant_paints_and_wakes_immediately() {
        let mut s = CatWorld::new(Default::default()).snapshot();
        s.show_cat = true;
        s.action = CatAction::Sleep;
        let mut clock = FrameClock::default();
        let t = Instant::now();
        assert!(clock.due(&s, t, false));
        assert!(!clock.due(&s, t + Duration::from_millis(21), false));
        s.action_progress = 0.05;
        assert!(clock.due(&s, t + Duration::from_millis(120), false));
        s.action = CatAction::WakeUp;
        assert!(clock.due(&s, t + Duration::from_millis(121), false));
        assert!(clock.due(&s, t + Duration::from_millis(122), true));
    }
    #[test]
    fn deadlines_absorb_jitter_without_halving_refresh() {
        let t = Instant::now();
        let step = Duration::from_secs_f64(1. / 60.);
        let mut clock = FrameClock {
            fast: true,
            ..Default::default()
        };
        let mut s = CatWorld::new(Default::default()).snapshot();
        s.show_cat = true;
        s.action = CatAction::Run;
        for i in 0..120 {
            let deadline = t + step * i;
            let at = deadline + Duration::from_millis(if i % 2 == 0 { 4 } else { 0 });
            assert_eq!(
                next_frame(Some((deadline, step)), at, step),
                deadline + step
            );
            assert!(clock.due(&s, at, false));
        }
        assert_eq!(
            next_frame(Some((t, step)), t + step * 3, step),
            t + step * 4
        );
    }
    #[test]
    fn running_is_throttled_but_paws_stay_responsive() {
        let mut s = CatWorld::new(Default::default()).snapshot();
        s.show_cat = true;
        s.action = CatAction::Run;
        let mut clock = FrameClock::default();
        let t = Instant::now();
        let count = (0..48)
            .filter(|i| clock.due(&s, t + Duration::from_secs_f64(*i as f64 / 48.), false))
            .count();
        assert_eq!(count, 24);
        let mut fast = FrameClock {
            fast: true,
            ..Default::default()
        };
        assert_eq!(
            (0..60)
                .filter(|i| fast.due(&s, t + Duration::from_secs_f64(*i as f64 / 60.), false))
                .count(),
            60
        );
        s.action = CatAction::PawLeft;
        assert!(clock.due(&s, t + Duration::from_secs(1), false));
        assert!(clock.due(&s, t + Duration::from_millis(1021), false));
    }
}

// Set to true to bring back the Ctrl+Alt+M show/hide shortcut.
#[cfg(windows)]
const ENABLE_SHORTCUT: bool = true;
#[cfg(windows)]
const SHORTCUT_ID: i32 = 0x50A1;
#[cfg(windows)]
thread_local! {
    static TOGGLE:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
    static MOUSE_MOVED:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}
#[cfg(windows)]
struct Shortcut(bool);
#[cfg(windows)]
impl Shortcut {
    fn register() -> Option<Self> {
        Self::for_key(b'M' as u32)
    }
    fn for_key(key: u32) -> Option<Self> {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
        for (fallback, extra) in [(false, 0), (true, MOD_SHIFT)] {
            let ok = unsafe {
                RegisterHotKey(
                    std::ptr::null_mut(),
                    SHORTCUT_ID,
                    MOD_CONTROL | MOD_ALT | MOD_NOREPEAT | extra,
                    key,
                )
            };
            if ok != 0 {
                return Some(Self(fallback));
            }
        }
        None
    }
}
#[cfg(windows)]
impl Drop for Shortcut {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::UI::Input::KeyboardAndMouse::UnregisterHotKey(
                std::ptr::null_mut(),
                SHORTCUT_ID,
            );
        }
    }
}

#[cfg(windows)]
fn english_default(mut config: AppConfig) -> AppConfig {
    use cat_core::i18n::{Language, set_locale};
    if config.display.language == Language::Auto {
        config.display.language = Language::En;
        set_locale(Language::En.resolve());
    }
    config
}

#[cfg(all(test, windows))]
#[test]
fn shortcut_releases_registration() {
    // The user's active PetCursor may own both M shortcuts. Exercise
    // the same registration and Drop code on an isolated F24 chord.
    let key = windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_F24 as u32;
    let first = Shortcut::for_key(key).expect("Ctrl+Alt+F24 in use");
    let fallback = first.0;
    drop(first);
    assert_eq!(Shortcut::for_key(key).map(|s| s.0), Some(fallback));
}
