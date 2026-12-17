#![allow(non_snake_case)]

use std::ffi::c_void;

pub type HWND = isize;
pub type HINSTANCE = isize;
pub type HMENU = isize;
pub type HICON = isize;
pub type HCURSOR = isize;
pub type HBRUSH = isize;
pub type HFONT = isize;
pub type HGDIOBJ = isize;
pub type HDC = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type LRESULT = isize;
pub type BOOL = i32;
pub type COLORREF = u32;

pub const TRUE: BOOL = 1;
pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
pub const WS_POPUP: u32 = 0x80000000;
pub const WS_CAPTION: u32 = 0x00C00000;
pub const WS_MAXIMIZEBOX: u32 = 0x00010000;
pub const WS_MINIMIZEBOX: u32 = 0x00020000;
pub const WS_THICKFRAME: u32 = 0x00040000;
pub const WS_SYSMENU: u32 = 0x00080000;
pub const WS_CHILD: u32 = 0x40000000;
pub const WS_VISIBLE: u32 = 0x10000000;
pub const WS_MAXIMIZE: u32 = 0x01000000;
pub const WS_TABSTOP: u32 = 0x00010000;
pub const WS_VSCROLL: u32 = 0x00200000;
pub const WS_HSCROLL: u32 = 0x00100000;
pub const WS_BORDER: u32 = 0x00800000;
pub const WS_CLIPCHILDREN: u32 = 0x02000000;
pub const WS_CLIPSIBLINGS: u32 = 0x04000000;
pub const WS_EX_APPWINDOW: u32 = 0x00040000;
pub const WS_EX_TOPMOST: u32 = 0x00000008;
pub const WS_EX_TOOLWINDOW: u32 = 0x00000080;
pub const WS_EX_WINDOWEDGE: u32 = 0x00000100;
pub const WS_EX_CLIENTEDGE: u32 = 0x00000200;
pub const WS_EX_DLGMODALFRAME: u32 = 0x00000001;
pub const LBS_NOTIFY: u32 = 0x0001;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_CHAR: u32 = 0x0102;
pub const WM_SETFOCUS: u32 = 0x0007;
pub const WM_KILLFOCUS: u32 = 0x0008;
pub const WM_GETDLGCODE: u32 = 0x0087;
pub const DLGC_WANTARROWS: u32 = 0x0001;
pub const DLGC_WANTCHARS: u32 = 0x0080;
pub const DLGC_WANTTAB: u32 = 0x0002;
pub const GWLP_WNDPROC: i32 = -4;
pub const LBS_OWNERDRAWFIXED: u32 = 0x0010;
pub const BS_DEFPUSHBUTTON: u32 = 0x0001;
pub const BS_AUTOCHECKBOX: u32 = 0x1000;
pub const BS_OWNERDRAW: u32 = 0x000B;
pub const ES_LEFT: u32 = 0;
pub const ES_AUTOHSCROLL: u32 = 0x0080;
pub const CS_HREDRAW: u32 = 0x0002;
pub const CS_VREDRAW: u32 = 0x0001;
pub const SW_HIDE: i32 = 0;
pub const SW_SHOW: i32 = 5;
pub const SW_SHOWDEFAULT: i32 = 10;
pub const SW_MAXIMIZE: i32 = 3;
pub const SW_MINIMIZE: i32 = 6;
pub const SW_RESTORE: i32 = 9;
pub const SWP_NOSIZE: u32 = 0x0001;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SWP_FRAMECHANGED: u32 = 0x0020;
pub const SWP_SHOWWINDOW: u32 = 0x0040;
pub const SWP_NOSENDCHANGING: u32 = 0x0400;
pub const WM_APP: u32 = 0x8000;
pub const SM_CYSCREEN: i32 = 1;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_COMMAND: u32 = 0x0111;
pub const WM_CONTEXTMENU: u32 = 0x007B;
pub const WM_CTLCOLORBTN: u32 = 0x0135;
pub const WM_CTLCOLOREDIT: u32 = 0x0133;
pub const WM_CTLCOLORLISTBOX: u32 = 0x0134;
pub const WM_CTLCOLORSTATIC: u32 = 0x0138;
pub const WM_DRAWITEM: u32 = 0x002B;
pub const WM_ERASEBKGND: u32 = 0x0014;
pub const WM_GETMINMAXINFO: u32 = 0x0024;
pub const WM_HOTKEY: u32 = 0x0312;
pub const WM_POWERBROADCAST: u32 = 0x0218;
pub const PBT_APMSUSPEND: u32 = 0x0004;
pub const PBT_APMRESUMESUSPEND: u32 = 0x0007;
pub const PBT_APMRESUMEAUTOMATIC: u32 = 0x0012;
pub const ERROR_ALREADY_EXISTS: u32 = 183;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_SYSKEYDOWN: u32 = 0x0104;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_SETICON: u32 = 0x0080;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_TIMER: u32 = 0x0113;
pub const LB_ADDSTRING: u32 = 0x0180;
pub const LB_GETCURSEL: u32 = 0x0188;
pub const LB_GETCOUNT: u32 = 0x018B;
pub const LB_GETITEMRECT: u32 = 0x0198;
pub const LB_GETITEMDATA: u32 = 0x0199;
pub const LB_ITEMFROMPOINT: u32 = 0x01A9;
pub const LB_RESETCONTENT: u32 = 0x0184;
pub const LB_SETCURSEL: u32 = 0x0186;
pub const LB_SETTOPINDEX: u32 = 0x0197;
pub const LB_SETITEMDATA: u32 = 0x019A;
pub const LB_SETITEMHEIGHT: u32 = 0x01A0;
pub const LBN_DBLCLK: u32 = 2;
pub const LBN_SELCHANGE: u32 = 1;
pub const EN_CHANGE: u32 = 0x0300;
pub const EM_SETSEL: u32 = 0x00B1;
pub const EM_SETCUEBANNER: u32 = 0x1501;
pub const BM_GETCHECK: u32 = 0x00F0;
pub const BM_SETCHECK: u32 = 0x00F1;
pub const MF_STRING: u32 = 0;
pub const MF_SEPARATOR: u32 = 0x00000800;
pub const MF_CHECKED: u32 = 0x00000008;
pub const TPM_RETURNCMD: u32 = 0x00000100;
pub const MB_OK: u32 = 0;
pub const MB_OKCANCEL: u32 = 1;
pub const MB_ICONERROR: u32 = 0x10;
pub const MB_ICONINFORMATION: u32 = 0x40;
pub const IDC_ARROW: isize = 32512;
pub const IDI_APPLICATION: isize = 32512;
pub const GWLP_USERDATA: i32 = -21;
pub const GW_CHILD: u32 = 5;
pub const GW_HWNDNEXT: u32 = 2;
pub const SIZE_RESTORED: usize = 0;
pub const SIZE_MINIMIZED: usize = 1;
pub const GWL_STYLE: i32 = -16;
pub const GWL_EXSTYLE: i32 = -20;
pub const GW_OWNER: u32 = 4;
pub const DT_LEFT: u32 = 0;
pub const DT_CENTER: u32 = 0x0001;
pub const DT_VCENTER: u32 = 0x0004;
pub const DT_CALCRECT: u32 = 0x0400;
pub const DT_SINGLELINE: u32 = 0x0020;
pub const DT_END_ELLIPSIS: u32 = 0x00008000;
pub const TRANSPARENT: i32 = 1;
pub const BI_RGB: u32 = 0;
pub const SRCCOPY: u32 = 0x00CC0020;
pub const ODT_LISTBOX: u32 = 2;
pub const ODT_BUTTON: u32 = 4;
pub const ODS_SELECTED: u32 = 0x0001;
pub const ODS_DISABLED: u32 = 0x0004;
pub const TH32CS_SNAPPROCESS: u32 = 0x00000002;
pub const MONITOR_DEFAULTTONEAREST: u32 = 2;
pub const MOD_ALT: u32 = 0x0001;
pub const MOD_CONTROL: u32 = 0x0002;
pub const MOD_SHIFT: u32 = 0x0004;
pub const MOD_WIN: u32 = 0x0008;
pub const MOD_NOREPEAT: u32 = 0x4000;
pub const VK_LWIN: u16 = 0x5b;
pub const VK_RWIN: u16 = 0x5c;
pub const VK_SHIFT: u16 = 0x10;
pub const VK_CONTROL: u16 = 0x11;
pub const VK_ALT: u16 = 0x12;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: WPARAM,
    pub lParam: LPARAM,
    pub time: u32,
    pub pt: POINT,
}

