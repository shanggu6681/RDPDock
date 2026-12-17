//! 自绘连接栏（单画面全屏时浮在屏幕顶部/底部）。
//!
//! 背景：mstsc 只在**原生全屏**下才创建它自己的连接栏（BBarWindowClass）。
//! 现在全屏由 RDPDock 用无框置顶窗口实现，会话是窗口模式，mstsc 根本不会建连接栏，
//! 所以这里自己画一条，外观对齐 Windows 自带的 mstsc 连接栏：
//! 浅色渐变底 + 1px 边框 + 圆角，左侧短名（如 2.237），右侧三个按钮（− □ ×），
//! 点击后向主窗口发 WM_SESSION_ACTION，保证行为完全由主程序控制。
//! 按住栏身可以拖动，松手吸附到所在显示器的顶部或底部。

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, Ordering};
use std::sync::Mutex;

use crate::win32::*;

const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_MOUSEACTIVATE: u32 = 0x0021;
const WM_CAPTURECHANGED: u32 = 0x0215;
const MA_NOACTIVATE: isize = 3;

const WS_EX_NOACTIVATE: u32 = 0x08000000;
const HWND_TOPMOST: HWND = -1;
const DT_NOPREFIX: u32 = 0x0800;
const WM_APP: u32 = 0x8000;
const WM_SESSION_ACTION: u32 = WM_APP + 5;
const WM_OPEN_SHORTCUT_SETTINGS: u32 = WM_APP + 7;
const SW_SHOWNOACTIVATE: i32 = 4;
/// 收起连接栏（和 session::ACTION_HIDE_BAR 对应）。
const ACTION_HIDE_BAR: usize = 5;

const BAR_WIDTH: i32 = 300;
const BAR_HEIGHT: i32 = 30;
const BTN_WIDTH: i32 = 40;
const BTN_COUNT: i32 = 4;
const RADIUS: i32 = 10;
/// 贴底时的默认横向位置：距屏幕左边 100px（不压左下角）。
const BOTTOM_LEFT_MARGIN: i32 = 100;

// COLORREF = 0x00BBGGRR
// 无描边、无阴影：只靠一层极浅的底色和四个圆角，尽量不抢远处画面。
const BG_TOP: u32 = 0x00FBFBFB;
const BG_BOTTOM: u32 = 0x00F3F3F3;
const TEXT: u32 = 0x00404040;
const ICON: u32 = 0x00929292;
const HOVER_BG: u32 = 0x00E8E8E8;

static MAIN: AtomicIsize = AtomicIsize::new(0);
static FONT: AtomicIsize = AtomicIsize::new(0);
static HOVER: AtomicI32 = AtomicI32::new(-1);
static CURSOR: AtomicIsize = AtomicIsize::new(0);
static NAME: Mutex<Vec<u16>> = Mutex::new(Vec::new());

/// 拖动状态：按下时记录光标相对窗口左上角的偏移。
static DRAGGING: AtomicBool = AtomicBool::new(false);
static DRAG_DX: AtomicI32 = AtomicI32::new(0);
/// 用户拖到的位置：贴顶还是贴底 + 横向位置（i32::MIN 表示没拖过，用居中）。
static DOCK_TOP: AtomicBool = AtomicBool::new(false);
static DOCK_X: AtomicI32 = AtomicI32::new(i32::MIN);

#[link(name = "gdi32")]
extern "system" {
    fn CreatePen(style: i32, width: i32, color: COLORREF) -> isize;
    fn MoveToEx(dc: HDC, x: i32, y: i32, previous: *mut POINT) -> BOOL;
    fn LineTo(dc: HDC, x: i32, y: i32) -> BOOL;
    fn CreateRoundRectRgn(left: i32, top: i32, right: i32, bottom: i32, w: i32, h: i32) -> isize;
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike_out: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> isize;
}

#[link(name = "user32")]
extern "system" {
    fn SetCapture(window: HWND) -> HWND;
    fn ReleaseCapture() -> BOOL;
    fn SetWindowRgn(window: HWND, region: isize, redraw: BOOL) -> i32;
    fn GetCapture() -> HWND;
}

