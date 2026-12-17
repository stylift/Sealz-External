// ultra detected
// 100% pasted (pasted pasted pasted sahur) lol

use std::{
    mem::size_of,
    sync::{
        atomic::{AtomicU16, AtomicU64, Ordering},
        mpsc,
        Mutex,
    },
    thread::{self, JoinHandle},
};
use std::ffi::c_void;
use windows::Win32::{
        Foundation::{LPARAM, LRESULT, WPARAM}, System::Threading::GetCurrentThreadId, UI::{Input::KeyboardAndMouse::{
            INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT, SendInput, VIRTUAL_KEY,
        }, WindowsAndMessaging::{
            CallNextHookEx, DispatchMessageW, GetMessageW, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_INJECTED, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SPI_GETMOUSESPEED, SPI_SETMOUSESPEED, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SetWindowsHookExW, SystemParametersInfoW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON1, XBUTTON2,
        }},
    };

static MOUSE_REL_REMAINDER: Mutex<(f64, f64)> =
    Mutex::new((0.0, 0.0));

const TAG: usize = 0x4c50_44441;

static INPUT_STATE: [AtomicU64; 4] = [
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];

static TOGGLE_STATE: [AtomicU64; 4] = [
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
    AtomicU64::new(0),
];

static LAST_KEY_PRESS: AtomicU16 = AtomicU16::new(0);
static LAST_MOUSE_PRESS: AtomicU16 = AtomicU16::new(0);

pub fn set_pressed(vk: u16, pressed: bool) {
    let index = vk as usize;
    if index >= 256 {
        return;
    }

    let mask = 1u64 << (index % 64);
    let word = &INPUT_STATE[index / 64];

    if pressed {
        let previous = word.fetch_or(mask, Ordering::Relaxed);

        if previous & mask == 0 {
            TOGGLE_STATE[index / 64]
                .fetch_xor(mask, Ordering::Relaxed);
        }
    } else {
        word.fetch_and(!mask, Ordering::Relaxed);
    }
}

pub fn is_key_toggled(vk: u16) -> bool {
    let index = vk as usize;
    if index >= 256 {
        return false;
    }

    TOGGLE_STATE[index / 64].load(Ordering::Relaxed)
        & (1u64 << (index % 64))
        != 0
}

pub fn get_key_press() -> Option<String> {
    let vk = LAST_KEY_PRESS.load(Ordering::Acquire);
    if vk == 0 {
        return None;
    }

    vk_to_string(vk)
}

pub fn get_mouse_press() -> Option<MouseButton> {
    match LAST_MOUSE_PRESS.load(Ordering::Acquire) {
        0x01 => Some(MouseButton::M1),
        0x02 => Some(MouseButton::M2),
        0x04 => Some(MouseButton::M3),
        0x05 => Some(MouseButton::M4),
        0x06 => Some(MouseButton::M5),
        _ => None,
    }
}

pub fn is_mouse(vk: u16) -> bool {
    if vk == 0x01 || vk == 0x02 || vk == 0x04 || vk == 0x05 || vk == 0x06 {
        return true;
    };

    return false;
}

pub fn mouse_to_type(str: u16) -> MouseButton {
    if str == 0x01 {
        return MouseButton::M1;
    } else if str == 0x02 {
        return MouseButton::M2;
    } else if str == 0x04 {
        return MouseButton::M3;
    } else if str == 0x05 {
        return MouseButton::M4;
    } else if str == 0x06 {
        return MouseButton::M5;
    };

    return MouseButton::M1;
}

pub fn is_mouse_toggled(button: MouseButton) -> bool {
    let vk = match button {
        MouseButton::M1 => 0x01,
        MouseButton::M2 => 0x02,
        MouseButton::M3 => 0x04,
        MouseButton::M4 => 0x05,
        MouseButton::M5 => 0x06,
    };

    is_key_toggled(vk)
}

pub fn is_key_pressed(vk: u16) -> bool {
    let index = vk as usize;
    if index >= 256 {
        return false;
    }

    INPUT_STATE[index / 64].load(Ordering::Relaxed)
        & (1u64 << (index % 64))
        != 0
}

