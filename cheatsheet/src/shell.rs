//! What Windows does for the Cheatsheet: the hot key, the tray icon, one instance only, and showing
//! and hiding the window. It has a thread and a hidden window of its own, so it works however
//! little egui runs while the Cheatsheet is hidden.

use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::Duration;

use applog::applog;
use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey};
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::core::PCWSTR;
use windows_sys::w;

use tapnotes_core::lookup::Lang;

use crate::guide::Guide;
use crate::settings::Area;

const SHOW: u32 = WM_APP + 1;
const TRAY: u32 = WM_APP + 2;
const SPEAK: u32 = WM_APP + 3;
const MENU_SHOW: usize = 1;
const MENU_QUIT: usize = 2;
const MENU_HELP: usize = 3;
const MENU_ABOUT: usize = 4;

/// The window of the Cheatsheet; 0 before there is one.
static WINDOW: AtomicIsize = AtomicIsize::new(0);
static HOT_KEY_TAKEN: AtomicBool = AtomicBool::new(false);
static QUITTING: AtomicBool = AtomicBool::new(false);
static ENGLISH: AtomicBool = AtomicBool::new(false);
/// The guide chosen in the tray menu, until the window takes it.
static ASKED: Mutex<Option<Guide>> = Mutex::new(None);
/// What Explorer sends when it has started again and lost its tray icons.
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
/// Wakes egui after something changed here.
static WAKE: std::sync::OnceLock<Box<dyn Fn() + Send + Sync>> = std::sync::OnceLock::new();

/// Whether this is a trial, which runs beside the Cheatsheet of the user: it has names and a hot key,
/// Ctrl+Alt+9, of its own. `window.ps1` starts it so.
fn trial() -> bool {
    std::env::var_os("TAPNOTES_CHEATSHEET_TRIAL").is_some()
}

/// The class of the hidden window, by which another start finds this one.
fn class() -> PCWSTR {
    if trial() { w!("TapNotesTrialShell") } else { w!("TapNotesCheatsheetShell") }
}

pub fn hot_key_taken() -> bool {
    HOT_KEY_TAKEN.load(SeqCst)
}

/// Whether `Thoát` was chosen.
pub fn quitting() -> bool {
    QUITTING.load(SeqCst)
}

/// What was chosen in the tray menu since the last call.
pub fn asked_for() -> Option<Guide> {
    ASKED.lock().unwrap().take()
}

fn lang() -> Lang {
    if ENGLISH.load(SeqCst) { Lang::En } else { Lang::Vi }
}

/// The language of the tray icon and its menu.
pub fn set_lang(lang: Lang) {
    ENGLISH.store(lang == Lang::En, SeqCst);
    // SAFETY: there is no other window of this class: only one instance runs. Before it exists nothing is sent.
    unsafe {
        let shell = FindWindowW(class(), null());
        if !shell.is_null() {
            PostMessageW(shell, SPEAK, 0, 0);
        }
    }
}

fn wake() {
    if let Some(wake) = WAKE.get() {
        wake();
    }
}

