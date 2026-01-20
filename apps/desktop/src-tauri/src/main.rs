#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use tauri::{Manager, AppHandle};
use std::thread;
use std::mem::size_of;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::core::{PCWSTR, w};

#[derive(Clone, serde::Serialize)]
struct RawKeyEvent {
    scancode: u16,
    vkey: u16,
    flags: u32,
    is_up: bool,
}

fn start_input_listener(app_handle: AppHandle) {
    thread::spawn(move || {
        unsafe {
            let instance = GetModuleHandleW(None).unwrap();
            let class_name = w!("KeyForgeInputWatcher");

            let wc = WNDCLASSW {
                hInstance: instance,
                lpszClassName: class_name,
                lpfnWndProc: Some(wnd_proc),
                ..Default::default()
            };

            RegisterClassW(&wc);

            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                class_name,
                w!("KeyForge Input Watcher"),
                WINDOW_STYLE(0),
                0, 0, 0, 0,
                HWND_MESSAGE, 
                HMENU(0),
                instance,
                None,
            );

            if hwnd.0 == 0 {
                eprintln!("Failed to create message window");
                return;
            }

            // Register Raw Input
            let device = RAWINPUTDEVICE {
                usUsagePage: 1, // Generic Desktop
                usUsage: 6,     // Keyboard
                dwFlags: RIDEV_INPUTSINK, // Inputsink to get background events
                hwndTarget: hwnd,
            };

            if RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32).is_err() {
                 eprintln!("Failed to register raw input device");
                 return;
            }
            
            // Store app_handle in a thread-local or use a global if strictly necessary, 
            // but for a simple loop, we can't easily pass it to wnd_proc without SetWindowLongPtr.
            // For simplicity in Milestone 1, we will just print to stdout, 
            // or we use a channel? 
            // Actually, wnd_proc is static. We need to pass data to it.
            // Let's use SetWindowLongPtr to store a pointer to a struct containing the AppHandle.
            
            // But wait, SetWindowLongPtr is unsafe and complex with Rust types.
            // Alternative: Use a Global/Lazy static for the channel to the main thread? 
            // Or simpler: Just run the message loop here and handle messages inline if possible? 
            // No, DispatchMessageW sends it to wnd_proc.
            
            // Let's stick to a simpler approach for Milestone 1:
            // We'll just define the wnd_proc to print for now, 
            // and we can try to use a global channel (lazy_static or std::sync::OnceLock) 
            // to send events back to the main thread or directly to Tauri.
            
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).into() {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    });
}

// Global channel for simplicity in this milestone (Production code would use proper state management)
static mut GLOBAL_APP_HANDLE: Option<AppHandle> = None;

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_INPUT {
        let mut size = 0;
        GetRawInputData(
            HRAWINPUT(lparam.0),
            RID_INPUT,
            None,
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        );

        if size > 0 {
            let mut buffer = vec![0u8; size as usize];
            GetRawInputData(
                HRAWINPUT(lparam.0),
                RID_INPUT,
                Some(buffer.as_mut_ptr() as _),
                &mut size,
                size_of::<RAWINPUTHEADER>() as u32,
            );

            let raw = &*(buffer.as_ptr() as *const RAWINPUT);
            if raw.header.dwType == RIM_TYPEKEYBOARD {
                let key = raw.data.keyboard;
                let event = RawKeyEvent {
                    scancode: key.MakeCode,
                    vkey: key.VKey,
                    flags: key.Flags as u32,
                    is_up: (key.Flags as u32 & RI_KEY_BREAK) != 0,
                };
                
                // Emit to Tauri
                 if let Some(handle) = &GLOBAL_APP_HANDLE {
                     let _ = handle.emit_all("raw-key", &event);
                 }
                 
                 // Debug print
                 println!("RAW KEY | ScanCode: {} | VKey: {} | Flags: {}", event.scancode, event.vkey, event.flags);
            }
        }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}
use windows::Win32::System::ProcessStatus::K32GetModuleBaseNameW;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};

fn start_window_watcher(app_handle: AppHandle) {
    thread::spawn(move || {
        let mut last_process = String::new();
        
        loop {
            thread::sleep(std::time::Duration::from_millis(500));
            
            unsafe {
                let hwnd = GetForegroundWindow();
                if hwnd.0 == 0 { continue; }

                let mut pid = 0;
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                
                if pid != 0 {
                    let process_handle = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid);
                    if let Ok(handle) = process_handle {
                         let mut buffer = [0u16; 260];
                         let len = K32GetModuleBaseNameW(handle, None, &mut buffer);
                         if len > 0 {
                             let name = String::from_utf16_lossy(&buffer[..len as usize]);
                             
                             if name != last_process {
                                 last_process = name.clone();
                                 let _ = app_handle.emit_all("active-window", &last_process);
                                 println!("Active Window: {}", last_process);
                             }
                         }
                         let _ = windows::Win32::Foundation::CloseHandle(handle);
                    }
                }
            }
        }
    });
}
// ... existing code ...

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            unsafe {
                GLOBAL_APP_HANDLE = Some(app.handle());
            }
            start_input_listener(app.handle());
            start_window_watcher(app.handle());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error running tauri app");
}
