use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::shortcuts::{Hotkey, ShortcutSettings};
use crate::win32::*;

pub const WM_REGISTER_HOTKEYS: u32 = WM_APP + 1;
pub const WM_UNREGISTER_HOTKEYS: u32 = WM_APP + 2;
pub const WM_SESSION_ATTACHED: u32 = WM_APP + 3;
pub const WM_SESSION_DETACHED: u32 = WM_APP + 4;
pub const WM_SESSION_ACTION: u32 = WM_APP + 5;
pub const WM_OPEN_SHORTCUT_SETTINGS: u32 = WM_APP + 7;

pub const HOTKEY_MINIMIZE: usize = 1;
pub const HOTKEY_RESTORE: usize = 2;
pub const HOTKEY_CLOSE: usize = 3;
pub const HOTKEY_CONNECTION_BAR: usize = 4;

pub const ACTION_MINIMIZE: usize = 1;
pub const ACTION_RESTORE: usize = 2;
pub const ACTION_CLOSE: usize = 3;
pub const ACTION_CONNECTION_BAR: usize = 4;
/// 只收起自绘连接栏本身，不改变全屏/会话状态。
pub const ACTION_HIDE_BAR: usize = 5;

/// 「打开第 N 个连接」的全局热键 ID 基址（1..4 已被会话动作占用）。
pub const CONNECT_HOTKEY_BASE: usize = 101;

struct SessionWindow {
    main: HWND,
    session: HWND,
}

static SESSIONS: Mutex<BTreeMap<u64, SessionWindow>> = Mutex::new(BTreeMap::new());
static PENDING: LazyLock<Mutex<HashSet<u64>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
static ACTIVE_HOTKEYS: LazyLock<Mutex<[Hotkey; 4]>> =
    LazyLock::new(|| Mutex::new(ShortcutSettings::default().session_bindings()));
/// 单画面全屏时挂起所有热键：此时全部操作都走自绘连接栏，
/// 按键应当原样送到远程（包括 Ctrl+C / Ctrl+V）。
static HOTKEYS_SUSPENDED: AtomicBool = AtomicBool::new(false);

fn trace(text: &str) {
    use std::io::Write;
    use std::time::{SystemTime, UNIX_EPOCH};
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::temp_dir().join("rdpdock-hotkey-trace.log"))
    {
        let _ = writeln!(file, "[{ms}] {text}");
    }
}

#[derive(Clone, Copy)]
struct FindContext {
    process_ids: usize,
    result: isize,
}

/// 一律用窗口模式启动 mstsc：`.rdp` 里 screen mode id=1，这里不传 `/f`。
/// 全屏由 RDPDock 自己摆位，mstsc 原生全屏窗口无法可靠控制。
pub fn connect(main: HWND, path: &Path) -> std::io::Result<u64> {
    // RDPDOCK_MSTSC 可替换远程桌面客户端（自测时用假会话进程验证全屏/最小化/还原链路）。
    let program = std::env::var_os("RDPDOCK_MSTSC").unwrap_or_else(|| "mstsc.exe".into());
    let mut child = Command::new(program).arg(path).spawn()?;
    let root = child.id() as u64;
    PENDING.lock().unwrap().insert(root);
    thread::spawn(move || monitor_session(main, root, &mut child));
    Ok(root)
}

pub fn edit(path: &Path) -> std::io::Result<Child> {
    Command::new("mstsc.exe").arg("/edit").arg(path).spawn()
}

/// 连接栏按钮只发消息，不再注入任何按键、不再碰 mstsc 原生连接栏。
pub fn handle_action(main: HWND, action: usize) {
    if main != 0 && action != 0 {
        unsafe {
            let _ = PostMessageW(main, WM_SESSION_ACTION, action, 0);
        }
    }
}

