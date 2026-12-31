use cat_core::{CatAction, CatCoat, RenderState};
use cat_render::layer::Layer;
use cat_render::{DotStyle, SkinSource, layer::CpuCat};

const PHASES: usize = 30;
type SleepKey = (CatCoat, f32, (f32, f32), f32);
#[derive(Default)]
struct SleepCache {
    key: Option<SleepKey>,
    frames: [Option<Layer>; PHASES],
}
fn sleep_phase(s: &RenderState) -> usize {
    ((s.action_progress * PHASES as f32) as usize).min(PHASES - 1)
}

use std::{ptr::null_mut, sync::Arc};
use windows_sys::Win32::{
    Foundation::{HWND, POINT, SIZE},
    Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION, CreateCompatibleDC, CreateDIBSection,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, SelectObject,
    },
    UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow},
};
use winit::window::Window;

pub struct Overlay {
    variant: u8,
    school: Layer,
    reef: cat_render::layer::reef::Reef,
    epoch: std::time::Instant,
    sleeping_room: Option<(i32, i32, i32, f32)>,
    room_window: YarnWindow,
    room_scene: cat_render::layer::room::Room,
    room_time: Option<(std::time::Instant, std::time::Instant)>,
    water: Option<i32>,
    yarn: YarnWindow,
    pet_window: YarnWindow,
    valid: bool,
    cpu: CpuCat,
    cache: SleepCache,
    builtin: bool,
    screen: (i32, i32),
    origin: (i32, i32),
    dpi: f32,
}

impl Overlay {
    pub fn swimming_gesture(&self) -> bool {
        self.builtin && cat_render::layer::reef::marine(self.variant) && self.reef.interacting()
    }
    pub fn preview_swim(&mut self, button: cat_core::MouseButton) {
        if self.builtin && cat_render::layer::reef::marine(self.variant) {
            self.reef.preview(button, self.epoch.elapsed().as_secs_f32());
        }
    }