impl Default for MSG {
    fn default() -> Self {
        Self {
            hwnd: 0,
            message: 0,
            wParam: 0,
            lParam: 0,
            time: 0,
            pt: POINT::default(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HCURSOR,
    pub hbrBackground: HBRUSH,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct PAINTSTRUCT {
    pub hdc: HDC,
    pub fErase: BOOL,
    pub rcPaint: RECT,
    pub fRestore: BOOL,
    pub fIncUpdate: BOOL,
    pub rgbReserved: [u8; 32],
}

impl Default for PAINTSTRUCT {
    fn default() -> Self {
        Self {
            hdc: 0,
            fErase: 0,
            rcPaint: RECT::default(),
            fRestore: 0,
            fIncUpdate: 0,
            rgbReserved: [0; 32],
        }
    }
}

#[repr(C)]
pub struct MINMAXINFO {
    pub ptReserved: POINT,
    pub ptMaxSize: POINT,
    pub ptMaxPosition: POINT,
    pub ptMinTrackSize: POINT,
    pub ptMaxTrackSize: POINT,
}

impl Default for MINMAXINFO {
    fn default() -> Self {
        Self {
            ptReserved: POINT::default(),
            ptMaxSize: POINT::default(),
            ptMaxPosition: POINT::default(),
            ptMinTrackSize: POINT::default(),
            ptMaxTrackSize: POINT::default(),
        }
    }
}

#[repr(C)]
pub struct WINDOWPLACEMENT {
    pub length: u32,
    pub flags: u32,
    pub showCmd: u32,
    pub ptMinPosition: POINT,
    pub ptMaxPosition: POINT,
    pub rcNormalPosition: RECT,
}

impl Default for WINDOWPLACEMENT {
    fn default() -> Self {
        Self {
            length: 0,
            flags: 0,
            showCmd: 0,
            ptMinPosition: POINT::default(),
            ptMaxPosition: POINT::default(),
            rcNormalPosition: RECT::default(),
        }
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct MONITORINFO {
    pub cbSize: u32,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DRAWITEMSTRUCT {
    pub CtlType: u32,
    pub CtlID: u32,
    pub itemID: u32,
    pub itemAction: u32,
    pub itemState: u32,
    pub hwndItem: HWND,
    pub hDC: HDC,
    pub rcItem: RECT,
    pub itemData: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LOGFONTW {
    pub lfHeight: i32,
    pub lfWidth: i32,
    pub lfEscapement: i32,
    pub lfOrientation: i32,
    pub lfWeight: i32,
    pub lfItalic: u8,
    pub lfUnderline: u8,
    pub lfStrikeOut: u8,
    pub lfCharSet: u8,
    pub lfOutPrecision: u8,
    pub lfClipPrecision: u8,
    pub lfQuality: u8,
    pub lfPitchAndFamily: u8,
    pub lfFaceName: [u16; 32],
}

impl Default for LOGFONTW {
    fn default() -> Self {
        Self {
            lfHeight: 0,
            lfWidth: 0,
            lfEscapement: 0,
            lfOrientation: 0,
            lfWeight: 0,
            lfItalic: 0,
            lfUnderline: 0,
            lfStrikeOut: 0,
            lfCharSet: 1,
            lfOutPrecision: 0,
            lfClipPrecision: 0,
            lfQuality: 0,
            lfPitchAndFamily: 0,
            lfFaceName: [0; 32],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BITMAPINFOHEADER {
    pub biSize: u32,
    pub biWidth: i32,
    pub biHeight: i32,
    pub biPlanes: u16,
    pub biBitCount: u16,
    pub biCompression: u32,
    pub biSizeImage: u32,
    pub biXPelsPerMeter: i32,
    pub biYPelsPerMeter: i32,
    pub biClrUsed: u32,
    pub biClrImportant: u32,
}

impl Default for BITMAPINFOHEADER {
    fn default() -> Self {
        Self {
            biSize: 0,
            biWidth: 0,
            biHeight: 0,
            biPlanes: 0,
            biBitCount: 0,
            biCompression: 0,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RGBQUAD {
    pub rgbBlue: u8,
    pub rgbGreen: u8,
    pub rgbRed: u8,
    pub rgbReserved: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BITMAPINFO {
    pub bmiHeader: BITMAPINFOHEADER,
    pub bmiColors: [RGBQUAD; 1],
}

impl Default for BITMAPINFO {
    fn default() -> Self {
        Self {
            bmiHeader: BITMAPINFOHEADER::default(),
            bmiColors: [RGBQUAD {
                rgbBlue: 0,
                rgbGreen: 0,
                rgbRed: 0,
                rgbReserved: 0,
            }],
        }
    }
}

#[repr(C)]
pub struct PROCESSENTRY32W {
    pub dwSize: u32,
    pub cntUsage: u32,
    pub th32ProcessID: u32,
    pub th32DefaultHeapID: usize,
    pub th32ModuleID: u32,
    pub cntThreads: u32,
    pub th32ParentProcessID: u32,
    pub pcPriClassBase: i32,
    pub dwFlags: u32,
    pub szExeFile: [u16; 260],
}

impl Default for PROCESSENTRY32W {
    fn default() -> Self {
        Self {
            dwSize: 0,
            cntUsage: 0,
            th32ProcessID: 0,
            th32DefaultHeapID: 0,
            th32ModuleID: 0,
            cntThreads: 0,
            th32ParentProcessID: 0,
            pcPriClassBase: 0,
            dwFlags: 0,
            szExeFile: [0; 260],
        }
    }
}

pub type EnumWindowsProc = Option<unsafe extern "system" fn(HWND, LPARAM) -> BOOL>;

#[link(name = "shell32")]
extern "system" {
    pub fn ShellExecuteW(
        window: HWND,
        operation: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        showCommand: i32,
    ) -> isize;
}

pub fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

#[link(name = "user32")]
extern "system" {
    pub fn CreateWindowExW(
        exStyle: u32,
        className: *const u16,
        windowName: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        parameter: *mut c_void,
    ) -> HWND;
    pub fn DefWindowProcW(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    pub fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    pub fn DestroyWindow(window: HWND) -> BOOL;
    pub fn PostQuitMessage(code: i32);
    pub fn GetMessageW(message: *mut MSG, window: HWND, min: u32, max: u32) -> BOOL;
    pub fn TranslateMessage(message: *const MSG) -> BOOL;
    pub fn DispatchMessageW(message: *const MSG) -> LRESULT;
    pub fn SendMessageW(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
    pub fn PostMessageW(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> BOOL;
    pub fn SetWindowLongPtrW(window: HWND, index: i32, value: isize) -> isize;
    pub fn GetWindowLongPtrW(window: HWND, index: i32) -> isize;
    pub fn SetParent(window: HWND, parent: HWND) -> HWND;
    pub fn GetParent(window: HWND) -> HWND;
    pub fn SetPropW(window: HWND, name: *const u16, value: *mut c_void) -> BOOL;
    pub fn GetPropW(window: HWND, name: *const u16) -> *mut c_void;
    pub fn RemovePropW(window: HWND, name: *const u16) -> *mut c_void;
    pub fn MapWindowPoints(windowFrom: HWND, windowTo: HWND, points: *mut POINT, count: u32)
        -> i32;
    pub fn LoadIconW(instance: HINSTANCE, name: *const u16) -> HICON;
    pub fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HCURSOR;
    pub fn MoveWindow(window: HWND, x: i32, y: i32, width: i32, height: i32, repaint: BOOL)
        -> BOOL;
    pub fn SetWindowPos(
        window: HWND,
        insertAfter: HWND,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> BOOL;
    pub fn ShowWindow(window: HWND, command: i32) -> BOOL;
    pub fn UpdateWindow(window: HWND) -> BOOL;
    pub fn InvalidateRect(window: HWND, rect: *const RECT, erase: BOOL) -> BOOL;
    pub fn IsZoomed(window: HWND) -> BOOL;
    pub fn IsIconic(window: HWND) -> BOOL;
    pub fn IsWindow(window: HWND) -> BOOL;
    pub fn IsWindowVisible(window: HWND) -> BOOL;
    pub fn GetWindowPlacement(window: HWND, placement: *mut WINDOWPLACEMENT) -> BOOL;
    pub fn SetWindowPlacement(window: HWND, placement: *const WINDOWPLACEMENT) -> BOOL;
    pub fn GetWindowRect(window: HWND, rect: *mut RECT) -> BOOL;
    pub fn GetClientRect(window: HWND, rect: *mut RECT) -> BOOL;
    pub fn MessageBoxW(window: HWND, text: *const u16, caption: *const u16, kind: u32) -> i32;
    pub fn GetDlgItem(window: HWND, id: i32) -> HWND;
    pub fn EnableWindow(window: HWND, enable: BOOL) -> BOOL;
    pub fn SetForegroundWindow(window: HWND) -> BOOL;
    pub fn BringWindowToTop(window: HWND) -> BOOL;
    pub fn SetFocus(window: HWND) -> HWND;
    pub fn GetWindow(window: HWND, command: u32) -> HWND;
    pub fn GetDlgCtrlID(window: HWND) -> i32;
    pub fn CallWindowProcW(
        previous: isize,
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT;
    pub fn IsDialogMessageW(window: HWND, message: *mut MSG) -> BOOL;
    pub fn GetWindowTextLengthW(window: HWND) -> i32;
    pub fn GetWindowTextW(window: HWND, buffer: *mut u16, max: i32) -> i32;
    pub fn SetWindowTextW(window: HWND, text: *const u16) -> BOOL;
    pub fn EnumWindows(callback: EnumWindowsProc, parameter: LPARAM) -> BOOL;
    pub fn GetWindowThreadProcessId(window: HWND, processId: *mut u32) -> u32;
    pub fn GetForegroundWindow() -> HWND;
    pub fn AttachThreadInput(idAttach: u32, idAttachTo: u32, fAttach: BOOL) -> BOOL;
    pub fn GetClassNameW(window: HWND, name: *mut u16, max: i32) -> i32;
    pub fn TrackPopupMenu(
        menu: HMENU,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        window: HWND,
        rect: *const RECT,
    ) -> i32;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(menu: HMENU, flags: u32, id: usize, text: *const u16) -> BOOL;
    pub fn DestroyMenu(menu: HMENU) -> BOOL;
    pub fn ScreenToClient(window: HWND, point: *mut POINT) -> BOOL;
    pub fn GetCursorPos(point: *mut POINT) -> BOOL;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn SetTimer(
        window: HWND,
        id: usize,
        elapsed: u32,
        callback: Option<unsafe extern "system" fn(HWND, u32, usize, u32)>,
    ) -> usize;
    pub fn GetAsyncKeyState(key: i32) -> i16;
    pub fn RegisterHotKey(window: HWND, id: i32, modifiers: u32, key: u32) -> BOOL;
    pub fn UnregisterHotKey(window: HWND, id: i32) -> BOOL;
    pub fn MonitorFromWindow(window: HWND, flags: u32) -> isize;
    pub fn GetMonitorInfoW(monitor: isize, info: *mut MONITORINFO) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn BeginPaint(window: HWND, paint: *mut PAINTSTRUCT) -> HDC;
    pub fn EndPaint(window: HWND, paint: *const PAINTSTRUCT) -> BOOL;
    pub fn CreateSolidBrush(color: COLORREF) -> HBRUSH;
    pub fn DeleteObject(object: HGDIOBJ) -> BOOL;
    pub fn CreateFontIndirectW(font: *const LOGFONTW) -> HFONT;
    pub fn FillRect(dc: HDC, rect: *const RECT, brush: HBRUSH) -> i32;
    pub fn FrameRect(dc: HDC, rect: *const RECT, brush: HBRUSH) -> i32;
    pub fn RoundRect(
        dc: HDC,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        width: i32,
        height: i32,
    ) -> BOOL;
    pub fn SetBkMode(dc: HDC, mode: i32) -> i32;
    pub fn SetTextColor(dc: HDC, color: COLORREF) -> COLORREF;
    pub fn DrawTextW(dc: HDC, text: *mut u16, count: i32, rect: *mut RECT, format: u32) -> i32;
    pub fn SelectObject(dc: HDC, object: HGDIOBJ) -> HGDIOBJ;
    pub fn StretchDIBits(
        dc: HDC,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        sourceX: i32,
        sourceY: i32,
        sourceWidth: i32,
        sourceHeight: i32,
        bits: *const c_void,
        info: *const BITMAPINFO,
        usage: u32,
        rasterOperation: u32,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    pub fn GetCurrentThreadId() -> u32;
    pub fn GetLastError() -> u32;
    pub fn CreateMutexW(attributes: *const c_void, owner: BOOL, name: *const u16) -> isize;
    pub fn CreateToolhelp32Snapshot(flags: u32, processId: u32) -> isize;
    pub fn Process32FirstW(snapshot: isize, entry: *mut PROCESSENTRY32W) -> BOOL;
    pub fn Process32NextW(snapshot: isize, entry: *mut PROCESSENTRY32W) -> BOOL;
    pub fn CloseHandle(handle: isize) -> BOOL;
}

#[link(name = "psapi")]
extern "system" {
}

pub fn MAKELPARAM(low: i16, high: i16) -> LPARAM {
    ((high as u16 as u32) << 16 | low as u16 as u32) as isize
}