pub fn focus_remote_input(session: HWND) {
    if session == 0 || unsafe { IsWindow(session) } == 0 {
        return;
    }
    let input = remote_input_window(session);
    if input == 0 {
        return;
    }
    unsafe {
        let current_thread = GetCurrentThreadId();
        let input_thread = GetWindowThreadProcessId(input, std::ptr::null_mut());
        if input_thread != 0
            && input_thread != current_thread
            && AttachThreadInput(current_thread, input_thread, TRUE) != 0
        {
            let _ = SetFocus(input);
            let _ = AttachThreadInput(current_thread, input_thread, 0);
        } else {
            let _ = SetFocus(input);
        }
    }
}

pub fn activate_remote_window(session: HWND) {
    if session == 0 || unsafe { IsWindow(session) } == 0 {
        return;
    }
    unsafe {
        let current_thread = GetCurrentThreadId();
        let foreground = GetForegroundWindow();
        let foreground_thread = GetWindowThreadProcessId(foreground, std::ptr::null_mut());
        let attached = foreground_thread != 0
            && foreground_thread != current_thread
            && AttachThreadInput(current_thread, foreground_thread, TRUE) != 0;
        let _ = BringWindowToTop(session);
        let _ = SetForegroundWindow(session);
        if attached {
            let _ = AttachThreadInput(current_thread, foreground_thread, 0);
        }
    }
    focus_remote_input(session);
}

fn remote_input_window(session: HWND) -> HWND {
    unsafe {
        let mut name = [0u16; 64];
        let length = GetClassNameW(session, name.as_mut_ptr(), name.len() as i32);
        let name = String::from_utf16_lossy(&name[..length.max(0) as usize]);
        if name == "IHWindowClass" {
            return session;
        }
        let mut child = GetWindow(session, GW_CHILD);
        while child != 0 {
            let input = remote_input_window(child);
            if input != 0 {
                return input;
            }
            child = GetWindow(child, GW_HWNDNEXT);
        }
    }
    0
}

pub fn register_hotkeys(main: HWND, _root: usize, _session: isize, shortcuts: &ShortcutSettings) {
    if main == 0 || HOTKEYS_SUSPENDED.load(Ordering::Acquire) {
        return;
    }
    let bindings = shortcuts.session_bindings();
    *ACTIVE_HOTKEYS.lock().unwrap() = bindings;
    activate_hotkeys(main, bindings);
}

fn activate_hotkeys(main: HWND, bindings: [Hotkey; 4]) {
    if HOTKEYS_SUSPENDED.load(Ordering::Acquire) {
        return;
    }
    unregister_registered_hotkeys(main);
    for (index, hotkey) in bindings.iter().enumerate() {
        let ok = unsafe {
            RegisterHotKey(
                main,
                (HOTKEY_MINIMIZE + index) as i32,
                hotkey.modifiers | MOD_NOREPEAT,
                hotkey.key as u32,
            )
        };
        trace(&format!(
            "RegisterHotKey id={} key={} mods={} ok={} err={}",
            HOTKEY_MINIMIZE + index,
            hotkey.key,
            hotkey.modifiers,
            ok,
            unsafe { GetLastError() }
        ));
    }
}

/// 全局连接热键：本机窗口模式 / 4 屏 9 屏时可用；单画面全屏时挂起。
pub fn register_connect_hotkeys(main: HWND, shortcuts: &ShortcutSettings) {
    if main == 0 || HOTKEYS_SUSPENDED.load(Ordering::Acquire) {
        return;
    }
    unsafe {
        for index in 0..crate::shortcuts::SEARCH {
            let _ = UnregisterHotKey(main, (CONNECT_HOTKEY_BASE + index) as i32);
        }
        for index in 0..crate::shortcuts::SEARCH {
            let hotkey = shortcuts.get(index);
            if hotkey.key == 0 {
                continue;
            }
            let ok = RegisterHotKey(
                main,
                (CONNECT_HOTKEY_BASE + index) as i32,
                hotkey.modifiers | MOD_NOREPEAT,
                hotkey.key as u32,
            );
            trace(&format!(
                "RegisterHotKey connect index={} key={} ok={} err={}",
                index,
                hotkey.key,
                ok,
                GetLastError()
            ));
        }
    }
}