    pub fn swim_input(&mut self, input: cat_core::GlobalInput) {
        if self.builtin && cat_render::layer::reef::marine(self.variant) {
            self.reef.input(input, self.epoch.elapsed().as_secs_f32());
        }
    }
    pub fn set_habitat(&mut self, variant: u8, coat: cat_core::CatCoat) {
        if self.variant != variant {
            self.cache = SleepCache::default();
            self.cpu.breed(variant);
            self.reef = Default::default();
            self.variant = variant;
        }
        self.room_scene.habitat = if cat_render::layer::reef::marine(variant) {
            2
        } else if coat == cat_core::CatCoat::Dog {
            1
        } else {
            0
        };
    }
    pub fn room(&mut self, rect: Option<(i32, i32, i32)>, now: std::time::Instant, arrived: bool) {
        self.sleeping_room = rect
            .filter(|_| arrived && self.room_scene.habitat != 2)
            .map(|(x, y, w)| {
                let start = self.room_time.map_or(now, |v| v.0);
                (x, y, w, now.duration_since(start).as_secs_f32())
            });
        if self.sleeping_room.is_some() {
            if let Some((start, _)) = self.room_time {
                if !self.room_window.hwnd.is_null()
                    && unsafe { IsWindowVisible(self.room_window.hwnd) } != 0
                {
                    unsafe {
                        ShowWindow(self.room_window.hwnd, SW_HIDE);
                    }
                }
                self.room_time = Some((start, now));
            } else {
                self.room_time = Some((now, now));
            }
            return;
        }
        let Some((x, y, w)) = rect else {
            if self.room_time.take().is_some() && !self.room_window.hwnd.is_null() {
                unsafe {
                    ShowWindow(self.room_window.hwnd, SW_HIDE);
                }
            }
            return;
        };
        if self.room_time.is_some_and(|(_, last)| {
            now.duration_since(last).as_millis() < if self.room_scene.still { 1000 } else { 115 }
        }) {
            return;
        }
        if self.pet_window.hwnd.is_null() {
            return;
        }
        if self.room_window.hwnd.is_null() {
            if self.room_window.create().is_err() {
                return;
            }
            unsafe {
                let h = self.room_window.hwnd;
                let style = GetWindowLongPtrW(h, GWL_EXSTYLE);
                SetWindowLongPtrW(h, GWL_EXSTYLE, style | WS_EX_TRANSPARENT as isize);
            }
        }
        let start = self.room_time.map_or(now, |v| v.0);
        let layer = self
            .room_scene
            .draw(x, y, w, now.duration_since(start).as_secs_f32());
        let hwnd = self.room_window.hwnd;
        if self
            .room_window
            .surface
            .present(hwnd, self.origin, layer)
            .is_err()
        {
            return;
        }
        if self.room_time.is_none() || unsafe { IsWindowVisible(hwnd) } == 0 {
            unsafe {
                if SetWindowPos(
                    hwnd,
                    self.pet_window.hwnd,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                ) == 0
                {
                    return;
                }
            }
        }
        self.room_time = Some((start, now));
    }
    /// Switch the scene to the pond and set the goose's waterline (logical px).
    pub fn pond(&mut self, pond: bool, water: Option<(f32, f32)>) {
        self.room_scene.pond = pond;
        let p = water.map(|(x, y)| (x * self.dpi, y * self.dpi));
        self.room_scene.swimmer = p;
        self.water = p.map(|p| p.1.round() as i32);
    }
    pub fn still_room(&mut self, on: bool) {
        self.room_scene.still = on;
    }
    pub fn taskbar(&mut self, on: bool) -> bool {
        let changed = self.cpu.taskbar != on;
        if changed {
            self.cache = SleepCache::default();
            self.cpu.taskbar = on;
        }
        changed
    }
    pub fn release_yarn(&self) {
        unsafe {
            if !self.yarn.hwnd.is_null() && GetCapture() == self.yarn.hwnd {
                ReleaseCapture();
            }
        }
    }
    pub fn new(
        _window: Arc<Window>,
        screen: (i32, i32),
        origin: (i32, i32),
        dpi: f32,
        skin: SkinSource,
    ) -> Self {
        Self {
            sleeping_room: None,
            room_window: Default::default(),
            variant: 0,
            school: Layer::default(),
            reef: Default::default(),
            epoch: std::time::Instant::now(),
            room_scene: Default::default(),
            room_time: None,
            water: None,
            yarn: YarnWindow::default(),
            pet_window: Default::default(),
            valid: false,
            builtin: matches!(&skin, SkinSource::ProceduralVector),
            cache: SleepCache::default(),
            cpu: CpuCat::new(skin),
            screen,
            origin,
            dpi,
        }
    }
    pub fn viewport_logical(&self) -> (f32, f32) {
        (
            self.screen.0 as f32 / self.dpi,
            self.screen.1 as f32 / self.dpi,
        )
    }
    pub fn reload_skin(&mut self, s: SkinSource) {
        self.cache = SleepCache::default();
        self.builtin = matches!(&s, SkinSource::ProceduralVector);
        self.cpu.reload_skin(s);
    }