const BAR_CLASS: &[u16] = &[
    82, 100, 112, 68, 111, 99, 107, 66, 97, 114, 0, // "RdpDockBar"
];

/// 右端三个按钮（最小化 / 还原 / 关闭）的左边界；「收起」单独在最左边。
fn buttons_left(width: i32) -> i32 {
    width - BTN_WIDTH * (BTN_COUNT - 1)
}

/// 命中测试：最左边一个「收起」，右端三个窗口按钮，中间是拖动/文字区。
fn button_at(x: i32, width: i32) -> i32 {
    if (0..BTN_WIDTH).contains(&x) {
        return 0;
    }
    let left = buttons_left(width);
    if x < left || x >= width {
        return -1;
    }
    1 + (x - left) / BTN_WIDTH
}

fn lerp_color(from: u32, to: u32, t: f32) -> COLORREF {
    let mix = |shift: u32| -> u32 {
        let a = ((from >> shift) & 0xFF) as f32;
        let b = ((to >> shift) & 0xFF) as f32;
        (a + (b - a) * t).round().clamp(0.0, 255.0) as u32
    };
    mix(0) | (mix(8) << 8) | (mix(16) << 16)
}

unsafe fn fill(dc: HDC, left: i32, top: i32, right: i32, bottom: i32, color: COLORREF) {
    let brush = CreateSolidBrush(color);
    let rect = RECT {
        left,
        top,
        right,
        bottom,
    };
    FillRect(dc, &rect, brush);
    let _ = DeleteObject(brush);
}

/// 竖直渐变底：逐行填充，条数等于高度，开销可以忽略。
unsafe fn paint_background(dc: HDC, width: i32, height: i32) {
    let span = (height - 1).max(1) as f32;
    for y in 0..height {
        let t = (y as f32) / span;
        fill(dc, 0, y, width, y + 1, lerp_color(BG_TOP, BG_BOTTOM, t));
    }
}

/// 四个按钮的图形全部用 GDI 线条画：1px 细线 + 浅灰，和系统连接栏一致。
unsafe fn paint_glyph(dc: HDC, index: i32, rect: &RECT, color: COLORREF) {
    let cx = (rect.left + rect.right) / 2;
    let cy = (rect.top + rect.bottom) / 2;
    let pen = CreatePen(0, 1, color);
    let previous = SelectObject(dc, pen);
    let null = std::ptr::null_mut();
    match index {
        0 => {
            // 收起：一个小折角，方向朝贴边那一侧（贴底朝下、贴顶朝上）
            let down = !DOCK_TOP.load(Ordering::Acquire);
            let y = if down { cy - 2 } else { cy + 2 };
            let dy = if down { 4 } else { -4 };
            let _ = MoveToEx(dc, cx - 5, y, null);
            let _ = LineTo(dc, cx, y + dy);
            let _ = LineTo(dc, cx + 5, y);
        }
        1 => {
            // 最小化：一条横线
            let _ = MoveToEx(dc, cx - 5, cy + 1, null);
            let _ = LineTo(dc, cx + 5, cy + 1);
        }
        2 => {
            // 还原：一个方框
            let _ = MoveToEx(dc, cx - 5, cy - 5, null);
            let _ = LineTo(dc, cx + 5, cy - 5);
            let _ = LineTo(dc, cx + 5, cy + 5);
            let _ = LineTo(dc, cx - 5, cy + 5);
            let _ = LineTo(dc, cx - 5, cy - 5);
        }
        _ => {
            // 关闭：一个叉
            let _ = MoveToEx(dc, cx - 5, cy - 5, null);
            let _ = LineTo(dc, cx + 5, cy + 5);
            let _ = MoveToEx(dc, cx + 5, cy - 5, null);
            let _ = LineTo(dc, cx - 5, cy + 5);
        }
    }
    if previous != 0 {
        SelectObject(dc, previous);
    }
    let _ = DeleteObject(pen);
}