/// 录快捷键时先撤掉连接热键，否则按键会被系统吞掉，录入框收不到。
pub fn unregister_connect_hotkeys(main: HWND) {
    if main == 0 {
        return;
    }
    unsafe {
        for index in 0..crate::shortcuts::SEARCH {
            let _ = UnregisterHotKey(main, (CONNECT_HOTKEY_BASE + index) as i32);
        }
    }
}

pub fn connect_index_from_hotkey(id: usize) -> Option<usize> {
    (CONNECT_HOTKEY_BASE..CONNECT_HOTKEY_BASE + crate::shortcuts::SEARCH)
        .contains(&id)
        .then(|| id - CONNECT_HOTKEY_BASE)
}

pub fn refresh_hotkeys(main: HWND, shortcuts: &ShortcutSettings) {
    if HOTKEYS_SUSPENDED.load(Ordering::Acquire) {
        return;
    }
    if !SESSIONS.lock().unwrap().is_empty() || !PENDING.lock().unwrap().is_empty() {
        register_hotkeys(main, 0, 0, shortcuts);
    } else {
        unregister_hotkeys(main);
    }
}

pub fn hotkeys_suspended() -> bool {
    HOTKEYS_SUSPENDED.load(Ordering::Acquire)
}

/// 单画面全屏 ⇄ 窗口模式之间切换时统一启停热键。
/// 挂起时把所有全局热键注销，按键就会原样进入远程会话（Ctrl+C/V 不再被吃掉）。
pub fn set_hotkeys_suspended(main: HWND, suspended: bool, shortcuts: &ShortcutSettings) {
    if HOTKEYS_SUSPENDED.swap(suspended, Ordering::AcqRel) == suspended {
        return;
    }
    trace(&format!("hotkeys suspended={suspended}"));
    if suspended {
        unregister_registered_hotkeys(main);
        unregister_connect_hotkeys(main);
    } else {
        register_connect_hotkeys(main, shortcuts);
        if !SESSIONS.lock().unwrap().is_empty() || !PENDING.lock().unwrap().is_empty() {
            register_hotkeys(main, 0, 0, shortcuts);
        }
    }
}

fn unregister_registered_hotkeys(main: HWND) {
    unsafe {
        let _ = UnregisterHotKey(main, HOTKEY_MINIMIZE as i32);
        let _ = UnregisterHotKey(main, HOTKEY_RESTORE as i32);
        let _ = UnregisterHotKey(main, HOTKEY_CLOSE as i32);
        let _ = UnregisterHotKey(main, HOTKEY_CONNECTION_BAR as i32);
    }
}

pub fn unregister_hotkeys(main: HWND) {
    if main == 0 {
        return;
    }
    unregister_registered_hotkeys(main);
}

pub fn shutdown_hotkeys(main: HWND) {
    if main == 0 {
        return;
    }
    HOTKEYS_SUSPENDED.store(false, Ordering::Release);
    unregister_connect_hotkeys(main);
    unregister_hotkeys(main);
}

pub fn hotkey_action(id: usize) -> usize {
    match id {
        HOTKEY_MINIMIZE => ACTION_MINIMIZE,
        HOTKEY_RESTORE => ACTION_RESTORE,
        HOTKEY_CLOSE => ACTION_CLOSE,
        HOTKEY_CONNECTION_BAR => ACTION_CONNECTION_BAR,
        _ => 0,
    }
}

pub fn disconnect(root: u64) {
    let was_pending = PENDING.lock().unwrap().remove(&root);
    let entry = SESSIONS.lock().unwrap().remove(&root);
    if entry.is_none() && was_pending {
        let _ = Command::new("taskkill.exe")
            .args(["/PID", &root.to_string(), "/T", "/F"])
            .output();
    }
    if let Some(entry) = entry {
        unregister_if_empty(entry.main);
        unsafe {
            let _ = PostMessageW(entry.main, WM_SESSION_DETACHED, root as usize, 0);
            if entry.session != 0 && IsWindow(entry.session) != 0 {
                let _ = PostMessageW(entry.session, WM_CLOSE, 0, 0);
            }
        }
    }
}