    pub fn reveal(&self) -> bool {
        let h = self.pet_window.hwnd;
        if !self.valid || h.is_null() {
            return false;
        }
        unsafe {
            if IsIconic(h) != 0 {
                ShowWindow(h, SW_SHOWNOACTIVATE);
            }
            SetWindowPos(
                h,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            IsWindowVisible(h) != 0 && IsIconic(h) == 0
        }
    }
    pub fn yarn_input(&self) -> (bool, bool) {
        self.yarn.input()
    }
    pub fn toy(&mut self, b: Option<Ball>, scale: f32) {
        self.cpu.toy = None;
        if self.pet_window.hwnd.is_null() {
            return;
        }
        if let Err(e) = self
            .yarn
            .draw(b, scale, self.dpi, self.origin, self.pet_window.hwnd)
        {
            tracing::warn!("Yarn window: {e}");
        }
    }
    pub fn render(
        &mut self,
        state: &RenderState,
        dot: &DotStyle,
        scale: f32,
    ) -> Result<(), String> {
        // The input window remains 1x1. Only this native popup is resized by
        // UpdateLayeredWindow. Winit's initial client size and DPI changes can
        // never constrain the visual or change its source rectangle.
        if self.pet_window.hwnd.is_null() {
            self.pet_window.create_native(true)?;
        }
        let cacheable = self.builtin
            && state.action == CatAction::Sleep
            && state.has_cursor
            && state.show_cat
            && !state.show_dot
            && state.ripples.iter().all(Option::is_none)
            && state.anim_time > 0.35
            && scale * self.dpi <= 1.25;
        let key = (state.coat, scale, state.cat_pos, state.yaw);
        if self.cache.key.is_some() && (!cacheable || self.cache.key != Some(key)) {
            self.cache = SleepCache::default();
        }
        let layer: &Layer = if self.builtin
            && cat_render::layer::reef::marine(self.variant)
            && state.show_cat
            && state.has_cursor
        {
            let t = self.epoch.elapsed().as_secs_f32();
            self.reef.draw(
                &mut self.school,
                state.cat_pos,
                scale,
                self.dpi,
                self.screen,
                t,
                state.yaw,
                self.variant,
            );
            &self.school
        } else if cacheable {
            self.cache.key = Some(key);
            let slot = &mut self.cache.frames[sleep_phase(state)];
            slot.get_or_insert_with(|| {
                self.cpu
                    .draw(state, dot, scale, self.dpi, self.screen)
                    .clone()
            })
        } else {
            self.cpu.draw(state, dot, scale, self.dpi, self.screen)
        };
        if state.show_cat && state.has_cursor && self.builtin && self.sleeping_room.is_none() {
            // Reject transparent or sliver frames. Retain the previous DIB and
            // rebuild the rig for the next attempt, including on first launch.
            if !complete(layer, scale * self.dpi) {
                self.valid = false;
                self.cache = SleepCache::default();
                self.cpu.reload_skin(SkinSource::ProceduralVector);
                return Ok(());
            }
        }
        if crate::benchmark() && state.show_cat && state.has_cursor && !self.valid {
            let (mut x0, mut y0, mut x1, mut y1, mut n) = (layer.width, layer.height, 0, 0, 0u32);
            for (k, rgba) in layer.bgra.chunks_exact(4).enumerate() {
                if rgba[3] < 128 {
                    continue;
                }
                n += 1;
                let (x, y) = (k as i32 % layer.width, k as i32 / layer.width);
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
            eprintln!("pixels {} {} {}", n, x1 - x0 + 1, y1 - y0 + 1);
        }
        self.valid = state.show_cat && state.has_cursor;
        if let Some((x, y, w, t)) = self.sleeping_room {
            let room = self.room_scene.draw(x, y, w, t);
            paint_cat(room, layer, self.water);
            return self
                .pet_window
                .surface
                .present(self.pet_window.hwnd, self.origin, room);
        }
        let h = self.pet_window.hwnd;
        self.pet_window.surface.present(h, self.origin, layer)?;
        unsafe {
            let mut r = std::mem::zeroed();
            if self.valid
                && (GetWindowRect(h, &mut r) == 0
                    || r.right - r.left != layer.width
                    || r.bottom - r.top != layer.height)
            {
                // A display/DPI transition may have supplied its own suggested size.
                SetWindowPos(
                    h,
                    HWND_TOPMOST,
                    self.origin.0 + layer.x,
                    self.origin.1 + layer.y,
                    layer.width,
                    layer.height,
                    SWP_NOACTIVATE,
                );
                self.pet_window.surface.present(h, self.origin, layer)?;
                self.valid = GetWindowRect(h, &mut r) != 0
                    && r.right - r.left == layer.width
                    && r.bottom - r.top == layer.height;
            }
            if IsWindowVisible(h) == 0 && (self.valid || state.show_dot) {
                SetWindowPos(
                    h,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
        Ok(())
    }
}

// Keep the sleeping pet and the room in a single click-through bitmap.
// A swimming goose is hidden below the waterline.
fn paint_cat(room: &mut Layer, cat: &Layer, water: Option<i32>) {
    for y in cat.y.max(room.y)
        ..(cat.y + cat.height)
            .min(room.y + room.height)
            .min(water.unwrap_or(i32::MAX))
    {
        for x in cat.x.max(room.x)..(cat.x + cat.width).min(room.x + room.width) {
            let src = ((y - cat.y) * cat.width + x - cat.x) as usize * 4;
            let dst = ((y - room.y) * room.width + x - room.x) as usize * 4;
            let inv = 255 - cat.bgra[src + 3] as u16;
            if inv == 255 {
                continue;
            }
            for c in 0..4 {
                room.bgra[dst + c] = cat.bgra[src + c]
                    .saturating_add(((room.bgra[dst + c] as u16 * inv + 127) / 255) as u8);
            }
        }
    }
}
#[test]
fn room_contains_sleeping_cat() {
    let mut room = cat_render::layer::room::Room::default();
    let bg = room.draw(500, 400, 310, 1.);
    let before = bg.bgra.clone();
    let mut s = cat_core::CatWorld::new(Default::default()).snapshot();
    s.cat_pos = (642., 566.);
    s.has_cursor = true;
    s.show_cat = true;
    s.show_dot = false;
    s.action = CatAction::Sleep;
    s.yaw = 2.15;
    let mut cpu = CpuCat::new(SkinSource::ProceduralVector);
    cpu.taskbar = true;
    paint_cat(
        bg,
        cpu.draw(&s, &DotStyle::default(), 310. / 255., 1., (1280, 720)),
        None,
    );
    assert!(bg.bgra.iter().zip(&before).filter(|(a, b)| a != b).count() > 2000);
    assert_eq!(bg.bgra[3], 0);
    let mut test_window = YarnWindow::default();
    test_window.create().unwrap();
    present(test_window.hwnd, (0, 0), bg).unwrap();
    let mut rect = windows_sys::Win32::Foundation::RECT::default();
    assert_ne!(unsafe { GetWindowRect(test_window.hwnd, &mut rect) }, 0);
    assert_eq!((rect.right - rect.left, rect.bottom - rect.top), (310, 207));
}
// One reusable, top-down DIB per overlay. The selected bitmap is always
// restored on the creating UI thread, also when resizing or closing a window.
#[derive(Default)]
struct Surface {
    dc: windows_sys::Win32::Graphics::Gdi::HDC,
    bmp: windows_sys::Win32::Graphics::Gdi::HBITMAP,
    old: windows_sys::Win32::Graphics::Gdi::HGDIOBJ,
    bits: *mut std::ffi::c_void,
    dims: (i32, i32),
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            if !self.old.is_null() {
                SelectObject(self.dc, self.old);
            }
            if !self.bmp.is_null() {
                DeleteObject(self.bmp);
            }
            if !self.dc.is_null() {
                DeleteDC(self.dc);
            }
        }
    }
}
impl Surface {
    fn allocate(width: i32, height: i32) -> Result<Self, String> {
        let mut s = Self {
            dims: (width, height),
            ..Default::default()
        };
        let last = || std::io::Error::last_os_error().to_string();
        unsafe {
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = width;
            info.bmiHeader.biHeight = -height;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            s.dc = CreateCompatibleDC(null_mut());
            if s.dc.is_null() {
                return Err(last());
            }
            s.bmp = CreateDIBSection(s.dc, &info, DIB_RGB_COLORS, &mut s.bits, null_mut(), 0);
            if s.bmp.is_null() || s.bits.is_null() {
                return Err(last());
            }
            s.old = SelectObject(s.dc, s.bmp);
            if s.old.is_null() {
                return Err(last());
            }
        }
        Ok(s)
    }
    fn present(&mut self, hwnd: HWND, origin: (i32, i32), layer: &Layer) -> Result<(), String> {
        let (w, h) = (layer.width, layer.height);
        if w <= 0
            || h <= 0
            || (w as usize)
                .checked_mul(h as usize)
                .and_then(|v| v.checked_mul(4))
                != Some(layer.bgra.len())
        {
            return Err("Invalid overlay size".into());
        }
        if self.dims != (w, h) {
            *self = Self::allocate(w, h)?;
        }
        let pos = POINT {
            x: origin.0 + layer.x,
            y: origin.1 + layer.y,
        };
        let size = SIZE { cx: w, cy: h };
        let zero = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: 1,
        };
        unsafe {
            std::ptr::copy_nonoverlapping(
                layer.bgra.as_ptr(),
                self.bits.cast::<u8>(),
                layer.bgra.len(),
            );
            if UpdateLayeredWindow(
                hwnd,
                null_mut(),
                &pos,
                &size,
                self.dc,
                &zero,
                0,
                &blend,
                ULW_ALPHA,
            ) == 0
            {
                return Err(std::io::Error::last_os_error().to_string());
            }
        }
        Ok(())
    }
}
#[cfg(test)]
fn present(hwnd: HWND, origin: (i32, i32), layer: &Layer) -> Result<(), String> {
    Surface::default().present(hwnd, origin, layer)
}

use cat_render::layer::ball::Ball;
use windows_sys::Win32::{
    Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM},
    UI::{
        Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture},
        WindowsAndMessaging::*,
    },
};
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
}
fn context_point(p: POINT) -> LPARAM {
    ((p.x as u16 as u32) | ((p.y as u16 as u32) << 16)) as LPARAM
}
// Restore the normal hit test before returning to the event loop. Only the
// yarn is interactive. The pet layer already has WS_EX_TRANSPARENT.
fn yarn_context(h: HWND, p: POINT) {
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        SetWindowLongPtrW(h, GWL_EXSTYLE, ex | WS_EX_TRANSPARENT as isize);
        let target = WindowFromPoint(p);
        SetWindowLongPtrW(h, GWL_EXSTYLE, ex);
        if !target.is_null() && target != h {
            PostMessageW(target, WM_CONTEXTMENU, target as WPARAM, context_point(p));
        }
    }
}
unsafe extern "system" fn yarn_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_MOUSEACTIVATE => MA_NOACTIVATE as isize,
            WM_RBUTTONUP => {
                let mut pt = POINT {
                    x: l as i16 as i32,
                    y: (l >> 16) as i16 as i32,
                };
                if windows_sys::Win32::Graphics::Gdi::ClientToScreen(h, &mut pt) != 0 {
                    yarn_context(h, pt);
                }
                0
            }
            WM_LBUTTONDOWN => {
                SetWindowLongPtrW(h, GWLP_USERDATA, 1);
                SetCapture(h);
                0
            }
            WM_LBUTTONUP => {
                if GetCapture() == h {
                    ReleaseCapture();
                }
                0
            }
            WM_CLOSE => 0,
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}

