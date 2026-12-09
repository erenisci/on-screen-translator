//! Two small pieces of the Windows shell: the clipboard and "open this link".
//!
//! Both are a few Win32 calls, which is less code to audit than a plugin and
//! grants the webview nothing (invariant 8) — the frontend asks the core, and
//! the core decides.

use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const CF_UNICODETEXT: u32 = 13;

/// Put `text` on the clipboard as Unicode text.
pub fn copy_text(text: &str) -> Result<(), String> {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();

    // Another process can hold the clipboard for a moment (clipboard
    // managers, RDP). A few short retries beat a spurious failure.
    let mut opened = false;
    for _ in 0..10 {
        // SAFETY: no owner window; released by CloseClipboard below.
        if unsafe { OpenClipboard(Some(HWND::default())) }.is_ok() {
            opened = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    if !opened {
        return Err("clipboard is busy".into());
    }

    // SAFETY: the clipboard is open for this thread. The global block is
    // handed to the system by SetClipboardData and freed by us only if that
    // call fails, which is the documented ownership contract.
    let result = unsafe {
        (|| -> Result<(), String> {
            EmptyClipboard().map_err(|e| format!("EmptyClipboard {:#x}", e.code().0))?;
            let block = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2)
                .map_err(|e| format!("GlobalAlloc {:#x}", e.code().0))?;
            let target = GlobalLock(block) as *mut u16;
            if target.is_null() {
                let _ = GlobalFree(Some(block));
                return Err("GlobalLock failed".into());
            }
            std::ptr::copy_nonoverlapping(wide.as_ptr(), target, wide.len());
            let _ = GlobalUnlock(block);
            if let Err(e) = SetClipboardData(CF_UNICODETEXT, Some(HANDLE(block.0))) {
                let _ = GlobalFree(Some(block));
                return Err(format!("SetClipboardData {:#x}", e.code().0));
            }
            Ok(())
        })()
    };
    // SAFETY: matched with the successful OpenClipboard above.
    let _ = unsafe { CloseClipboard() };
    result
}

/// Open a URL with the user's default handler. The caller is responsible for
/// the allowlist (`ipc::open_external`).
pub fn open_url(url: &str) -> Result<(), String> {
    // SAFETY: valid wide strings; ShellExecuteW does not retain them.
    let instance = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(url),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    // Documented: a value above 32 means success.
    if instance.0 as isize > 32 {
        Ok(())
    } else {
        Err(format!("ShellExecuteW returned {}", instance.0 as isize))
    }
}
