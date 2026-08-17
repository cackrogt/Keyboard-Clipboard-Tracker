use std::path::Path;

use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForegroundInfo {
    pub app: String,
    pub window_title: String,
}

pub fn get_foreground_info() -> ForegroundInfo {
    unsafe {
        let hwnd = GetForegroundWindow();
        ForegroundInfo {
            app: process_name_from_hwnd(hwnd).unwrap_or_else(|| "unknown".to_owned()),
            window_title: window_title_from_hwnd(hwnd),
        }
    }
}

unsafe fn window_title_from_hwnd(hwnd: HWND) -> String {
    let mut buffer = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd, &mut buffer) };
    if len == 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buffer[..len as usize])
}

unsafe fn process_name_from_hwnd(hwnd: HWND) -> Option<String> {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == 0 {
        return None;
    }

    let process = unsafe {
        OpenProcess(
            PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ,
            false,
            pid,
        )
    }
    .ok()?;

    let name = unsafe { query_process_image_name(process) };
    unsafe {
        let _ = CloseHandle(process);
    }
    name.map(|path| {
        Path::new(&path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("unknown")
            .to_owned()
    })
}

unsafe fn query_process_image_name(process: HANDLE) -> Option<String> {
    let mut buffer = [0u16; 1024];
    let mut size = buffer.len() as u32;
    unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut size,
        )
    }
    .ok()?;
    Some(String::from_utf16_lossy(&buffer[..size as usize]))
}