// Keep the yarn independent of the pet texture so a stationary spool never
// increases the area copied to the desktop as the pet moves across a monitor.
#[derive(Default)]
struct YarnWindow {
    hwnd: HWND,
    painted: Option<(Ball, f32, f32)>,
    pixels: Layer,
    surface: Surface,
}
impl YarnWindow {
    fn input(&self) -> (bool, bool) {
        unsafe {
            if self.hwnd.is_null() {
                return (false, false);
            }
            let pressed = SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0) != 0;
            (GetCapture() == self.hwnd, pressed)
        }
    }
    fn create(&mut self) -> Result<(), String> {
        self.create_native(false)
    }
    fn create_native(&mut self, pet: bool) -> Result<(), String> {
        unsafe {
            let class = if pet {
                windows_sys::w!("PetCursor.Character")
            } else {
                windows_sys::w!("PetCursor.Yarn")
            };
            let instance = GetModuleHandleW(std::ptr::null());
            let wc = WNDCLASSW {
                lpfnWndProc: Some(yarn_proc),
                hInstance: instance,
                lpszClassName: class,
                hCursor: LoadCursorW(null_mut(), IDC_HAND),
                ..std::mem::zeroed()
            };
            RegisterClassW(&wc);
            self.hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOPMOST
                    | if pet { WS_EX_TRANSPARENT } else { 0 },
                class,
                class,
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                instance,
                std::ptr::null(),
            );
            if self.hwnd.is_null() {
                return Err(std::io::Error::last_os_error().to_string());
            }
            Ok(())
        }
    }
    fn draw(
        &mut self,
        b: Option<Ball>,
        scale: f32,
        dpi: f32,
        origin: (i32, i32),
        pet: HWND,
    ) -> Result<(), String> {
        let Some(b) = b else {
            if self.painted.take().is_some() {
                unsafe {
                    if GetCapture() == self.hwnd {
                        ReleaseCapture();
                    }
                    ShowWindow(self.hwnd, SW_HIDE);
                }
            }
            return Ok(());
        };
        if self.painted == Some((b, scale, dpi)) && unsafe { IsWindowVisible(self.hwnd) != 0 } {
            return Ok(());
        }
        if self.hwnd.is_null() {
            self.create()?;
        }
        let pad = (b.radius(scale) * dpi * 2.9).ceil() as i32 + 3;
        let layer = &mut self.pixels;
        layer.x = (b.pos.0 * dpi).round() as i32 - pad;
        layer.y = (b.pos.1 * dpi).round() as i32 - pad;
        layer.width = pad * 2;
        layer.height = pad * 2;
        layer.bgra.clear();
        layer.bgra.resize((16 * pad * pad) as usize, 0);
        b.paint(layer, scale, dpi);
        self.surface.present(self.hwnd, origin, layer)?;
        if self.painted.is_none() || unsafe { IsWindowVisible(self.hwnd) == 0 } {
            unsafe {
                if SetWindowPos(
                    self.hwnd,
                    pet,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                ) == 0
                {
                    return Err(std::io::Error::last_os_error().to_string());
                }
            }
        }
        self.painted = Some((b, scale, dpi));
        Ok(())
    }
}
impl Drop for YarnWindow {
    fn drop(&mut self) {
        if !self.hwnd.is_null() {
            unsafe {
                DestroyWindow(self.hwnd);
            }
        }
    }
}
#[test]
fn parked_yarn_below_pet_and_can_hide() {
    let mut pet = YarnWindow::default();
    let mut yarn = YarnWindow::default();
    pet.create().unwrap();
    let b = Ball {
        options: [0, 0, 1],
        pos: (120., 120.),
        alpha: 1.,
        ..Default::default()
    };
    unsafe {
        SetWindowPos(
            pet.hwnd,
            HWND_TOPMOST,
            -24000,
            -24000,
            1,
            1,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        yarn.draw(Some(b), 1., 1., (-24000, -24000), pet.hwnd)
            .unwrap();
        assert_ne!(IsWindowVisible(yarn.hwnd), 0);
        assert_eq!(GetWindow(pet.hwnd, GW_HWNDNEXT), yarn.hwnd);
        assert!(yarn.pixels.bgra.chunks_exact(4).any(|p| p[3] == 255));
        // The user can switch styles without touching the ball. Even the
        // smallest supported pet must have a painted, independently visible toy.
        let mut frames = std::collections::HashSet::new();
        for i in [0, 1, 2, 3, 4, 10, 11, 12, 13] {
            let ball = Ball {
                options: [i, 3, 1],
                ..b
            };
            yarn.draw(Some(ball), 0.35, 1., (-24000, -24000), pet.hwnd)
                .unwrap();
            assert_ne!(IsWindowVisible(yarn.hwnd), 0);
            assert!(yarn.pixels.bgra.chunks_exact(4).any(|p| p[3] > 160));
            assert!(
                frames.insert(yarn.pixels.bgra.clone()),
                "duplicate style {i}"
            );
        }
        yarn.draw(None, 1., 1., (-24000, -24000), pet.hwnd).unwrap();
        assert_eq!(IsWindowVisible(yarn.hwnd), 0);
    }
}
#[test]
fn menu_coordinates_preserve_negative_monitors() {
    let p = context_point(POINT { x: -123, y: 942 });
    assert_eq!(p as i16, -123);
    assert_eq!((p >> 16) as i16, 942);
}
#[test]
fn yarn_window_accepts_press_without_activation() {
    let mut win = YarnWindow::default();
    win.create().unwrap();
    unsafe {
        assert_eq!(
            SendMessageW(win.hwnd, WM_MOUSEACTIVATE, 0, 0),
            MA_NOACTIVATE as isize
        );
        SendMessageW(win.hwnd, WM_LBUTTONDOWN, 0, 0);
        assert_eq!(win.input(), (true, true));
        assert_eq!(win.input(), (true, false));
        SendMessageW(win.hwnd, WM_LBUTTONUP, 0, 0);
        assert_eq!(win.input(), (false, false));
    }
}

#[cfg(test)]
#[test]
fn render_cost_at_1080p() {
    let mut cpu = CpuCat::new(SkinSource::ProceduralVector);
    let mut world = cat_core::CatWorld::new(Default::default());
    world.set_bounds(1920., 1080.);
    let dot = DotStyle::default();
    let mut durations = Vec::new();
    for i in 0..190 {
        let t = std::time::Instant::now();
        world.push_input(cat_core::GlobalInput::PointerMove {
            x: 240. + 7. * i as f32,
            y: 560.,
        });
        world.step(1. / 60.);
        let layer = cpu.draw(&world.snapshot(), &dot, 1., 1., (1920, 1080));
        assert!(layer.width > 0);
        if i >= 10 {
            durations.push(t.elapsed().as_micros());
        }
    }
    durations.sort_unstable();
    println!(
        "PetCursor 180 moving frames at scale 1, CPU only: median {} us, p95 {} us, max {} us",
        durations[90], durations[171], durations[179]
    );
}

fn complete(layer: &Layer, scale: f32) -> bool {
    let target = (540. * scale * scale).max(10.) as usize;
    layer
        .bgra
        .chunks_exact(4)
        .filter(|p| p[3] > 128)
        .take(target)
        .count()
        >= target
}
#[test]
fn rabbit_edges_and_full_frames() {
    let mut cpu = CpuCat::new(SkinSource::ProceduralVector);
    let mut world = cat_core::CatWorld::new(Default::default());
    world.coat = CatCoat::Rabbit;
    world.set_scale(0.35);
    let mut popup = YarnWindow::default();
    popup.create_native(true).unwrap();
    for dpi in [1., 1.25, 1.5, 2.] {
        for (x, y) in [
            (0., 0.),
            (1919., 0.),
            (1919., 1079.),
            (0., 1079.),
            (800., 450.),
        ] {
            world.switch_screen(1920. / dpi, 1080. / dpi, x / dpi, y / dpi);
            world.step(1. / 60.);
            let layer = cpu.draw(
                &world.snapshot(),
                &DotStyle::default(),
                0.35,
                dpi,
                (1920, 1080),
            );
            assert!(complete(layer, 0.35 * dpi));
            let mut r = (1920, 1080, 0, 0);
            for (i, p) in layer
                .bgra
                .chunks_exact(4)
                .enumerate()
                .filter(|(_, p)| p[3] > 128)
            {
                let (a, b) = (
                    i as i32 % layer.width + layer.x,
                    i as i32 / layer.width + layer.y,
                );
                r = (r.0.min(a), r.1.min(b), r.2.max(a), r.3.max(b));
                let _ = p;
            }
            assert!(
                r.0 > 0
                    && r.1 > 0
                    && r.2 < 1919
                    && r.3 < 1079
                    && r.2 - r.0 >= 12
                    && r.3 - r.1 >= 14,
                "{dpi}: {r:?}"
            );
            present(popup.hwnd, (-24000, -24000), layer).unwrap();
            unsafe {
                let mut bounds = std::mem::zeroed();
                assert_ne!(GetWindowRect(popup.hwnd, &mut bounds), 0);
                assert_eq!(
                    (bounds.right - bounds.left, bounds.bottom - bounds.top),
                    (layer.width, layer.height)
                );
            }
        }
    }
}
