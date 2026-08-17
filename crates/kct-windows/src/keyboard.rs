use std::sync::mpsc::Sender;
use std::thread::{self, JoinHandle};

use kct_core::{CaptureEvent, KeyAction};
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardState, MapVirtualKeyW, ToUnicode, MAPVK_VK_TO_VSC,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

static HOOK_SENDER: std::sync::OnceLock<Sender<CaptureEvent>> = std::sync::OnceLock::new();

pub fn start_keyboard_hook(sender: Sender<CaptureEvent>) -> JoinHandle<()> {
    HOOK_SENDER
        .set(sender)
        .expect("keyboard hook already started");

    thread::spawn(|| unsafe {
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), HINSTANCE::default(), 0)
            .expect("failed to install keyboard hook");

        let mut msg = std::mem::zeroed();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            DispatchMessageW(&msg);
        }

        let _ = UnhookWindowsHookEx(hook);
    })
}

unsafe extern "system" fn keyboard_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code == HC_ACTION as i32 {
        let msg = wparam.0 as u32;
        if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
            let kb = unsafe { *(lparam.0 as *const KBDLLHOOKSTRUCT) };
            if let Some(sender) = HOOK_SENDER.get() {
                let action = unsafe { translate_key(kb.vkCode, kb.scanCode) };
                let _ = sender.send(CaptureEvent::Key(action));
            }
        }
    }

    unsafe { CallNextHookEx(HHOOK::default(), code, wparam, lparam) }
}

unsafe fn translate_key(vk_code: u32, scan_code: u32) -> KeyAction {
    match vk_code {
        0x08 => return KeyAction::Backspace,
        0x0D => return KeyAction::Enter,
        _ => {}
    }

    let mut keyboard_state = [0u8; 256];
    if unsafe { GetKeyboardState(&mut keyboard_state) }.is_err() {
        return KeyAction::Ignore;
    }

    let scan = if scan_code != 0 {
        scan_code
    } else {
        unsafe { MapVirtualKeyW(vk_code, MAPVK_VK_TO_VSC) }
    };

    let mut buffer = [0u16; 4];
    let written = unsafe {
        ToUnicode(
            vk_code,
            scan,
            Some(&keyboard_state),
            &mut buffer,
            0,
        )
    };

    if written == 1 {
        if let Some(ch) = char::from_u32(buffer[0] as u32) {
            return KeyAction::Char(ch);
        }
    }

    KeyAction::Ignore
}