unsafe fn paint(window: HWND) {
    let mut paint = PAINTSTRUCT::default();
    let dc = BeginPaint(window, &mut paint);
    if dc == 0 {
        return;
    }
    let mut client = RECT::default();
    if GetClientRect(window, &mut client) == 0 {
        let _ = EndPaint(window, &paint);
        return;
    }
    let width = client.right - client.left;
    let height = client.bottom - client.top;
    if width <= 0 || height <= 0 {
        let _ = EndPaint(window, &paint);
        return;
    }

    paint_background(dc, width, height);

    let font = FONT.load(Ordering::Acquire);
    let previous_font = if font != 0 {
        SelectObject(dc, font)
    } else {
        0
    };
    SetBkMode(dc, TRANSPARENT);

    // 按钮：最左边「收起」，最右边「最小化 / 还原 / 关闭」（悬停只有一层浅灰，无强调色）
    let hover = HOVER.load(Ordering::Acquire);
    let mut rects = [RECT::default(); BTN_COUNT as usize];
    rects[0] = RECT {
        left: 0,
        top: 0,
        right: BTN_WIDTH,
        bottom: height,
    };
    let left = buttons_left(width);
    for index in 1..BTN_COUNT {
        rects[index as usize] = RECT {
            left: left + BTN_WIDTH * (index - 1),
            top: 0,
            right: left + BTN_WIDTH * index,
            bottom: height,
        };
    }
    for (index, button) in rects.iter().enumerate() {
        if hover == index as i32 {
            fill(
                dc,
                button.left,
                button.top,
                button.right,
                button.bottom,
                HOVER_BG,
            );
        }
        paint_glyph(dc, index as i32, button, ICON);
    }

    // 中间的计算机名（在「收起」和右侧三个按钮之间居中）
    let name = NAME.lock().unwrap().clone();
    if name.len() > 1 {
        SetTextColor(dc, TEXT);
        let mut text_rect = RECT {
            left: BTN_WIDTH,
            top: 0,
            right: left,
            bottom: height,
        };
        let _ = DrawTextW(
            dc,
            name.as_ptr() as *mut u16,
            -1,
            &mut text_rect,
            DT_SINGLELINE | DT_VCENTER | DT_CENTER | DT_NOPREFIX,
        );
    }

    if previous_font != 0 {
        SelectObject(dc, previous_font);
    }
    let _ = EndPaint(window, &paint);
}

unsafe fn monitor_of(window: HWND) -> (i32, i32, i32, i32) {
    let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(monitor, &mut info) != 0 {
        (
            info.rcMonitor.left,
            info.rcMonitor.top,
            info.rcMonitor.right,
            info.rcMonitor.bottom,
        )
    } else {
        (0, 0, 1920, 1080)
    }
}

