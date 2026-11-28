use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::process::{Child, Command};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{LazyLock, Mutex};
use std::thread;
use std::time::Duration;

use crate::shortcuts::{Hotkey, ShortcutSettings};
use crate::win32::*;

pub const WM_REGISTER_HOTKEYS: u32 = WM_APP + 1;
pub const WM_UNREGISTER_HOTKEYS: u32 = WM_APP + 2;
pub const WM_SESSION_ATTACHED: u32 = WM_APP + 3;
pub const WM_SESSION_DETACHED: u32 = WM_APP + 4;
pub const WM_SESSION_ACTION: u32 = WM_APP + 5;
pub const HOTKEY_MINIMIZE: usize = 1;
pub const HOTKEY_RESTORE: usize = 2;
pub const HOTKEY_CLOSE: usize = 3;
pub const ACTION_MINIMIZE: usize = 1;
pub const ACTION_RESTORE: usize = 2;
pub const ACTION_CLOSE: usize = 3;

struct SessionWindow {
    main: HWND,
    session: HWND,
}

static SESSIONS: Mutex<BTreeMap<u64, SessionWindow>> = Mutex::new(BTreeMap::new());
static PENDING: LazyLock<Mutex<HashSet<u64>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
static KEYBOARD_HOOK: Mutex<isize> = Mutex::new(0);
static HOOK_MAIN: AtomicIsize = AtomicIsize::new(0);
static HOOK_SESSION: AtomicIsize = AtomicIsize::new(0);
static ACTIVE_HOTKEYS: LazyLock<Mutex<[Hotkey; 3]>> =
    LazyLock::new(|| Mutex::new(ShortcutSettings::default().session_bindings()));

#[derive(Clone, Copy)]
struct FindContext {
    process_ids: usize,
    result: isize,
}

pub fn connect(main: HWND, path: &Path) -> std::io::Result<u64> {
    let mut child = Command::new("mstsc.exe").arg(path).spawn()?;
    let root = child.id() as u64;
    PENDING.lock().unwrap().insert(root);
    thread::spawn(move || monitor_session(main, root, &mut child));
    Ok(root)
}

pub fn edit(path: &Path) -> std::io::Result<Child> {
    Command::new("mstsc.exe").arg("/edit").arg(path).spawn()
}

pub fn handle_action(main: HWND, action: usize) {
    if main != 0 && action != 0 {
        unsafe {
            let _ = PostMessageW(main, WM_SESSION_ACTION, action, 0);
        }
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
    loop {
        if child.try_wait().ok().flatten().is_some() {
            deactivate(main, root);
            return;
        }
        let ids = descendant_process_ids(root as u32);
        if let Some(session) = find_session_window(&ids) {
            if active_session != session {
                active_session = session;
                activate(main, session, root);
            }
        }
        thread::sleep(Duration::from_millis(200));
    }
}

fn activate(main: HWND, session: HWND, root: u64) {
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
    let removed = SESSIONS.lock().unwrap().remove(&root).is_some();
    if main != 0 {
        unsafe {
            let _ = PostMessageW(main, WM_SESSION_DETACHED, root as usize, 0);
            if removed && SESSIONS.lock().unwrap().is_empty() && PENDING.lock().unwrap().is_empty()
            {
                let _ = PostMessageW(main, WM_UNREGISTER_HOTKEYS, 0, 0);
            }
        }
    }
}

pub fn register_hotkeys(main: HWND, _root: usize, _session: isize, shortcuts: &ShortcutSettings) {
    if main == 0 {
        return;
    }
    let bindings = shortcuts.session_bindings();
    *ACTIVE_HOTKEYS.lock().unwrap() = bindings;
    install_hotkeys(main, bindings);
}

fn install_hotkeys(main: HWND, bindings: [Hotkey; 3]) {
    if main == 0 {
        return;
    }
    unregister_hotkeys(main);
    HOOK_MAIN.store(main, Ordering::Release);
    HOOK_SESSION.store(1, Ordering::Release);
    let module = unsafe { GetModuleHandleW(std::ptr::null()) };
    let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), module, 0) };
    *KEYBOARD_HOOK.lock().unwrap() = hook;
    unsafe {
        for (index, hotkey) in bindings.iter().enumerate() {
            let _ = RegisterHotKey(
                main,
                (HOTKEY_MINIMIZE + index) as i32,
                hotkey.modifiers | MOD_NOREPEAT,
                hotkey.key as u32,
            );
        }
    }
}

pub fn refresh_hotkeys(main: HWND, shortcuts: &ShortcutSettings) {
    if !SESSIONS.lock().unwrap().is_empty() || !PENDING.lock().unwrap().is_empty() {
        register_hotkeys(main, 0, 0, shortcuts);
    } else {
        unregister_hotkeys(main);
    }
}

pub fn ensure_hotkeys(main: HWND) {
    if (!SESSIONS.lock().unwrap().is_empty() || !PENDING.lock().unwrap().is_empty())
        && *KEYBOARD_HOOK.lock().unwrap() == 0
    {
        install_hotkeys(main, *ACTIVE_HOTKEYS.lock().unwrap());
    }
}

pub fn unregister_hotkeys(main: HWND) {
    if main == 0 {
        return;
    }
    HOOK_MAIN.store(0, Ordering::Release);
    HOOK_SESSION.store(0, Ordering::Release);
    let hook = std::mem::replace(&mut *KEYBOARD_HOOK.lock().unwrap(), 0);
    if hook != 0 {
        unsafe {
            let _ = UnhookWindowsHookEx(hook);
        }
    }
    unsafe {
        let _ = UnregisterHotKey(main, HOTKEY_MINIMIZE as i32);
        let _ = UnregisterHotKey(main, HOTKEY_RESTORE as i32);
        let _ = UnregisterHotKey(main, HOTKEY_CLOSE as i32);
    }
}

pub fn hotkey_action(id: usize) -> usize {
    match id {
        HOTKEY_MINIMIZE => ACTION_MINIMIZE,
        HOTKEY_RESTORE => ACTION_RESTORE,
        HOTKEY_CLOSE => ACTION_CLOSE,
        _ => 0,
    }
}

unsafe extern "system" fn keyboard_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let session = HOOK_SESSION.load(Ordering::Acquire);
    let main = HOOK_MAIN.load(Ordering::Acquire);
    if code >= 0
        && session != 0
        && main != 0
        && (wparam as u32 == WM_KEYDOWN || wparam as u32 == WM_SYSKEYDOWN)
    {
        let key = &*(lparam as *const KBDLLHOOKSTRUCT);
        let pressed = Hotkey::pressed(key.vkCode as u16);
        if !pressed.is_modifier() && key.flags & LLKHF_REPEATED == 0 {
            let bindings = *ACTIVE_HOTKEYS.lock().unwrap();
            if let Some(position) = bindings.iter().position(|hotkey| *hotkey == pressed) {
                handle_action(main, HOTKEY_MINIMIZE + position);
                return 1;
            }
        }
    }
    CallNextHookEx(0, code, wparam, lparam)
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