#[derive(Clone, Copy, Debug)]
pub enum MouseButton {
    M1,
    M2,
    M3,
    M4,
    M5,
}


pub fn is_mouse_pressed(button: MouseButton) -> bool {
    let vk = match button {
        MouseButton::M1 => 0x01,
        MouseButton::M2 => 0x02,
        MouseButton::M3 => 0x04,
        MouseButton::M4 => 0x05,
        MouseButton::M5 => 0x06,
    };

    is_key_pressed(vk)
}

pub fn set_keydown(vk: u16) -> bool {
    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk),
                    wScan: 0,
                    dwFlags: KEYBD_EVENT_FLAGS(0),
                    time: 0,
                    dwExtraInfo: TAG,
                },
            },
        },
    ];

    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32)
            == inputs.len() as u32
    }
}

pub fn set_keyup(vk: u16) -> bool {
    let inputs = [
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk),
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: TAG,
                },
            },
        },
    ];

    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32)
            == inputs.len() as u32
    }
}

pub fn set_m1_down() -> bool {
    let inputs = [
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_LEFTDOWN,
                    time: 0,
                    dwExtraInfo: TAG,
                },
            },
        }
    ];

    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32)
            == inputs.len() as u32
    }
}

pub fn move_mouse_rel(dx: f64, dy: f64) -> bool {
    if !dx.is_finite() || !dy.is_finite() {
        return false;
    }

    let mut remainder = MOUSE_REL_REMAINDER
        .lock()
        .unwrap_or_else(|err| err.into_inner());

    let total_x = remainder.0 + dx;
    let total_y = remainder.1 + dy;

    if !total_x.is_finite() || !total_y.is_finite() {
        return false;
    }

    let whole_x = total_x.trunc();
    let whole_y = total_y.trunc();

    if whole_x < i32::MIN as f64
        || whole_x > i32::MAX as f64
        || whole_y < i32::MIN as f64
        || whole_y > i32::MAX as f64
    {
        return false;
    }

    let move_x = whole_x as i32;
    let move_y = whole_y as i32;

    if move_x == 0 && move_y == 0 {
        *remainder = (total_x, total_y);
        return true;
    }

    let inputs = [
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: move_x,
                    dy: move_y,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_MOVE,
                    time: 0,
                    dwExtraInfo: TAG,
                },
            },
        },
    ];

    let sent = unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32)
    };

    if sent == inputs.len() as u32 {
        *remainder = (
            total_x - whole_x,
            total_y - whole_y,
        );
        true
    } else {
        *remainder = (total_x, total_y);
        false
    }
}

pub fn move_mouse_rel_scaled(
    dx: f64,
    dy: f64,
    scale: f64,
) -> bool {
    if !scale.is_finite() {
        return false;
    }

    move_mouse_rel(dx * scale, dy * scale)
}

pub fn get_windows_mouse_speed() -> Option<u32> {
    let mut speed: u32 = 0;

    unsafe {
        SystemParametersInfoW(
            SPI_GETMOUSESPEED,
            0,
            Some((&mut speed as *mut u32).cast::<c_void>()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .ok()?;
    }

    Some(speed)
}

pub fn set_windows_mouse_speed(speed: u32) -> bool {
    use std::ffi::c_void;

    let speed = speed.clamp(1, 20);

    unsafe {
        SystemParametersInfoW(
            SPI_SETMOUSESPEED,
            0,
            Some(speed as usize as *mut c_void),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .is_ok()
    }
}

pub fn reset_mouse_rel_remainder() {
    let mut remainder = MOUSE_REL_REMAINDER
        .lock()
        .unwrap_or_else(|err| err.into_inner());

    *remainder = (0.0, 0.0);
}


pub fn set_mouse_down(key: MouseButton) -> bool {
    let (dw_flags, mouse_data) = match key {
        MouseButton::M1 => (MOUSEEVENTF_LEFTDOWN, 0),
        MouseButton::M2 => (MOUSEEVENTF_RIGHTDOWN, 0),
        MouseButton::M3 => (MOUSEEVENTF_MIDDLEDOWN, 0),
        MouseButton::M4 => (MOUSEEVENTF_XDOWN, XBUTTON1 as u32), 
        MouseButton::M5 => (MOUSEEVENTF_XDOWN, XBUTTON2 as u32),
    };

    let inputs = [
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: mouse_data,
                    dwFlags: dw_flags,
                    time: 0,
                    dwExtraInfo: TAG,
                },
            },
        }
    ];

    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32)
            == inputs.len() as u32
    }
}