pub fn disconnect_all(main: HWND) {
    let roots: Vec<u64> = SESSIONS
        .lock()
        .unwrap()
        .iter()
        .filter_map(|(&root, entry)| (entry.main == main).then_some(root))
        .chain(PENDING.lock().unwrap().iter().copied())
        .collect();
    for root in roots {
        disconnect(root);
    }
    unregister_hotkeys(main);
}

fn unregister_if_empty(main: HWND) {
    if !SESSIONS.lock().unwrap().is_empty() || !PENDING.lock().unwrap().is_empty() {
        return;
    }
    unregister_hotkeys(main);
}

fn monitor_session(main: HWND, root: u64, child: &mut Child) {
    let mut active_session = 0isize;
    let mut candidate_session = 0isize;
    let mut candidate_since = Instant::now();
    loop {
        if child.try_wait().ok().flatten().is_some() {
            deactivate(main, root);
            return;
        }
        let ids = descendant_process_ids(root as u32);
        if let Some(session) = find_session_window(&ids) {
            if session != active_session {
                if candidate_session != session {
                    candidate_session = session;
                    candidate_since = Instant::now();
                } else if candidate_since.elapsed() >= Duration::from_millis(750) {
                    active_session = session;
                    activate(main, session, root);
                }
            }
        } else {
            candidate_session = 0;
        }
        thread::sleep(Duration::from_millis(200));
    }
}

fn activate(main: HWND, session: HWND, root: u64) {
    {
        use std::io::Write;
        if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("rdpdock-attach-trace.log")) {
            let _ = writeln!(log, "session activate root={root} session={session}");
        }
    }
    if !PENDING.lock().unwrap().remove(&root) {
        return;
    }
    {
        let mut sessions = SESSIONS.lock().unwrap();
        sessions.insert(root, SessionWindow { main, session });
    }
    unsafe {
        let _ = PostMessageW(main, WM_SESSION_ATTACHED, root as usize, session as isize);
        let _ = PostMessageW(main, WM_REGISTER_HOTKEYS, root as usize, session as isize);
    }
}

fn deactivate(main: HWND, root: u64) {
    PENDING.lock().unwrap().remove(&root);
    let removed_entry = SESSIONS.lock().unwrap().remove(&root);
    if main != 0 {
        unsafe {
            let _ = PostMessageW(main, WM_SESSION_DETACHED, root as usize, 0);
            if removed_entry.is_some()
                && SESSIONS.lock().unwrap().is_empty()
                && PENDING.lock().unwrap().is_empty()
            {
                let _ = PostMessageW(main, WM_UNREGISTER_HOTKEYS, 0, 0);
            }
        }
    }
}

fn descendant_process_ids(root: u32) -> HashSet<u32> {
    let mut ids = HashSet::from([root]);
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == -1 {
        return ids;
    }
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut pairs = Vec::new();
    unsafe {
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                pairs.push((entry.th32ProcessID, entry.th32ParentProcessID));
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snapshot);
    }
    loop {
        let mut changed = false;
        for &(pid, parent) in &pairs {
            if ids.contains(&parent) && ids.insert(pid) {
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    ids
}

fn find_session_window(ids: &HashSet<u32>) -> Option<HWND> {
    let mut context = FindContext {
        process_ids: ids as *const HashSet<u32> as usize,
        result: 0,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_window), &mut context as *mut FindContext as isize);
    }
    (context.result != 0).then_some(context.result)
}

unsafe extern "system" fn enum_window(window: HWND, parameter: LPARAM) -> BOOL {
    let context = &mut *(parameter as *mut FindContext);
    let mut pid = 0;
    GetWindowThreadProcessId(window, &mut pid);
    let ids = &*(context.process_ids as *const HashSet<u32>);
    if ids.contains(&pid) {
        let mut name = [0u16; 256];
        let length = GetClassNameW(window, name.as_mut_ptr(), name.len() as i32);
        let name = String::from_utf16_lossy(&name[..length as usize]);
        if name == "TscShellContainerClass" {
            context.result = window;
            return 0;
        }
    }
    TRUE
}
