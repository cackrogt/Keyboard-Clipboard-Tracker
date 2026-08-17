use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};
use std::thread::{self, JoinHandle};

use kct_core::CaptureEvent;
use windows::core::w;
use windows::Win32::Foundation::{HGLOBAL, HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, GetClipboardData, OpenClipboard,
    RemoveClipboardFormatListener,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, PostQuitMessage,
    RegisterClassW, TranslateMessage, WM_CLIPBOARDUPDATE, WM_DESTROY, WNDCLASSW, WS_EX_NOACTIVATE,
};

static CLIPBOARD_SENDER: OnceLock<Sender<CaptureEvent>> = OnceLock::new();
static LAST_CLIPBOARD: Mutex<Option<String>> = Mutex::new(None);

pub fn start_clipboard_listener(sender: Sender<CaptureEvent>) -> JoinHandle<()> {
    CLIPBOARD_SENDER
        .set(sender)
        .expect("clipboard listener already started");

    thread::spawn(|| unsafe {
        run_clipboard_message_loop();
    })
}

unsafe fn run_clipboard_message_loop() {
    let instance = GetModuleHandleW(None).expect("module handle");
    let hinstance: HINSTANCE = instance.into();
    let class_name = w!("KctClipboardListener");

    let wc = WNDCLASSW {
        lpfnWndProc: Some(clipboard_window_proc),
        hInstance: hinstance,
        lpszClassName: class_name,
        ..Default::default()
    };
    RegisterClassW(&wc);

    let hwnd = CreateWindowExW(
        WS_EX_NOACTIVATE,
        class_name,
        w!(""),
        Default::default(),
        0,
        0,
        0,
        0,
        HWND::default(),
        None,
        hinstance,
        None,
    )
    .expect("create clipboard listener window");

    AddClipboardFormatListener(hwnd).expect("register clipboard listener");

    let mut msg = std::mem::zeroed();
    while GetMessageW(&mut msg, hwnd, 0, 0).as_bool() {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }

    let _ = RemoveClipboardFormatListener(hwnd);
}

unsafe extern "system" fn clipboard_window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CLIPBOARDUPDATE => {
            if let Some(text) = unsafe { read_clipboard_text() } {
                let is_duplicate = LAST_CLIPBOARD
                    .lock()
                    .map(|guard| guard.as_ref() == Some(&text))
                    .unwrap_or(false);

                if !is_duplicate {
                    if let Ok(mut guard) = LAST_CLIPBOARD.lock() {
                        *guard = Some(text.clone());
                    }
                    if let Some(sender) = CLIPBOARD_SENDER.get() {
                        let _ = sender.send(CaptureEvent::Clipboard(text));
                    }
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe fn read_clipboard_text() -> Option<String> {
    unsafe { OpenClipboard(HWND::default()) }.ok()?;

    let result = (|| {
        let handle = unsafe { GetClipboardData(CF_UNICODETEXT.0 as u32) }
            .ok()
            .ok_or(())?;
        let global = HGLOBAL(handle.0);
        let ptr = unsafe { GlobalLock(global) } as *const u16;
        if ptr.is_null() {
            return Err(());
        }
        let mut len = 0usize;
        while unsafe { *ptr.add(len) } != 0 {
            len += 1;
        }
        let text =
            String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(ptr, len) });
        unsafe { GlobalUnlock(global) };
        Ok(text)
    })();

    unsafe { let _ = CloseClipboard(); };
    result.ok()
}