pub fn set_mouse_up(key: MouseButton) -> bool {
    let (dw_flags, mouse_data) = match key {
        MouseButton::M1 => (MOUSEEVENTF_LEFTUP, 0),
        MouseButton::M2 => (MOUSEEVENTF_RIGHTUP, 0),
        MouseButton::M3 => (MOUSEEVENTF_MIDDLEUP, 0),
        MouseButton::M4 => (MOUSEEVENTF_XUP, XBUTTON1 as u32), 
        MouseButton::M5 => (MOUSEEVENTF_XUP, XBUTTON2 as u32),
    };

    let inputs = [
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: mouse_data,
                    dwFlags: dw_flags,
                    time: 0,
                    dwExtraInfo: TAG,
                },
            },
        }
    ];

    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32)
            == inputs.len() as u32
    }
}

pub fn set_m1_up() -> bool {
    let inputs = [
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_LEFTUP,
                    time: 0,
                    dwExtraInfo: TAG,
                },
            },
        }
    ];

    unsafe {
        SendInput(&inputs, size_of::<INPUT>() as i32)
            == inputs.len() as u32
    }
}

unsafe extern "system" fn keyboard_hook(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code == HC_ACTION as i32 {
        let message = wparam.0 as u32;
        if matches!(
            message,
            WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP
        ) {
            let event = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };

            if event.dwExtraInfo != TAG
                && !event.flags.contains(LLKHF_INJECTED)
            {
                let vk = event.vkCode as u16;
                match message {
                    WM_KEYDOWN | WM_SYSKEYDOWN => {
                        if vk != 0 && !is_key_pressed(vk) {
                            LAST_KEY_PRESS.store(vk, Ordering::Release);
                        }
                        set_pressed(vk, true);
                    }
                    WM_KEYUP | WM_SYSKEYUP => {
                        let _ = LAST_KEY_PRESS.compare_exchange(
                            vk,
                            0,
                            Ordering::AcqRel,
                            Ordering::Acquire,
                        );
                        set_pressed(vk, false);
                    }
                    _ => {}
                }
            }
        }
    }

    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn mouse_button_event(
    message: u32,
    mouse_data: u32,
) -> Option<(u16, bool)> {
    match message {
        WM_LBUTTONDOWN => Some((0x01, true)),
        WM_LBUTTONUP => Some((0x01, false)),
        WM_RBUTTONDOWN => Some((0x02, true)),
        WM_RBUTTONUP => Some((0x02, false)),
        WM_MBUTTONDOWN => Some((0x04, true)),
        WM_MBUTTONUP => Some((0x04, false)),
        WM_XBUTTONDOWN | WM_XBUTTONUP => {
            let vk = match (mouse_data >> 16) & 0xFFFF {
                1 => 0x05,
                2 => 0x06,
                _ => return None,
            };
            Some((vk, message == WM_XBUTTONDOWN))
        }
        _ => None,
    }
}

unsafe extern "system" fn mouse_hook(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code == HC_ACTION as i32 {
        let message = wparam.0 as u32;
        if matches!(
            message,
            WM_LBUTTONDOWN | WM_LBUTTONUP
                | WM_RBUTTONDOWN | WM_RBUTTONUP
                | WM_MBUTTONDOWN | WM_MBUTTONUP
                | WM_XBUTTONDOWN | WM_XBUTTONUP
        ) {
            let event = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };

            if event.dwExtraInfo != TAG
                && event.flags & LLMHF_INJECTED == 0
            {
                if let Some((vk, pressed)) =
                    mouse_button_event(message, event.mouseData)
                {
                    if pressed {
                        if !is_key_pressed(vk) {
                            LAST_MOUSE_PRESS.store(vk, Ordering::Release);
                        }
                    } else {
                        let _ = LAST_MOUSE_PRESS.compare_exchange(
                            vk,
                            0,
                            Ordering::AcqRel,
                            Ordering::Acquire,
                        );
                    }

                    set_pressed(vk, pressed);
                }
            }
        }
    }

    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