/// 松手时只收一下横向位置（限制在显示器内），纵向保持贴边不动。
unsafe fn snap(window: HWND) {
    let mut rect = RECT::default();
    if GetWindowRect(window, &mut rect) == 0 {
        return;
    }
    let (left, _, right, _) = monitor_of(window);
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    if width <= 0 || height <= 0 {
        return;
    }
    let max_x = (right - width).max(left);
    let x = rect.left.clamp(left, max_x);
    DOCK_X.store(x, Ordering::Release);
    if x != rect.left {
        let _ = SetWindowPos(
            window,
            HWND_TOPMOST,
            x,
            rect.top,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
    let _ = InvalidateRect(window, std::ptr::null(), 1);
}

unsafe extern "system" fn bar_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let width = {
        let mut client = RECT::default();
        if GetClientRect(window, &mut client) == 0 {
            BAR_WIDTH
        } else {
            client.right - client.left
        }
    };
    let x = (lparam & 0xffff) as i16 as i32;
    match message {
        WM_PAINT => {
            paint(window);
            0
        }
        WM_MOUSEMOVE => {
            if DRAGGING.load(Ordering::Acquire) {
                let mut cursor = POINT { x: 0, y: 0 };
                let mut rect = RECT::default();
                if GetCursorPos(&mut cursor) != 0 && GetWindowRect(window, &mut rect) != 0 {
                    // 只做左右平移：纵向始终贴在原来的那条边（上/下），
                    // 不然拖动时整条栏会跟着鼠标上下漂，看起来像在「上下移动」。
                    let (left, _, right, _) = monitor_of(window);
                    let width = rect.right - rect.left;
                    let max_x = (right - width).max(left);
                    let x = (cursor.x - DRAG_DX.load(Ordering::Acquire)).clamp(left, max_x);
                    let _ = SetWindowPos(
                        window,
                        HWND_TOPMOST,
                        x,
                        rect.top,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
                return 0;
            }
            let index = button_at(x, width);
            if HOVER.swap(index, Ordering::AcqRel) != index {
                let _ = InvalidateRect(window, std::ptr::null(), 0);
            }
            0
        }
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            if button_at(x, width) >= 0 {
                return 0;
            }
            // 空白区按下 = 开始拖动（顺便清掉 hover 高亮）。
            if HOVER.swap(-1, Ordering::AcqRel) != -1 {
                let _ = InvalidateRect(window, std::ptr::null(), 0);
            }
            let mut cursor = POINT { x: 0, y: 0 };
            let mut rect = RECT::default();
            if GetCursorPos(&mut cursor) != 0 && GetWindowRect(window, &mut rect) != 0 {
                DRAG_DX.store(cursor.x - rect.left, Ordering::Release);
                DRAGGING.store(true, Ordering::Release);
                SetCapture(window);
            }
            0
        }
        WM_LBUTTONUP => {
            if DRAGGING.swap(false, Ordering::AcqRel) {
                if GetCapture() == window {
                    ReleaseCapture();
                }
                snap(window);
                return 0;
            }
            let index = button_at(x, width);
            if index >= 0 {
                let main = MAIN.load(Ordering::Acquire);
                if main != 0 {
                    // 0 = 收起这条栏（主程序记状态，Ctrl+Num4 可再叫出来）
                    let action = if index == 0 {
                        ACTION_HIDE_BAR
                    } else {
                        index as usize
                    };
                    let _ = PostMessageW(main, WM_SESSION_ACTION, action, 0);
                }
                return 0;
            }
            DefWindowProcW(window, message, wparam, lparam)
        }
        WM_CAPTURECHANGED => {
            DRAGGING.store(false, Ordering::Release);
            0
        }
        WM_RBUTTONUP => {
            let main = MAIN.load(Ordering::Acquire);
            if main != 0 {
                let _ = PostMessageW(main, WM_OPEN_SHORTCUT_SETTINGS, 0, 0);
            }
            0
        }
        WM_MOUSEACTIVATE => MA_NOACTIVATE,
        _ => DefWindowProcW(window, message, wparam, lparam),
    }
}

fn register_class(instance: HINSTANCE) {
    unsafe {
        let mut class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(bar_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: 0,
            hCursor: CURSOR.load(Ordering::Acquire),
            hbrBackground: 0,
            lpszMenuName: std::ptr::null(),
            lpszClassName: BAR_CLASS.as_ptr(),
            hIconSm: 0,
        };
        let _ = RegisterClassExW(&mut class);
    }
}

/// 创建（隐藏的）连接栏窗口。字体尺寸按连接栏自己定，不跟随主界面。
pub fn create(main: HWND, instance: HINSTANCE, font: HFONT) -> HWND {
    if CURSOR.load(Ordering::Acquire) == 0 {
        let cursor = unsafe { LoadCursorW(0, 32512usize as *const u16) };
        CURSOR.store(cursor, Ordering::Release);
    }
    register_class(instance);
    let face: Vec<u16> = "Microsoft YaHei UI\0".encode_utf16().collect();
    let own = unsafe {
        CreateFontW(
            -12, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr(),
        )
    };
    FONT.store(if own != 0 { own } else { font }, Ordering::Release);
    MAIN.store(main, Ordering::Release);
    unsafe {
        let window = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            BAR_CLASS.as_ptr(),
            std::ptr::null(),
            WS_POPUP,
            0,
            0,
            BAR_WIDTH,
            BAR_HEIGHT,
            // 不挂主窗口做 owner：4/9 网格全屏会把主窗口整个 SW_HIDE，
            // owned 窗口会跟着一起消失，切回单画面后连接栏就再也显示不出来。
            // 独立顶层窗口 + TOPMOST + TOOLWINDOW 已经够用（不进任务栏、不抢焦点）。
            0,
            0,
            instance,
            std::ptr::null_mut(),
        );
        if window != 0 {
            let region = CreateRoundRectRgn(0, 0, BAR_WIDTH + 1, BAR_HEIGHT + 1, RADIUS, RADIUS);
            if region != 0 {
                SetWindowRgn(window, region, 0);
            }
        }
        window
    }
}

/// 设置贴哪条边（true = 底部，跟随设置里的「控制条位置」）。
/// 换了边就回到那条边的默认横向位置（顶部居中 / 底部靠左 100px），
/// 否则会把另一边的坐标带过来，看起来像飘在半空。
pub fn set_bottom(bottom: bool) {
    let top = !bottom;
    if DOCK_TOP.swap(top, Ordering::AcqRel) != top {
        DOCK_X.store(i32::MIN, Ordering::Release);
    }
}

/// 默认横向位置：贴顶时居中，贴底时靠左并留 100px 边距。
fn default_x(left: i32, right: i32, dock_top: bool) -> i32 {
    let max_x = (right - BAR_WIDTH).max(left);
    let x = if dock_top {
        left + ((right - left) - BAR_WIDTH) / 2
    } else {
        left + BOTTOM_LEFT_MARGIN
    };
    x.clamp(left, max_x)
}

/// 显示连接栏：贴在用户上次摆放的位置（默认位置随贴顶/贴底不同）。
pub fn show(window: HWND, session: HWND, label: &str) {
    if window == 0 {
        return;
    }
    {
        let mut name = NAME.lock().unwrap();
        name.clear();
        name.extend(label.encode_utf16());
        name.push(0);
    }
    let anchor = if session != 0 { session } else { window };
    let (left, top, right, bottom) = unsafe { monitor_of(anchor) };
    let max_x = (right - BAR_WIDTH).max(left);
    let dock_top = DOCK_TOP.load(Ordering::Acquire);
    let dock_x = DOCK_X.load(Ordering::Acquire);
    let x = if dock_x == i32::MIN {
        default_x(left, right, dock_top)
    } else {
        dock_x.clamp(left, max_x)
    };
    let y = if dock_top { top } else { bottom - BAR_HEIGHT };
    unsafe {
        let _ = SetWindowPos(
            window,
            HWND_TOPMOST,
            x,
            y,
            BAR_WIDTH,
            BAR_HEIGHT,
            SWP_NOACTIVATE,
        );
        if IsWindowVisible(window) == 0 {
            let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
        }
        let _ = InvalidateRect(window, std::ptr::null(), 1);
        let _ = SetWindowPos(
            window,
            HWND_TOPMOST,
            x,
            y,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
        );
    }
}

pub fn hide(window: HWND) {
    if window != 0 {
        unsafe {
            DRAGGING.store(false, Ordering::Release);
            HOVER.store(-1, Ordering::Release);
            let _ = ShowWindow(window, SW_HIDE);
        }
    }
}

/// 重新压到置顶带最前面：布局过程会把远程窗口再提到置顶，连接栏必须最后提一次，
/// 否则会被远程画面盖住（看得见看不见全看 z 序）。
pub fn raise(window: HWND) {
    if window != 0 {
        unsafe {
            let _ = SetWindowPos(
                window,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

pub fn is_visible(window: HWND) -> bool {
    window != 0 && unsafe { IsWindowVisible(window) } != 0
}

/// 名字太长时只保留 IP 最后两段（192.168.2.237 -> 2.237）。
pub fn short_label(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.matches('.').count() >= 3 {
        let parts: Vec<&str> = trimmed.split('.').collect();
        if parts.len() >= 2 && parts.iter().all(|part| part.chars().all(|c| c.is_ascii_digit())) {
            return format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1]);
        }
    }
    trimmed.to_string()
}