/// Whether this is the only Cheatsheet. When it is not, the other one is shown.
pub fn first_instance() -> bool {
    let name = if trial() { w!("TapNotesTrial") } else { w!("TapNotesCheatsheet") };
    // SAFETY: plain calls with constant names. The mutex is never closed: it lives as long as the process.
    unsafe {
        if !CreateMutexW(null(), 0, name).is_null() && GetLastError() != ERROR_ALREADY_EXISTS {
            return true;
        }
        // The other one may be starting.
        for _ in 0..40 {
            let other = FindWindowW(class(), null());
            if !other.is_null() {
                let mut process = 0;
                GetWindowThreadProcessId(other, &mut process);
                // Windows lets only the program just started come to the front, and that is this one.
                AllowSetForegroundWindow(process);
                PostMessageW(other, SHOW, 0, 0);
                return false;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    applog!(warn, WIN, 1, "another Cheatsheet runs but does not answer");
    false
}

/// Takes over `window`. `wake_egui` is called from another thread.
pub fn start(window: isize, wake_egui: impl Fn() + Send + Sync + 'static) {
    WINDOW.store(window, SeqCst);
    let _ = WAKE.set(Box::new(wake_egui));
    std::thread::spawn(run);
}

fn window() -> HWND {
    WINDOW.load(SeqCst) as HWND
}

pub fn visible() -> bool {
    // SAFETY: a window that is gone is not visible.
    unsafe { IsWindowVisible(window()) != 0 }
}

pub fn show() {
    let window = window();
    // SAFETY: these calls take any handle, also of a window that is gone.
    unsafe {
        ShowWindow(window, if IsIconic(window) != 0 { SW_RESTORE } else { SW_SHOW });
        SetForegroundWindow(window);
    }
    wake();
}

pub fn hide() {
    // SAFETY: as in `show`.
    unsafe { ShowWindow(window(), SW_HIDE) };
    wake();
}

fn toggle() {
    // SAFETY: as in `show`.
    if visible() && unsafe { IsIconic(window()) } == 0 { hide() } else { show() }
}

/// Where the window is, in pixels of all screens together; `None` while it is minimized or fills a screen.
pub fn place() -> Option<Area> {
    let window = window();
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: `r` outlives the call.
    let normal = unsafe { IsIconic(window) == 0 && IsZoomed(window) == 0 && GetWindowRect(window, &mut r) != 0 };
    normal.then(|| area(r))
}

pub fn move_to(x: i32, y: i32) {
    // SAFETY: as in `show`.
    unsafe { SetWindowPos(window(), null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
}

fn area(r: RECT) -> Area {
    Area { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top }
}

/// The screens without their taskbars, the main one first.
pub fn screens() -> Vec<Area> {
    unsafe extern "system" fn each(monitor: HMONITOR, _: HDC, _: *mut RECT, out: LPARAM) -> i32 {
        // SAFETY: `out` is the list below, alive until EnumDisplayMonitors returns; MONITORINFO is plain data.
        unsafe {
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(monitor, &mut info) != 0 {
                let main = info.dwFlags & MONITORINFOF_PRIMARY != 0;
                (*(out as *mut Vec<(bool, Area)>)).push((main, area(info.rcWork)));
            }
        }
        1
    }
    let mut out: Vec<(bool, Area)> = Vec::new();
    // SAFETY: `each` only writes to `out` while this call runs.
    unsafe { EnumDisplayMonitors(null_mut(), null(), Some(each), &raw mut out as LPARAM) };
    out.sort_by_key(|(main, _)| !main);
    out.into_iter().map(|(_, area)| area).collect()
}

fn run() {
    // SAFETY: the class, the window and its messages stay on this thread; every struct is zeroed plain
    // data that is filled in as Windows asks.
    unsafe {
        let instance = GetModuleHandleW(null());
        let mut class: WNDCLASSW = std::mem::zeroed();
        class.lpfnWndProc = Some(handle);
        class.hInstance = instance;
        class.lpszClassName = self::class();
        RegisterClassW(&class);
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), SeqCst);
        // Not message-only: those do not hear that the taskbar was created.
        let shell = CreateWindowExW(
            WS_EX_TOOLWINDOW, self::class(), null(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), instance, null(),
        );
        if shell.is_null() {
            applog!(error, WIN, 2, "no window for the hot key and the tray", P1(GetLastError()));
            return;
        }
        add_icon(shell);
        if RegisterHotKey(shell, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, if trial() { b'9' } else { b'N' } as u32) == 0 {
            applog!(warn, WIN, 3, "hot key taken", P1(GetLastError()));
            HOT_KEY_TAKEN.store(true, SeqCst);
            wake();
        }
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

/// The tray icon of `shell`, without a picture or a text yet.
fn icon(shell: HWND) -> NOTIFYICONDATAW {
    // SAFETY: plain data; zero means "not given".
    let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = shell;
    data.uID = 1;
    data
}

/// With what it says when pointed at.
fn named_icon(shell: HWND) -> NOTIFYICONDATAW {
    let mut data = icon(shell);
    data.uFlags = NIF_TIP;
    let tip = format!("{} (Ctrl+Alt+N)", crate::app::title(lang()));
    for (to, from) in data.szTip.iter_mut().zip(tip.encode_utf16()) {
        *to = from;
    }
    data
}

fn add_icon(shell: HWND) {
    let mut data = named_icon(shell);
    data.uFlags |= NIF_ICON | NIF_MESSAGE;
    data.uCallbackMessage = TRAY;
    // SAFETY: icon 1 is in the exe (cheatsheet.rc); `data` outlives the call.
    let added = unsafe {
        let (w, h) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
        data.hIcon = LoadImageW(GetModuleHandleW(null()), 1 as _, IMAGE_ICON, w, h, LR_SHARED) as HICON;
        Shell_NotifyIconW(NIM_ADD, &data)
    };
    if added == 0 {
        applog!(warn, WIN, 4, "no tray icon");
    }
}

fn menu(shell: HWND) {
    // SAFETY: the menu is made, shown and destroyed here.
    unsafe {
        let menu = CreatePopupMenu();
        for (id, name) in [
            (MENU_SHOW, lang().pick("Hiện", "Show")),
            (MENU_HELP, Guide::Help.name(lang())),
            (MENU_ABOUT, Guide::About.name(lang())),
            (MENU_QUIT, lang().pick("Thoát", "Quit")),
        ] {
            let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
            // Copied by Windows.
            AppendMenuW(menu, MF_STRING, id, name.as_ptr());
        }
        let mut at = POINT { x: 0, y: 0 };
        GetCursorPos(&mut at);
        // Without the focus the menu would not close when something else is clicked.
        SetForegroundWindow(shell);
        TrackPopupMenu(menu, TPM_RIGHTBUTTON, at.x, at.y, 0, shell, null());
        DestroyMenu(menu);
    }
}

unsafe extern "system" fn handle(shell: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_HOTKEY => toggle(),
        SHOW => show(),
        TRAY => match l as u32 {
            WM_LBUTTONUP => show(),
            WM_RBUTTONUP => menu(shell),
            _ => {}
        },
        WM_COMMAND if w & 0xffff == MENU_SHOW => show(),
        WM_COMMAND if matches!(w & 0xffff, MENU_HELP | MENU_ABOUT) => {
            *ASKED.lock().unwrap() = Some(if w & 0xffff == MENU_HELP { Guide::Help } else { Guide::About });
            show();
        }
        // SAFETY: the data outlives the call.
        SPEAK => unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &named_icon(shell));
        },
        WM_COMMAND if w & 0xffff == MENU_QUIT => {
            QUITTING.store(true, SeqCst);
            // SAFETY: the icon that `add_icon` added.
            unsafe { Shell_NotifyIconW(NIM_DELETE, &icon(shell)) };
            wake();
        }
        _ if message == TASKBAR_CREATED.load(SeqCst) => add_icon(shell),
        // SAFETY: passed on as it came.
        _ => return unsafe { DefWindowProcW(shell, message, w, l) },
    }
    0
}