pub struct InputDriver {
    thread_id: u32,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl InputDriver {
    pub fn new() -> Self {
        Self::try_new().unwrap_or_else(|err| panic!("InputDriver startup failed: {err}"))
    }

    pub fn try_new() -> std::result::Result<Self, String> {
        let (ready_tx, ready_rx) =
            mpsc::sync_channel::<std::result::Result<u32, String>>(1);

        let thread = thread::Builder::new()
            .name("input-hook-message-loop".to_string())
            .spawn(move || {
                let mut initial_msg = MSG::default();
                unsafe {
                    let _ = PeekMessageW(
                        &mut initial_msg,
                        None,
                        0,
                        0,
                        PM_NOREMOVE,
                    );
                }

                let thread_id = unsafe { GetCurrentThreadId() };

                let keyboard: HHOOK = match unsafe {
                    SetWindowsHookExW(
                        WH_KEYBOARD_LL,
                        Some(keyboard_hook),
                        None,
                        0,
                    )
                } {
                    Ok(hook) => hook,
                    Err(err) => {
                        let _ = ready_tx.send(Err(format!(
                            "Could not install keyboard hook: {err}"
                        )));
                        return;
                    }
                };

                let mouse: HHOOK = match unsafe {
                    SetWindowsHookExW(
                        WH_MOUSE_LL,
                        Some(mouse_hook),
                        None,
                        0,
                    )
                } {
                    Ok(hook) => hook,
                    Err(err) => {
                        unsafe { let _ = UnhookWindowsHookEx(keyboard); }
                        let _ = ready_tx.send(Err(format!(
                            "Could not install mouse hook: {err}"
                        )));
                        return;
                    }
                };

                if ready_tx.send(Ok(thread_id)).is_err() {
                    unsafe {
                        let _ = UnhookWindowsHookEx(mouse);
                        let _ = UnhookWindowsHookEx(keyboard);
                    }
                    return;
                }

                // This loop must live on the same thread that installed the hooks.
                let mut msg = MSG::default();
                loop {
                    let result = unsafe { GetMessageW(&mut msg, None, 0, 0) };
                    if result.0 <= 0 {
                        break;
                    }
                    unsafe {
                        let _ = TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                    }
                }

                unsafe {
                    let _ = UnhookWindowsHookEx(mouse);
                    let _ = UnhookWindowsHookEx(keyboard);
                }
            })
            .map_err(|err| format!("Could not spawn input thread: {err}"))?;

        match ready_rx.recv() {
            Ok(Ok(thread_id)) => Ok(Self {
                thread_id,
                thread: Mutex::new(Some(thread)),
            }),
            Ok(Err(err)) => {
                let _ = thread.join();
                Err(err)
            }
            Err(_) => {
                let _ = thread.join();
                Err("Input hook thread stopped during startup".to_string())
            }
        }
    }

    pub fn stop(&self) {
        let handle = self.thread.lock().ok().and_then(|mut guard| guard.take());
        if let Some(handle) = handle {
            let posted = unsafe {
                PostThreadMessageW(
                    self.thread_id,
                    WM_QUIT,
                    WPARAM(0),
                    LPARAM(0),
                )
            };

            if posted.is_ok() {
                let _ = handle.join();
            } else {
                drop(handle);
            }

            for word in &INPUT_STATE {
                word.store(0, Ordering::Relaxed);
            }
            LAST_KEY_PRESS.store(0, Ordering::Relaxed);
            LAST_MOUSE_PRESS.store(0, Ordering::Relaxed);
        }
    }
}

impl Drop for InputDriver {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn vk_to_string(vk: u16) -> Option<String> {
    let name = match vk {
        0x01 => "M1",
        0x02 => "M2",
        0x04 => "M3",
        0x05 => "M4",
        0x06 => "M5",
        0x08 => "BACKSPACE",
        0x09 => "TAB",
        0x0C => "CLEAR",
        0x0D => "ENTER",
        0x10 => "SHIFT",
        0x11 => "CTRL",
        0x12 => "ALT",
        0x13 => "PAUSE",
        0x14 => "CAPSLOCK",
        0x1B => "ESC",
        0x20 => "SPACE",
        0x21 => "PAGEUP",
        0x22 => "PAGEDOWN",
        0x23 => "END",
        0x24 => "HOME",
        0x25 => "LEFT",
        0x26 => "UP",
        0x27 => "RIGHT",
        0x28 => "DOWN",
        0x2C => "PRINTSCREEN",
        0x2D => "INSERT",
        0x2E => "DELETE",
        0x5B => "LWIN",
        0x5C => "RWIN",
        0x5D => "APPS",
        0x5F => "SLEEP",
        0x6A => "NUMPADMULTIPLY",
        0x6B => "NUMPADADD",
        0x6C => "NUMPADSEPARATOR",
        0x6D => "NUMPADSUBTRACT",
        0x6E => "NUMPADDECIMAL",
        0x6F => "NUMPADDIVIDE",
        0x90 => "NUMLOCK",
        0x91 => "SCROLLLOCK",
        0xA0 => "LSHIFT",
        0xA1 => "RSHIFT",
        0xA2 => "LCTRL",
        0xA3 => "RCTRL",
        0xA4 => "LALT",
        0xA5 => "RALT",
        0xA6 => "BROWSERBACK",
        0xA7 => "BROWSERFORWARD",
        0xA8 => "BROWSERREFRESH",
        0xA9 => "BROWSERSTOP",
        0xAA => "BROWSERSEARCH",
        0xAB => "BROWSERFAVORITES",
        0xAC => "BROWSERHOME",
        0xAD => "VOLUMEMUTE",
        0xAE => "VOLUMEDOWN",
        0xAF => "VOLUMEUP",
        0xB0 => "MEDIANEXT",
        0xB1 => "MEDIAPREV",
        0xB2 => "MEDIASTOP",
        0xB3 => "MEDIAPLAYPAUSE",
        0xBA => "SEMICOLON",
        0xBB => "EQUALS",
        0xBC => "COMMA",
        0xBD => "MINUS",
        0xBE => "PERIOD",
        0xBF => "SLASH",
        0xC0 => "GRAVE",
        0xDB => "LBRACKET",
        0xDC => "BACKSLASH",
        0xDD => "RBRACKET",
        0xDE => "QUOTE",
        0xE2 => "OEM102",

        _ => {
            if (0x30..=0x39).contains(&vk) {
                return Some(char::from_u32(vk as u32)?.to_string());
            }
            if (0x41..=0x5A).contains(&vk) {
                return Some(char::from_u32(vk as u32)?.to_string());
            }
            if (0x60..=0x69).contains(&vk) {
                return Some(format!("NUMPAD{}", vk - 0x60));
            }
            if (0x70..=0x87).contains(&vk) {
                return Some(format!("F{}", vk - 0x6F));
            }

            return None;
        }
    };

