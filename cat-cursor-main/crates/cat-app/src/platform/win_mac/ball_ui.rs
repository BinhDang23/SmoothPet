use cat_render::layer::{Layer, ball::Ball};
use crossbeam_channel::{Receiver, Sender};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicIsize, Ordering};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
static OPEN: AtomicIsize = AtomicIsize::new(0);
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
}
pub(super) fn show(current: [u8; 3]) -> Receiver<[u8; 3]> {
    let (tx, rx) = crossbeam_channel::bounded(1);
    std::thread::spawn(move || unsafe { run(current, tx, false) });
    rx
}
fn selection(h: HWND) -> [u8; 3] {
    unsafe {
        std::array::from_fn(|i| {
            SendDlgItemMessageW(h, 10 + i as i32, CB_GETCURSEL, 0, 0).max(0) as u8
        })
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_COMMAND => {
                let id = w & 65535;
                if id == 1 || id == 2 {
                    let ptr = GetWindowLongPtrW(h, GWLP_USERDATA) as *const Sender<[u8; 3]>;
                    if id == 1 && !ptr.is_null() {
                        let _ = (*ptr).try_send(selection(h));
                    }
                    DestroyWindow(h);
                } else if (10..=12).contains(&id) {
                    InvalidateRect(h, null(), 0);
                }
                0
            }
            WM_PAINT => {
                let mut ps = std::mem::zeroed();
                let dc = BeginPaint(h, &mut ps);
                let opts = selection(h);
                let mut layer = Layer {
                    width: 158,
                    height: 176,
                    bgra: [250, 244, 237, 255].repeat(158 * 176),
                    ..Default::default()
                };
                Ball {
                    pos: (79., 73.),
                    options: opts,
                    alpha: 1.,
                    angle: 0.3,
                    tail: 2.15,
                }
                .paint(&mut layer, 2.2, 1.);
                let mut bi: BITMAPINFO = std::mem::zeroed();
                bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                bi.bmiHeader.biWidth = 158;
                bi.bmiHeader.biHeight = -176;
                bi.bmiHeader.biPlanes = 1;
                bi.bmiHeader.biBitCount = 32;
                StretchDIBits(
                    dc,
                    20,
                    20,
                    158,
                    176,
                    0,
                    0,
                    158,
                    176,
                    layer.bgra.as_ptr().cast(),
                    &bi,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );
                EndPaint(h, &ps);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(h, msg, w, l),
        }
    }
}
unsafe fn run(current: [u8; 3], tx: Sender<[u8; 3]>, test: bool) {
    unsafe {
        let instance = GetModuleHandleW(null());
        let class = wide("PetCursor.BallPreferences");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            lpszClassName: class.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: GetSysColorBrush(COLOR_WINDOW),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);
        let h = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            &*class.as_ptr(),
            wide("Pet Cursor 3D  •  Ball Settings").as_ptr(),
            WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            468,
            340,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if h.is_null() {
            return;
        }
        SetWindowLongPtrW(h, GWLP_USERDATA, (&tx as *const Sender<[u8; 3]>) as isize);
        OPEN.store(h as isize, Ordering::Release);
        let font = CreateFontW(
            -16,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
        let child = |kind: &str, text: &str, id: i32, flags: u32, x, y, width, height| {
            let ctl = CreateWindowExW(
                0,
                wide(kind).as_ptr(),
                wide(text).as_ptr(),
                WS_CHILD | WS_VISIBLE | flags,
                x,
                y,
                width,
                height,
                h,
                id as usize as HMENU,
                instance,
                null(),
            );
            SendMessageW(ctl, WM_SETFONT, font as usize, 1);
            ctl
        };
        let groups: [(&str, &[&str]); 3] = [
            (
                "Ball type",
                &[
                    "Yarn (always visible)",
                    "Basketball",
                    "Tennis",
                    "Beach ball",
                    "Polka dots",
                    "Off",
                ],
            ),
            (
                "Color",
                &[
                    "Honey",
                    "Coral",
                    "Pink",
                    "Purple",
                    "Blue",
                    "Turquoise",
                    "Green",
                    "Silver",
                ],
            ),
            ("Size", &["Small", "Medium", "Large"]),
        ];
        for (i, (title, items)) in groups.iter().enumerate() {
            let y = 17 + i as i32 * 62;
            child("STATIC", title, 0, 0, 200, y, 225, 22);
            let combo = child(
                "COMBOBOX",
                "",
                10 + i as i32,
                WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32,
                200,
                y + 23,
                225,
                250,
            );
            for name in *items {
                SendMessageW(combo, CB_ADDSTRING, 0, wide(name).as_ptr() as isize);
            }
            SendMessageW(
                combo,
                CB_SETCURSEL,
                (current[i] as usize).min(items.len() - 1),
                0,
            );
        }
        child(
            "STATIC",
            "Click or drag the yarn to throw it. Other balls appear when you drag.",
            0,
            0,
            20,
            209,
            412,
            38,
        );
        child("BUTTON", "Cancel", 2, WS_TABSTOP, 201, 253, 100, 32);
        child(
            "BUTTON",
            "Save",
            1,
            WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
            315,
            253,
            110,
            32,
        );
        if test {
            SendDlgItemMessageW(h, 10, CB_SETCURSEL, 4, 0);
            PostMessageW(h, WM_COMMAND, 1, 0);
        } else {
            ShowWindow(h, SW_SHOW);
            SetForegroundWindow(h);
        }
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(h, &msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        OPEN.store(0, Ordering::Release);
        DeleteObject(font);
    }
}
pub(super) fn focus() {
    unsafe {
        let h = OPEN.load(Ordering::Acquire) as HWND;
        if !h.is_null() {
            SetForegroundWindow(h);
        }
    }
}
#[test]
fn hidden_settings_save() {
    let (tx, rx) = crossbeam_channel::bounded(1);
    unsafe { run([0, 6, 2], tx, true) }
    assert_eq!(rx.try_recv().unwrap(), [4, 6, 2]);
}