    Some(name.to_string())
}

pub fn string_to_vk(name: &str) -> Option<u16> {
    let mut name: String = name
        .trim()
        .to_ascii_uppercase()
        .chars()
        .filter(|c| !c.is_ascii_whitespace() && !matches!(c, '-' | '_'))
        .collect();

    if let Some(rest) = name.strip_prefix("VK") {
        name = rest.to_string();
    }

    if name.len() == 1 {
        let c = name.as_bytes()[0];

        if c.is_ascii_digit() || c.is_ascii_uppercase() {
            return Some(c as u16);
        }
    }

    if let Some(digits) = name.strip_prefix("NUMPAD") {
        if digits.len() == 1 {
            let c = digits.as_bytes()[0];

            if c.is_ascii_digit() {
                return Some(0x60 + (c - b'0') as u16);
            }
        }
    }

    if let Some(digits) = name.strip_prefix('F') {
        if let Ok(n) = digits.parse::<u16>() {
            if (1..=24).contains(&n) {
                return Some(0x6F + n);
            }
        }
    }

    Some(match name.as_str() {
        "M1" | "MOUSE1" | "LBUTTON" | "LEFTMOUSE" => 0x01,
        "M2" | "MOUSE2" | "RBUTTON" | "RIGHTMOUSE" => 0x02,
        "M3" | "MOUSE3" | "MBUTTON" | "MIDDLEMOUSE" => 0x04,
        "M4" | "MOUSE4" | "XBUTTON1" => 0x05,
        "M5" | "MOUSE5" | "XBUTTON2" => 0x06,
        "BACKSPACE" | "BACK" => 0x08,
        "TAB" => 0x09,
        "CLEAR" => 0x0C,
        "ENTER" | "RETURN" => 0x0D,
        "SHIFT" => 0x10,
        "CTRL" | "CONTROL" => 0x11,
        "ALT" | "MENU" => 0x12,
        "PAUSE" => 0x13,
        "CAPSLOCK" | "CAPS" => 0x14,
        "ESC" | "ESCAPE" => 0x1B,
        "SPACE" | "SPACEBAR" => 0x20,
        "PAGEUP" | "PGUP" => 0x21,
        "PAGEDOWN" | "PGDN" => 0x22,
        "END" => 0x23,
        "HOME" => 0x24,
        "LEFT" | "ARROWLEFT" => 0x25,
        "UP" | "ARROWUP" => 0x26,
        "RIGHT" | "ARROWRIGHT" => 0x27,
        "DOWN" | "ARROWDOWN" => 0x28,
        "PRINTSCREEN" | "PRTSC" => 0x2C,
        "INSERT" | "INS" => 0x2D,
        "DELETE" | "DEL" => 0x2E,
        "LWIN" | "LEFTWIN" => 0x5B,
        "RWIN" | "RIGHTWIN" => 0x5C,
        "APPS" | "APPLICATION" => 0x5D,
        "SLEEP" => 0x5F,
        "NUMPADMULTIPLY" => 0x6A,
        "NUMPADADD" => 0x6B,
        "NUMPADSEPARATOR" => 0x6C,
        "NUMPADSUBTRACT" => 0x6D,
        "NUMPADDECIMAL" => 0x6E,
        "NUMPADDIVIDE" => 0x6F,
        "NUMLOCK" => 0x90,
        "SCROLLLOCK" => 0x91,
        "LSHIFT" | "LEFTSHIFT" => 0xA0,
        "RSHIFT" | "RIGHTSHIFT" => 0xA1,
        "LCTRL" | "LEFTCTRL" | "LEFTCONTROL" => 0xA2,
        "RCTRL" | "RIGHTCTRL" | "RIGHTCONTROL" => 0xA3,
        "LALT" | "LEFTALT" => 0xA4,
        "RALT" | "RIGHTALT" => 0xA5,
        "BROWSERBACK" => 0xA6,
        "BROWSERFORWARD" => 0xA7,
        "BROWSERREFRESH" => 0xA8,
        "BROWSERSTOP" => 0xA9,
        "BROWSERSEARCH" => 0xAA,
        "BROWSERFAVORITES" => 0xAB,
        "BROWSERHOME" => 0xAC,
        "VOLUMEMUTE" => 0xAD,
        "VOLUMEDOWN" => 0xAE,
        "VOLUMEUP" => 0xAF,
        "MEDIANEXT" => 0xB0,
        "MEDIAPREV" => 0xB1,
        "MEDIASTOP" => 0xB2,
        "MEDIAPLAYPAUSE" => 0xB3,
        "SEMICOLON" => 0xBA,
        "EQUALS" | "PLUS" => 0xBB,
        "COMMA" => 0xBC,
        "MINUS" => 0xBD,
        "PERIOD" => 0xBE,
        "SLASH" => 0xBF,
        "GRAVE" | "BACKTICK" => 0xC0,
        "LBRACKET" | "LEFTBRACKET" => 0xDB,
        "BACKSLASH" => 0xDC,
        "RBRACKET" | "RIGHTBRACKET" => 0xDD,
        "QUOTE" | "APOSTROPHE" => 0xDE,
        "OEM102" => 0xE2,

        _ => return None,
    })
}

