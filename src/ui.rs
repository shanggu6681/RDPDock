use std::collections::HashMap;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::win32::*;
use image::RgbaImage;

use crate::model::Connection;
use crate::repository::{AppSettings, Repository};
use crate::bar;
use crate::session;
use crate::shortcuts::{self, Hotkey, ShortcutSettings, COUNT};

const MAIN_CLASS: &[u16] = &[82, 100, 112, 68, 111, 99, 107, 77, 97, 105, 110, 0];
const EDITOR_CLASS: &[u16] = &[
    82, 100, 112, 68, 111, 99, 107, 69, 100, 105, 116, 111, 114, 0,
];
const LIST_CLASS: &[u16] = &[76, 73, 83, 84, 66, 79, 88, 0];
const BUTTON_CLASS: &[u16] = &[66, 85, 84, 84, 79, 78, 0];
const EDIT_CLASS: &[u16] = &[69, 68, 73, 84, 0];
const STATIC_CLASS: &[u16] = &[83, 84, 65, 84, 73, 67, 0];
const REMOTE_TILE_CLASS: &[u16] = &[82, 100, 112, 68, 111, 99, 107, 84, 105, 108, 101, 0];
const SHORTCUT_SETTINGS_CLASS: &[u16] = &[
    82, 100, 112, 68, 111, 99, 107, 83, 104, 111, 114, 116, 99, 117, 116, 83, 101, 116, 116, 105,
    110, 103, 115, 0,
];
const SHORTCUT_INPUT_CLASS: &[u16] = &[
    82, 100, 112, 68, 111, 99, 107, 83, 104, 111, 114, 116, 99, 117, 116, 73, 110, 112, 117, 116, 0,
];

const ID_SIDEBAR: i32 = 100;
const ID_CARDS: i32 = 101;
const ID_CARDS_RIGHT: i32 = 121;
const ID_SETTINGS: i32 = 122;
const ID_SEARCH: i32 = 102;
const ID_ADD: i32 = 103;
const ID_REFRESH: i32 = 104;
const ID_TITLE: i32 = 105;
const ID_GROUP: i32 = 106;
const ID_COUNT: i32 = 107;
const ID_FOOTER: i32 = 108;
const ID_SECTION: i32 = 109;
const ID_SECTION_HINT: i32 = 110;
const ID_REMOTE_HOST: i32 = 111;
const ID_REMOTE_BACK: i32 = 112;
const ID_REMOTE_FULLSCREEN: i32 = 113;
const ID_REMOTE_TITLE: i32 = 114;
const ID_CONNECT_ALL: i32 = 116;
const ID_VIEW_ONE: i32 = 117;
const ID_VIEW_FOUR: i32 = 118;
const ID_VIEW_NINE: i32 = 119;
const ID_VIEW_FULLSCREEN: i32 = 120;
const ID_DONATE_CLOSE: i32 = 123;
const WM_REMOTE_CONTEXT: u32 = WM_APP + 6;
/// 显示窗口但不抢焦点（全屏里把主窗口叫回来时用）。
const SW_SHOWNOACTIVATE: i32 = 4;
const ID_SHORTCUT_FIRST: i32 = 401;
const ID_SHORTCUT_LABEL_FIRST: i32 = 501;
const ID_SHORTCUT_SAVE: i32 = 451;
const ID_SHORTCUT_CANCEL: i32 = 452;
const ID_SHORTCUT_RESET: i32 = 453;
const ID_SHORTCUT_ERROR: i32 = 454;
const ID_SHORTCUT_HINT: i32 = 455;
const ID_SHORTCUT_GROUP: i32 = 456;
const ID_SHORTCUT_TITLE: i32 = 457;
const ID_CONTROL_POSITION_TOP: i32 = 461;
const ID_CONTROL_POSITION_BOTTOM: i32 = 462;
const ID_NAME: i32 = 201;
const ID_ADDRESS: i32 = 202;
const ID_GROUP_EDIT: i32 = 203;
const ID_BACKGROUND: i32 = 204;
const ID_MONITOR_FROM: i32 = 205;
const ID_MONITOR_SPAN: i32 = 206;
const ID_PINNED: i32 = 207;
const ID_SAVE: i32 = 301;
const ID_CANCEL: i32 = 302;
const ID_DELETE: i32 = 303;
const ID_ADVANCED: i32 = 304;
const RDPDOCK_APP_PROPERTY: &[u16] = &[82, 68, 80, 68, 111, 99, 107, 65, 112, 112, 0];

const COLOR_BG: COLORREF = rgb(246, 248, 252);
const COLOR_WHITE: COLORREF = rgb(255, 255, 255);
const COLOR_TEXT: COLORREF = rgb(35, 46, 61);
const COLOR_MUTED: COLORREF = rgb(105, 117, 134);
const COLOR_BLUE: COLORREF = rgb(35, 108, 220);
const COLOR_BLUE_DARK: COLORREF = rgb(27, 88, 181);
const COLOR_SOFT_BLUE: COLORREF = rgb(232, 241, 255);
const COLOR_LINE: COLORREF = rgb(225, 231, 240);
const COLOR_BLACK: COLORREF = rgb(12, 16, 22);
const DONATE_URL: &str = "https://shanggu6681.github.io/donation-page/";

fn trace_ui(text: &str) {
    use std::io::Write;
    use std::time::{SystemTime, UNIX_EPOCH};
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::temp_dir().join("rdpdock-ui-trace.log"))
    {
        let _ = writeln!(file, "[{ms}] {text}");
    }
}

const fn rgb(red: u8, green: u8, blue: u8) -> COLORREF {
    (red as u32) | ((green as u32) << 8) | ((blue as u32) << 16)
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum GroupFilter {
    All,
    Ungrouped,
    Custom(String),
}

impl GroupFilter {
    fn label(&self) -> String {
        match self {
            Self::All => "全部".to_string(),
            Self::Ungrouped => "无分组".to_string(),
            Self::Custom(name) => name.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ViewMode {
    One,
    Four,
    Nine,
}

impl ViewMode {
    fn columns(self) -> i32 {
        match self {
            Self::One => 1,
            Self::Four => 2,
            Self::Nine => 3,
        }
    }

    fn capacity(self) -> usize {
        match self {
            Self::One => 1,
            Self::Four => 4,
            Self::Nine => 9,
        }
    }
}

#[derive(Clone)]
struct RemoteTile {
    index: usize,
    root: u64,
    host: HWND,
    session: HWND,
    previous_proc: isize,
    child_style: u32,
    child_exstyle: u32,
    /// 连接栏上显示的短名（如 2.237）。
    label: String,
}

struct EditorState {
    connection: Connection,
    is_new: bool,
    name: HWND,
    address: HWND,
    group: HWND,
    background: HWND,
    monitor_from: HWND,
    monitor_span: HWND,
    pinned: HWND,
    window: HWND,
}

struct ShortcutSettingsState {
    owner: HWND,
    window: HWND,
    values: ShortcutSettings,
    recording: i32,
    error: HWND,
    remote_controls_bottom: bool,
}

struct App {
    hinstance: HINSTANCE,
    base: PathBuf,
    repository: Repository,
    settings: AppSettings,
    window: HWND,
    sidebar: HWND,
    settings_button: HWND,
    cards: HWND,
    cards_right: HWND,
    search: HWND,
    title: HWND,
    group_title: HWND,
    count: HWND,
    add: HWND,
    refresh: HWND,
    footer: HWND,
    donate_close: HWND,
    donation_visible: bool,
    section: HWND,
    section_hint: HWND,
    remote_host: HWND,
    remote_back: HWND,
    remote_fullscreen: HWND,
    remote_title: HWND,
    connect_all: HWND,
    view_one: HWND,
    view_four: HWND,
    view_nine: HWND,
    view_fullscreen: HWND,
    connection_bar: HWND,
    /// 连接栏「应该」在显示（用户没有主动点收起）。定时器据此把被意外隐藏/压住的栏找回来。
    bar_expected: bool,
    font: HFONT,
    bold_font: HFONT,
    button_font: HFONT,
    footer_font: HFONT,
    donation_heart_font: HFONT,
    background_brush: HBRUSH,
    white_brush: HBRUSH,
    sidebar_brush: HBRUSH,
    black_brush: HBRUSH,
    connections: Vec<Connection>,
    visible: Vec<usize>,
    groups: Vec<GroupFilter>,
    selected: usize,
    selected_card_list: HWND,
    active_session: HWND,
    active_root: u64,
    connecting_roots: HashMap<u64, usize>,
    pending_fullscreen: HashMap<u64, bool>,
    remote_tiles: Vec<RemoteTile>,
    view_mode: ViewMode,
    fullscreen_tile: Option<usize>,
    last_action: Option<(usize, Instant)>,
    session_settle_until: Instant,
    fullscreen: bool,
    restore_fullscreen_after_minimize: bool,
    restore_fullscreen_tile: Option<usize>,
    windowed_placement: WINDOWPLACEMENT,
    windowed_style: isize,
    editor: Option<EditorState>,
    shortcut_settings: Option<ShortcutSettingsState>,
    image_cache: HashMap<String, Option<RgbaImage>>,
}

impl App {
    unsafe fn new(hinstance: HINSTANCE, base: PathBuf) -> std::io::Result<Self> {
        let repository = Repository::new(&base);
        let settings = AppSettings::load(&base);
        let font = make_font(14, 400)?;
        let bold_font = make_font(15, 700)?;
        let button_font = make_font(14, 600)?;
        let footer_font = make_font(12, 400)?;
        let donation_heart_font = make_font(17, 400)?;
        let background_brush = CreateSolidBrush(COLOR_BG);
        let white_brush = CreateSolidBrush(COLOR_WHITE);
        let sidebar_brush = CreateSolidBrush(rgb(252, 253, 255));
        let black_brush = CreateSolidBrush(COLOR_BLACK);
        let window = CreateWindowExW(
            WS_EX_APPWINDOW | WS_EX_WINDOWEDGE,
            MAIN_CLASS.as_ptr(),
            wide("RDP Dock").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            100,
            100,
            settings.width,
            settings.height,
            0,
            0,
            hinstance,
            std::ptr::null_mut(),
        );
        if window == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut app = Self {
            hinstance,
            base,
            repository,
            settings,
            window,
            sidebar: 0,
            settings_button: 0,
            cards: 0,
            cards_right: 0,
            search: 0,
            title: 0,
            group_title: 0,
            count: 0,
            add: 0,
            refresh: 0,
            footer: 0,
            donate_close: 0,
            donation_visible: true,
            section: 0,
            section_hint: 0,
            remote_host: 0,
            remote_back: 0,
            remote_fullscreen: 0,
            remote_title: 0,
            connect_all: 0,
            view_one: 0,
            view_four: 0,
            view_nine: 0,
            view_fullscreen: 0,
            connection_bar: 0,
            bar_expected: false,
            font,
            bold_font,
            button_font,
            footer_font,
            donation_heart_font,
            background_brush,
            white_brush,
            sidebar_brush,
            black_brush,
            connections: Vec::new(),
            visible: Vec::new(),
            groups: vec![GroupFilter::All],
            selected: 0,
            selected_card_list: 0,
            active_session: 0,
            active_root: 0,
            connecting_roots: HashMap::new(),
            pending_fullscreen: HashMap::new(),
            remote_tiles: Vec::new(),
            view_mode: ViewMode::One,
            fullscreen_tile: None,
            last_action: None,
            session_settle_until: Instant::now(),
            fullscreen: false,
            restore_fullscreen_after_minimize: false,
            restore_fullscreen_tile: None,
            windowed_placement: WINDOWPLACEMENT::default(),
            windowed_style: 0,
            editor: None,
            shortcut_settings: None,
            image_cache: HashMap::new(),
        };
        app.create_controls();
        // 自绘连接栏（mstsc 在窗口模式下不会创建自己的连接栏，只能我们自己画一条）。
        app.connection_bar = bar::create(window, hinstance, button_font);
        // 跟随设置里的「控制条位置」：底部靠左 / 顶部居中。
        bar::set_bottom(app.settings.remote_controls_bottom);
        // 连接快捷键全局生效：远程画面/网格全屏在前台时，不点主界面也能按 Ctrl+1/2/3。
        session::register_connect_hotkeys(window, &app.settings.shortcuts);
        let icon = LoadIconW(hinstance, 1usize as *const u16);
        let icon = if icon != 0 {
            icon
        } else {
            LoadIconW(0, IDI_APPLICATION as *const u16)
        };
        let _ = SendMessageW(window, WM_SETICON, 0, icon);
        let _ = SendMessageW(window, WM_SETICON, 1, icon);
        app.reload();
        app.layout();
        Ok(app)
    }

    unsafe fn create_controls(&mut self) {
        self.title = self.control(
            STATIC_CLASS,
            "RDP Dock",
            WS_CHILD | WS_VISIBLE,
            ID_TITLE,
            true,
        );
        self.sidebar = CreateWindowExW(
            0,
            LIST_CLASS.as_ptr(),
            std::ptr::null(),
            WS_CHILD | WS_VISIBLE | WS_VSCROLL | LBS_NOTIFY | LBS_OWNERDRAWFIXED | WS_TABSTOP,
            0,
            0,
            0,
            0,
            self.window,
            ID_SIDEBAR as isize,
            self.hinstance,
            std::ptr::null_mut(),
        );
        self.group_title =
            self.control(STATIC_CLASS, "全部", WS_CHILD | WS_VISIBLE, ID_GROUP, true);
        self.settings_button = self.control(
            BUTTON_CLASS,
            "设置",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP,
            ID_SETTINGS,
            false,
        );
        self.count = self.control(
            STATIC_CLASS,
            "连接数：0",
            WS_CHILD | WS_VISIBLE,
            ID_COUNT,
            false,
        );
        self.search = CreateWindowExW(
            0,
            EDIT_CLASS.as_ptr(),
            std::ptr::null(),
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | ES_LEFT | ES_AUTOHSCROLL,
            0,
            0,
            0,
            0,
            self.window,
            ID_SEARCH as isize,
            self.hinstance,
            std::ptr::null_mut(),
        );
        self.add = self.control(
            BUTTON_CLASS,
            "＋ 添加连接",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
            ID_ADD,
            false,
        );
        self.refresh = self.control(
            BUTTON_CLASS,
            "刷新",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
            ID_REFRESH,
            false,
        );
        self.cards = CreateWindowExW(
            0,
            LIST_CLASS.as_ptr(),
            std::ptr::null(),
            WS_CHILD
                | WS_VISIBLE
                | WS_VSCROLL
                | WS_CLIPSIBLINGS
                | LBS_NOTIFY
                | LBS_OWNERDRAWFIXED
                | WS_TABSTOP,
            0,
            0,
            0,
            0,
            self.window,
            ID_CARDS as isize,
            self.hinstance,
            std::ptr::null_mut(),
        );
        self.cards_right = CreateWindowExW(
            0,
            LIST_CLASS.as_ptr(),
            std::ptr::null(),
            WS_CHILD
                | WS_VISIBLE
                | WS_VSCROLL
                | WS_CLIPSIBLINGS
                | LBS_NOTIFY
                | LBS_OWNERDRAWFIXED
                | WS_TABSTOP,
            0,
            0,
            0,
            0,
            self.window,
            ID_CARDS_RIGHT as isize,
            self.hinstance,
            std::ptr::null_mut(),
        );
        self.connect_all = self.control(
            BUTTON_CLASS,
            "全部连接",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
            ID_CONNECT_ALL,
            false,
        );
        self.section = self.control(
            STATIC_CLASS,
            "远程桌面连接",
            WS_CHILD | WS_VISIBLE,
            ID_SECTION,
            true,
        );
        self.section_hint = self.control(
            STATIC_CLASS,
            "双击全屏 · 右键更多",
            WS_CHILD | WS_VISIBLE,
            ID_SECTION_HINT,
            false,
        );
        self.footer = self.control(
            BUTTON_CLASS,
            "♡ 请作者喝咖啡",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
            ID_FOOTER,
            false,
        );
        self.donate_close = self.control(
            BUTTON_CLASS,
            "×",
            WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_OWNERDRAW,
            ID_DONATE_CLOSE,
            false,
        );
        self.remote_host = CreateWindowExW(
            0,
            STATIC_CLASS.as_ptr(),
            std::ptr::null(),
            WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            0,
            0,
            0,
            0,
            self.window,
            ID_REMOTE_HOST as isize,
            self.hinstance,
            std::ptr::null_mut(),
        );
        self.remote_back = self.control(
            BUTTON_CLASS,
            "← 返回",
            WS_CHILD | WS_TABSTOP | BS_OWNERDRAW,
            ID_REMOTE_BACK,
            false,
        );
        self.remote_fullscreen = self.control(
            BUTTON_CLASS,
            "全屏",
            WS_CHILD | WS_TABSTOP | BS_OWNERDRAW,
            ID_REMOTE_FULLSCREEN,
            false,
        );
        self.remote_title = self.control(STATIC_CLASS, "远程桌面", WS_CHILD, ID_REMOTE_TITLE, true);
        for (id, text) in [
            (ID_VIEW_ONE, "▣ 1"),
            (ID_VIEW_FOUR, "▦ 4"),
            (ID_VIEW_NINE, "▤ 9"),
            (ID_VIEW_FULLSCREEN, "⛶ 全屏"),
        ] {
            let button = self.control(
                BUTTON_CLASS,
                text,
                WS_CHILD | WS_TABSTOP | BS_OWNERDRAW,
                id,
                false,
            );
            match id {
                ID_VIEW_ONE => self.view_one = button,
                ID_VIEW_FOUR => self.view_four = button,
                ID_VIEW_NINE => self.view_nine = button,
                _ => self.view_fullscreen = button,
            }
        }
        for control in [self.group_title, self.count, self.section_hint] {
            let _ = SendMessageW(control, WM_SETFONT, self.font as usize, 1);
        }
        let _ = SendMessageW(self.title, WM_SETFONT, self.bold_font as usize, 1);
        let _ = SendMessageW(self.section, WM_SETFONT, self.bold_font as usize, 1);
        for control in [
            self.add,
            self.refresh,
            self.connect_all,
            self.remote_back,
            self.remote_fullscreen,
            self.view_one,
            self.view_four,
            self.view_nine,
            self.view_fullscreen,
            self.footer,
            self.donate_close,
        ] {
            let _ = SendMessageW(control, WM_SETFONT, self.button_font as usize, 1);
        }
        let _ = SendMessageW(
            self.settings_button,
            WM_SETFONT,
            self.footer_font as usize,
            1,
        );
        let _ = SendMessageW(self.search, WM_SETFONT, self.font as usize, 1);
        let _ = SendMessageW(self.sidebar, WM_SETFONT, self.font as usize, 1);
        let _ = SendMessageW(self.cards, WM_SETFONT, self.font as usize, 1);
        let _ = SendMessageW(self.cards_right, WM_SETFONT, self.font as usize, 1);
        let _ = SendMessageW(self.sidebar, LB_SETITEMHEIGHT, 0, 42);
        let _ = SendMessageW(self.cards, LB_SETITEMHEIGHT, 0, 154);
        let _ = SendMessageW(self.cards_right, LB_SETITEMHEIGHT, 0, 154);
        let placeholder = wide("搜索名称、地址或分组");
        let _ = SendMessageW(
            self.search,
            EM_SETCUEBANNER,
            1,
            placeholder.as_ptr() as isize,
        );
        let _ = SetTimer(self.window, 1, 250, None);
    }

    unsafe fn control(&self, class: &[u16], text: &str, style: u32, id: i32, bold: bool) -> HWND {
        let control = CreateWindowExW(
            0,
            class.as_ptr(),
            wide(text).as_ptr(),
            style,
            0,
            0,
            0,
            0,
            self.window,
            id as isize,
            self.hinstance,
            std::ptr::null_mut(),
        );
        let font = if bold { self.bold_font } else { self.font };
        let _ = SendMessageW(control, WM_SETFONT, font as usize, 1);
        control
    }

    unsafe fn layout(&mut self) {
        let mut rect = RECT::default();
        GetClientRect(self.window, &mut rect);
        let width = rect.right - rect.left;
        let height = rect.bottom - rect.top;
        if self.fullscreen {
            self.layout_remote();
            // 只有单画面全屏才有连接栏；4/9 网格时收起。
            // 注意必须用 fullscreen_single_tile：从管理界面点「全屏」进入时
            // fullscreen_tile 是 None，但实际就是单画面全屏，用 is_none() 会把栏 hide 掉。
            if self.fullscreen_single_tile().is_none() {
                if self.bar_expected {
                    trace_ui("bar hide layout:grid");
                }
                self.bar_expected = false;
                bar::hide(self.connection_bar);
            }
            let _ = InvalidateRect(self.window, std::ptr::null(), 1);
            return;
        }
        if self.bar_expected {
            trace_ui("bar hide layout:manager");
        }
        self.bar_expected = false;
        bar::hide(self.connection_bar);
        self.show_manager_controls(true);
        let sidebar_width = 108;
        let content_x = 128;
        let _ = MoveWindow(self.title, 20, 10, 260, 34, 1);
        let _ = MoveWindow(self.group_title, content_x, 12, 52, 36, 1);
        let _ = MoveWindow(self.count, content_x + 58, 12, 94, 36, 1);
        let search_x = content_x + 158;
        let add_x = width - 196;
        let _ = MoveWindow(
            self.search,
            search_x,
            12,
            (add_x - search_x - 12).max(120),
            36,
            1,
        );
        let _ = MoveWindow(self.add, add_x, 12, 108, 36, 1);
        let _ = MoveWindow(self.refresh, add_x + 118, 12, 62, 36, 1);
        let _ = MoveWindow(self.section, content_x, 62, 180, 28, 1);
        let _ = MoveWindow(self.connect_all, width - 394, 61, 92, 30, 1);
        let _ = MoveWindow(self.section_hint, width - 292, 64, 280, 24, 1);
        let _ = MoveWindow(self.sidebar, 12, 58, sidebar_width, height - 104, 1);
        let _ = MoveWindow(self.settings_button, 12, height - 35, sidebar_width, 28, 1);
        let cards_width = (width - content_x - 12).max(1);
        let cards_height = (height - 132).max(1);
        let column_gap = 12;
        let column_width = ((cards_width - column_gap) / 2).max(1);
        let item_height = (column_width * 9 / 16).max(120);
        let _ = SendMessageW(self.cards, LB_SETITEMHEIGHT, 0, item_height as isize);
        let _ = SendMessageW(self.cards_right, LB_SETITEMHEIGHT, 0, item_height as isize);
        let _ = MoveWindow(self.cards, content_x, 98, column_width, cards_height, 1);
        let _ = MoveWindow(
            self.cards_right,
            content_x + column_width + column_gap,
            98,
            column_width,
            cards_height,
            1,
        );
        let controls = [
            (self.view_one, 50),
            (self.view_four, 50),
            (self.view_nine, 50),
            (self.view_fullscreen, 110),
        ];
        let controls_width: i32 = controls.iter().map(|(_, width)| width).sum::<i32>() + 18;
        let mut control_x = width - 12 - controls_width;
        let _ = MoveWindow(self.footer, content_x, height - 39, 168, 32, 1);
        let _ = MoveWindow(self.donate_close, content_x + 176, height - 37, 28, 28, 1);
        for (control, control_width) in controls {
            let _ = MoveWindow(control, control_x, height - 35, control_width, 28, 1);
            let _ = ShowWindow(control, SW_SHOW);
            let _ = InvalidateRect(control, std::ptr::null(), 1);
            control_x += control_width + 6;
        }
        if !self.remote_tiles.is_empty() {
            self.layout_card_previews();
        }
        let _ = InvalidateRect(self.window, std::ptr::null(), 1);
    }

    unsafe fn layout_card_previews(&self) {
        for tile in &self.remote_tiles {
            self.set_session_top_level(tile, false);
            let Some(row) = self.visible.iter().position(|index| *index == tile.index) else {
                let _ = ShowWindow(tile.host, SW_HIDE);
                continue;
            };
            let list = if row % 2 == 0 {
                self.cards
            } else {
                self.cards_right
            };
            let item = row / 2;
            let mut item_rect = RECT::default();
            let result = SendMessageW(
                list,
                LB_GETITEMRECT,
                item,
                &mut item_rect as *mut RECT as isize,
            );
            if result == 0 {
                let _ = ShowWindow(tile.host, SW_HIDE);
                continue;
            }
            let mut points = [
                POINT {
                    x: item_rect.left,
                    y: item_rect.top,
                },
                POINT {
                    x: item_rect.right,
                    y: item_rect.bottom,
                },
            ];
            MapWindowPoints(list, self.window, points.as_mut_ptr(), 2);
            let x = points[0].x;
            let y = points[0].y;
            let card_width = (points[1].x - points[0].x).max(1);
            let card_height = (points[1].y - points[0].y).max(1);
            let _ = SetWindowPos(
                tile.host,
                0,
                x,
                y,
                card_width,
                card_height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            if tile.session != 0 {
                // 从全屏/最小化回来时窗口可能还处于最小化态，SW_SHOW 拉不起来。
                let _ = ShowWindow(
                    tile.session,
                    if IsIconic(tile.session) != 0 {
                        SW_RESTORE
                    } else {
                        SW_SHOW
                    },
                );
                let style = GetWindowLongPtrW(tile.session, GWL_STYLE) as u32;
                let _ = SetWindowLongPtrW(
                    tile.session,
                    GWL_STYLE,
                    (style & !(WS_MAXIMIZE | WS_VSCROLL | WS_HSCROLL)) as isize,
                );
                let _ = SetWindowPos(
                    tile.session,
                    0,
                    0,
                    0,
                    card_width,
                    card_height,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_NOSENDCHANGING,
                );
            }
        }
    }

    /// 找到某个连接在卡片列表中的位置（列表句柄 + 相对主窗口的矩形）。
    unsafe fn card_rect(&self, index: usize) -> Option<(HWND, i32, i32, i32, i32)> {
        let row = self.visible.iter().position(|value| *value == index)?;
        let list = if row % 2 == 0 { self.cards } else { self.cards_right };
        let item = row / 2;
        let mut item_rect = RECT::default();
        if SendMessageW(
            list,
            LB_GETITEMRECT,
            item,
            &mut item_rect as *mut RECT as isize,
        ) == 0
        {
            return None;
        }
        let mut points = [
            POINT {
                x: item_rect.left,
                y: item_rect.top,
            },
            POINT {
                x: item_rect.right,
                y: item_rect.bottom,
            },
        ];
        MapWindowPoints(list, self.window, points.as_mut_ptr(), 2);
        Some((
            list,
            points[0].x,
            points[0].y,
            (points[1].x - points[0].x).max(1),
            (points[1].y - points[0].y).max(1),
        ))
    }

    /// 原生全屏会话在退出全屏后不做 SetParent（mstsc 会抢回几何），
    /// 改为把它当作无框置顶窗口精确盖在对应卡片位置，视觉上就是回到框内实时显示。
    /// 把目标卡片滚动到可见区域并选中，然后重新摆放所有预览。
    unsafe fn reveal_card(&mut self, index: usize) {
        let Some((list, _, _, _, _)) = self.card_rect(index) else {
            return;
        };
        let row = self.visible.iter().position(|value| *value == index).unwrap_or(0);
        let item = row / 2;
        let _ = SendMessageW(list, LB_SETTOPINDEX, item, 0);
        let _ = SendMessageW(list, LB_SETCURSEL, item, 0);
        self.selected_card_list = list;
        self.layout_card_previews();
        let _ = InvalidateRect(list, std::ptr::null(), 1);
    }

    unsafe fn layout_remote(&mut self) {
        self.show_manager_controls(false);
        let monitor = MonitorFromWindow(self.window, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info) == 0 {
            return;
        }
        let host_width = (info.rcMonitor.right - info.rcMonitor.left).max(1);
        let host_height = (info.rcMonitor.bottom - info.rcMonitor.top).max(1);
        // 4/9 网格铺的是「桌面工作区」而不是整个显示器：
        // 底部要留出用户自己的任务栏，缺画面的格子直接露出他的桌面。
        let work_left = info.rcWork.left;
        let work_top = info.rcWork.top;
        let work_width = (info.rcWork.right - info.rcWork.left).max(1);
        let work_height = (info.rcWork.bottom - info.rcWork.top).max(1);
        let capacity = if self.fullscreen_tile.is_some() {
            1
        } else {
            self.view_mode.capacity()
        };
        let visible: Vec<usize> = if let Some(focused) = self.fullscreen_tile {
            (focused < self.remote_tiles.len())
                .then_some(focused)
                .into_iter()
                .collect()
        } else {
            (0..self.remote_tiles.len().min(capacity)).collect()
        };
        let columns = if capacity <= 1 {
            1
        } else {
            self.view_mode.columns()
        };
        let rows = ((capacity as i32 + columns - 1) / columns).max(1);
        let (cell_width, cell_height, start_x, start_y) = if capacity == 1 {
            (
                host_width,
                host_height,
                info.rcMonitor.left,
                info.rcMonitor.top,
            )
        } else {
            (
                (work_width / columns).max(16),
                (work_height / rows).max(16),
                work_left,
                work_top,
            )
        };

        for (slot, &position) in visible.iter().enumerate() {
            let Some(tile) = self.remote_tiles.get(position) else {
                continue;
            };
            self.set_session_top_level(tile, true);
            let target = if tile.session != 0 {
                tile.session
            } else {
                tile.host
            };
            // 最小化回来的会话要先还原，否则 SetWindowPos+SHOWWINDOW 不会把它显示出来。
            if tile.session != 0 && IsIconic(tile.session) != 0 {
                let _ = ShowWindow(tile.session, SW_RESTORE);
            }
            let column = slot as i32 % columns;
            let row = slot as i32 / columns;
            let x = start_x + column * cell_width;
            let y = start_y + row * cell_height;
            // 最后一列/行吸收除不尽的余数，避免右边和下边漏出 1~2px 的缝。
            let (width, height) = if capacity == 1 {
                (cell_width, cell_height)
            } else {
                (
                    cell_width
                        + if column == columns - 1 {
                            (work_width - cell_width * columns).max(0)
                        } else {
                            0
                        },
                    cell_height
                        + if row == rows - 1 {
                            (work_height - cell_height * rows).max(0)
                        } else {
                            0
                        },
                )
            };
            let _ = SetWindowPos(
                target,
                -1,
                x,
                y,
                width,
                height,
                SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }

        for (position, tile) in self.remote_tiles.iter().enumerate() {
            if !visible.contains(&position) {
                if tile.session != 0 && GetParent(tile.session) == 0 {
                    let _ = ShowWindow(tile.session, SW_HIDE);
                }
                let _ = ShowWindow(tile.host, SW_HIDE);
            }
        }
        // 远程窗口刚被提到置顶带，连接栏要再提一次，否则被画面盖住（看起来就像"链接框没了"）。
        if capacity == 1
            && self.fullscreen_single_tile().is_some()
            && bar::is_visible(self.connection_bar)
        {
            bar::raise(self.connection_bar);
        }
    }

    unsafe fn set_tile_top_level(&self, tile: &RemoteTile, top_level: bool) {
        if top_level {
            let style = (WS_POPUP | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS) as isize;
            let extended = (WS_EX_TOPMOST | WS_EX_TOOLWINDOW) as isize;
            if GetParent(tile.host) != 0
                || GetWindowLongPtrW(tile.host, GWL_STYLE) != style
                || GetWindowLongPtrW(tile.host, GWL_EXSTYLE) != extended
            {
                let _ = SetParent(tile.host, 0);
                let _ = SetWindowLongPtrW(tile.host, GWL_STYLE, style);
                let _ = SetWindowLongPtrW(tile.host, GWL_EXSTYLE, extended);
            }
        } else {
            let style = (WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS) as isize;
            if GetParent(tile.host) != self.window
                || GetWindowLongPtrW(tile.host, GWL_STYLE) != style
                || GetWindowLongPtrW(tile.host, GWL_EXSTYLE) != 0
            {
                let _ = SetParent(tile.host, self.window);
                let _ = SetWindowLongPtrW(tile.host, GWL_STYLE, style);
                let _ = SetWindowLongPtrW(tile.host, GWL_EXSTYLE, 0);
            }
        }
    }

    unsafe fn set_session_top_level(&self, tile: &RemoteTile, top_level: bool) {
        if tile.session == 0 {
            self.set_tile_top_level(tile, top_level);
            return;
        }
        if top_level {
            let style = (WS_POPUP | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS) as isize;
            let extended = (WS_EX_TOPMOST | WS_EX_TOOLWINDOW) as isize;
            if GetParent(tile.session) != 0
                || GetWindowLongPtrW(tile.session, GWL_STYLE) != style
                || GetWindowLongPtrW(tile.session, GWL_EXSTYLE) != extended
            {
                let _ = SetParent(tile.session, 0);
                let _ = SetWindowLongPtrW(tile.session, GWL_STYLE, style);
                let _ = SetWindowLongPtrW(tile.session, GWL_EXSTYLE, extended);
            }
            let _ = ShowWindow(tile.host, SW_HIDE);
        } else {
            let style = tile.child_style as isize;
            let extended = tile.child_exstyle as isize;
            if GetParent(tile.session) != tile.host
                || GetWindowLongPtrW(tile.session, GWL_STYLE) != style
                || GetWindowLongPtrW(tile.session, GWL_EXSTYLE) != extended
            {
                let _ = SetParent(tile.session, tile.host);
                let _ = SetWindowLongPtrW(tile.session, GWL_STYLE, style);
                let _ = SetWindowLongPtrW(tile.session, GWL_EXSTYLE, extended);
            }
        }
    }

    unsafe fn restore_tile_hosts(&mut self) {
        for tile in &self.remote_tiles {
            self.set_session_top_level(tile, false);
            self.set_tile_top_level(tile, false);
        }
    }

    unsafe fn show_manager_controls(&self, show: bool) {
        let command = if show { SW_SHOW } else { SW_HIDE };
        for control in [
            self.sidebar,
            self.settings_button,
            self.cards,
            self.search,
            self.title,
            self.group_title,
            self.count,
            self.add,
            self.refresh,
            self.section,
            self.section_hint,
            self.connect_all,
        ] {
            let _ = ShowWindow(control, command);
        }
        let donation_command = if show && self.donation_visible {
            SW_SHOW
        } else {
            SW_HIDE
        };
        let _ = ShowWindow(self.footer, donation_command);
        let _ = ShowWindow(self.donate_close, donation_command);
        let right_command = if show && self.visible.len() > 1 {
            SW_SHOW
        } else {
            SW_HIDE
        };
        let _ = ShowWindow(self.cards_right, right_command);
        for control in [
            self.view_one,
            self.view_four,
            self.view_nine,
            self.view_fullscreen,
        ] {
            let _ = ShowWindow(control, if show { SW_SHOW } else { SW_HIDE });
        }
    }

    unsafe fn create_remote_tile(&mut self, index: usize) {
        let host = CreateWindowExW(
            0,
            REMOTE_TILE_CLASS.as_ptr(),
            std::ptr::null(),
            WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            0,
            0,
            16,
            9,
            self.window,
            0,
            self.hinstance,
            std::ptr::null_mut(),
        );
        SetWindowLongPtrW(host, GWLP_USERDATA, self as *mut App as isize);
        self.remote_tiles.push(RemoteTile {
            index,
            root: 0,
            host,
            session: 0,
            previous_proc: 0,
            child_style: 0,
            child_exstyle: 0,
            label: String::new(),
        });
        self.session_settle_until = Instant::now() + Duration::from_secs(5);
        self.show_manager_controls(true);
        if !self.fullscreen {
            self.windowed_style = GetWindowLongPtrW(self.window, GWL_STYLE);
            self.windowed_placement = WINDOWPLACEMENT {
                length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            let _ = GetWindowPlacement(self.window, &mut self.windowed_placement);
        }
        self.layout();
    }

    unsafe fn attach_remote(&mut self, root: usize, session: HWND) {
        {
            use std::io::Write;
            if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("rdpdock-attach-trace.log")) {
                let _ = writeln!(log, "attach root={root} session={session}");
            }
        }
        if session == 0 || IsWindow(session) == 0 || root == 0 {
            return;
        }
        let root = root as u64;
        let Some(tile_index) = self.connecting_roots.remove(&root) else {
            if self.remote_tiles.iter().any(|tile| tile.root == root) {
                return;
            }
            return;
        };
        let auto_fullscreen = self
            .pending_fullscreen
            .remove(&(root as u64))
            .unwrap_or(false);
        let app_pointer = self as *mut App as *mut c_void;
        let Some(tile) = self.remote_tiles.get_mut(tile_index) else {
            return;
        };
        tile.root = root as u64;
        tile.session = session;
        self.session_settle_until = Instant::now() + Duration::from_secs(5);
        let style = GetWindowLongPtrW(session, GWL_STYLE) as u32;
        let child_style = (style
            & !(WS_POPUP
                | WS_CAPTION
                | WS_SYSMENU
                | WS_THICKFRAME
                | WS_MINIMIZEBOX
                | WS_MAXIMIZEBOX
                | WS_MAXIMIZE
                | WS_VSCROLL
                | WS_HSCROLL))
            | WS_CHILD
            | WS_VISIBLE
            | WS_CLIPCHILDREN
            | WS_CLIPSIBLINGS;
        let extended = GetWindowLongPtrW(session, GWL_EXSTYLE) as u32;
        let child_exstyle = extended & !(WS_EX_APPWINDOW | WS_EX_TOOLWINDOW);
        tile.child_style = child_style;
        tile.child_exstyle = child_exstyle;
        self.active_session = session;
        self.active_root = root as u64;
        if let Some(connection) = self.connections.get(tile.index) {
            set_text(self.remote_title, connection.display_name());
        }
        if auto_fullscreen {
            self.fullscreen = true;
            self.fullscreen_tile = Some(tile_index);
            self.show_manager_controls(false);
            self.layout();
            self.apply_fullscreen_backdrop();
            // 自己画连接栏（mstsc 窗口模式下没有原生连接栏）。
            let label = self
                .remote_tiles
                .get(tile_index)
                .map(|tile| bar::short_label(&tile.label))
                .unwrap_or_default();
            bar::show(self.connection_bar, session, &label);
            self.bar_expected = true;
            self.sync_hotkeys();
            session::activate_remote_window(session);
            return;
        }
        let _ = SetWindowLongPtrW(session, GWL_STYLE, child_style as isize);
        let _ = SetWindowLongPtrW(session, GWL_EXSTYLE, child_exstyle as isize);
        let parent_result = SetParent(session, tile.host);
        {
            use std::io::Write;
            if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("rdpdock-attach-trace.log")) {
                let _ = writeln!(log, "parent session={session} host={} result={parent_result} error={}", tile.host, GetLastError());
            }
        }
        let _ = SetPropW(session, RDPDOCK_APP_PROPERTY.as_ptr(), app_pointer);
        tile.previous_proc = SetWindowLongPtrW(
            session,
            GWLP_WNDPROC,
            remote_session_wndproc as *const () as isize,
        );
        self.layout();
        session::activate_remote_window(session);
        self.sync_hotkeys();
    }

    unsafe fn detach_remote(&mut self, root: usize) {
        let pending_position = self.connecting_roots.remove(&(root as u64));
        let position = pending_position.or_else(|| {
            self.remote_tiles
                .iter()
                .position(|tile| tile.root == root as u64)
        });
        let Some(position) = position else {
            self.pending_fullscreen.remove(&(root as u64));
            if self.remote_tiles.is_empty() && self.connecting_roots.is_empty() {
                self.return_to_manager();
            }
            return;
        };
        if position >= self.remote_tiles.len() {
            return;
        }
        let tile = self.remote_tiles.remove(position);
        if tile.session != 0 && IsWindow(tile.session) != 0 && tile.previous_proc != 0 {
            let _ = RemovePropW(tile.session, RDPDOCK_APP_PROPERTY.as_ptr());
            let _ = SetWindowLongPtrW(tile.session, GWLP_WNDPROC, tile.previous_proc);
        }
        let _ = DestroyWindow(tile.host);
        if self.fullscreen_tile == Some(position) {
            self.fullscreen_tile = None;
        } else if let Some(focused) = self.fullscreen_tile {
            if focused > position {
                self.fullscreen_tile = Some(focused - 1);
            }
        }
        self.pending_fullscreen.remove(&(root as u64));
        for tile_index in self.connecting_roots.values_mut() {
            if *tile_index > position {
                *tile_index -= 1;
            }
        }
        if self.remote_tiles.is_empty() && self.connecting_roots.is_empty() {
            self.return_to_manager();
            return;
        }
        self.active_session = self
            .remote_tiles
            .iter()
            .find(|tile| tile.session != 0)
            .map(|tile| tile.session)
            .unwrap_or(0);
        self.active_root = self
            .remote_tiles
            .iter()
            .find(|tile| tile.root != 0)
            .map(|tile| tile.root)
            .unwrap_or(0);
        self.layout();
    }

    unsafe fn return_to_manager(&mut self) {
        if self.fullscreen {
            self.exit_fullscreen();
        }
        self.active_session = 0;
        self.active_root = 0;
        self.last_action = None;
        self.fullscreen_tile = None;
        self.show_manager_controls(true);
        self.layout();
        let _ = ShowWindow(self.window, SW_RESTORE);
        let _ = SetForegroundWindow(self.window);
    }

    /// 当前是不是 4/9 自绘网格全屏（而不是单画面全屏）。
    ///
    /// 这种模式下 RDPDock 主窗口要整个隐藏：远程画面是顶层 TOPMOST 窗口，
    /// 画面摆不到的格子交给用户自己的桌面去显示。
    fn is_grid_fullscreen(&self) -> bool {
        self.fullscreen && self.fullscreen_tile.is_none() && self.view_mode != ViewMode::One
    }

    /// 按当前全屏形态摆主窗口：
    /// - 4/9 网格：整个隐藏，空出来的格子露出用户自己的桌面；
    /// - 单画面：压到最底层（远程画面是 TOPMOST，盖住它），任务栏按钮还在。
    ///
    /// 视图切换（1↔4↔9）也要调用它，否则"先进全屏、再切 4 屏"时主窗口会留在屏幕上，
    /// 挡住本该露出桌面的格子。
    unsafe fn apply_fullscreen_backdrop(&mut self) {
        if !self.fullscreen {
            return;
        }
        if self.is_grid_fullscreen() {
            let _ = ShowWindow(self.window, SW_HIDE);
            return;
        }
        if IsWindowVisible(self.window) == 0 {
            let _ = ShowWindow(self.window, SW_SHOWNOACTIVATE);
        }
        let _ = SetWindowPos(
            self.window,
            1, // HWND_BOTTOM
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }

    /// 全屏状态下实际只显示一个远程画面时，返回该画面的 tile 序号。
    ///
    /// 两条路都会走到单画面全屏：
    /// - 双击卡片连接：`fullscreen_tile = Some(i)`；
    /// - 管理界面点「全屏」按钮：`enter_fullscreen(None)`，fullscreen_tile 是 None，
    ///   但 ViewMode::One 的容量就是 1，layout_remote 只会摆第一个画面。
    /// 之前只认 fullscreen_tile，导致后一条路连接栏不显示。
    fn fullscreen_single_tile(&self) -> Option<usize> {
        if !self.fullscreen {
            return None;
        }
        if let Some(index) = self.fullscreen_tile {
            return (index < self.remote_tiles.len()).then_some(index);
        }
        if self.view_mode == ViewMode::One && !self.remote_tiles.is_empty() {
            return Some(0);
        }
        None
    }

    /// 单画面全屏不用任何热键：操作全部走自绘连接栏，按键原样送到远程。
    /// 本机管理界面和 4/9 网格（窗口模式）保留全局热键。
    fn sync_hotkeys(&self) {
        let suspend = self.fullscreen && self.fullscreen_single_tile().is_some();
        if suspend != session::hotkeys_suspended() {
            session::set_hotkeys_suspended(self.window, suspend, &self.settings.shortcuts);
        }
    }

    unsafe fn enter_fullscreen(&mut self, tile: Option<usize>) {
        if self.remote_tiles.is_empty() {
            return;
        }
        if self.fullscreen && self.fullscreen_tile == tile {
            self.exit_fullscreen();
            return;
        }
        if self.fullscreen && self.fullscreen_tile.is_some() && tile.is_none() {
            self.exit_fullscreen();
            return;
        }
        if !self.fullscreen {
            let _ = ShowWindow(self.window, SW_RESTORE);
            self.windowed_placement = WINDOWPLACEMENT {
                length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            if GetWindowPlacement(self.window, &mut self.windowed_placement) == 0 {
                return;
            }
            self.windowed_style = GetWindowLongPtrW(self.window, GWL_STYLE);
        }
        self.fullscreen = true;
        self.fullscreen_tile = tile;
        self.session_settle_until = Instant::now() + Duration::from_secs(5);
        self.show_manager_controls(false);
        for control in [
            self.remote_back,
            self.remote_fullscreen,
            self.remote_title,
            self.view_one,
            self.view_four,
            self.view_nine,
            self.view_fullscreen,
        ] {
            let _ = ShowWindow(control, SW_HIDE);
        }
        self.layout();
        self.bar_expected = self.fullscreen_single_tile().is_some();
        if let Some(index) = self.fullscreen_single_tile() {
            if let Some(tile) = self.remote_tiles.get(index) {
                // 单画面全屏：显示我们自己的连接栏（mstsc 窗口模式下没有原生连接栏）。
                bar::show(
                    self.connection_bar,
                    tile.session,
                    &bar::short_label(&tile.label),
                );
            }
        }
        let target_session = self
            .fullscreen_tile
            .and_then(|index| self.remote_tiles.get(index))
            .map(|tile| tile.session)
            .filter(|session| *session != 0)
            .or_else(|| {
                self.remote_tiles
                    .iter()
                    .find(|tile| tile.session == self.active_session)
                    .map(|tile| tile.session)
            })
            .or_else(|| {
                self.remote_tiles
                    .iter()
                    .find(|tile| tile.session != 0)
                    .map(|tile| tile.session)
            })
            .unwrap_or(0);
        if target_session != 0 {
            session::activate_remote_window(target_session);
        }
        // 单画面全屏：把主窗口压到最底层，远程画面（TOPMOST）铺满整屏盖住它，
        // 任务栏按钮还能点回来。网格全屏上面已经隐藏过，这里不再动它。
        self.apply_fullscreen_backdrop();
        self.sync_hotkeys();
    }

    unsafe fn exit_fullscreen(&mut self) {
        if !self.fullscreen {
            return;
        }
        // 单画面视图下点「全屏」进入时 fullscreen_tile 是 None，
        // 这里补上真实画面序号，退出后能把对应卡片滚回可见区域。
        let focused = self.fullscreen_single_tile().or(self.fullscreen_tile);
        self.bar_expected = false;
        trace_ui("bar hide exit_fullscreen");
        bar::hide(self.connection_bar);
        self.fullscreen = false;
        self.sync_hotkeys();
        // 保留目标框索引，下面据此把卡片滚动到可见区域。
        self.session_settle_until = Instant::now() + Duration::from_secs(3);
        self.restore_tile_hosts();
        let _ = SetWindowLongPtrW(self.window, GWL_STYLE, self.windowed_style);
        let _ = SetWindowLongPtrW(
            self.window,
            GWL_EXSTYLE,
            (WS_EX_APPWINDOW | WS_EX_WINDOWEDGE) as isize,
        );
        let _ = SetWindowPlacement(self.window, &mut self.windowed_placement);
        let _ = ShowWindow(self.window, SW_RESTORE);
        self.show_manager_controls(true);
        self.layout();
        if let Some(index) = focused {
            self.reveal_card(index);
        }
        let _ = SetForegroundWindow(self.window);
    }

    unsafe fn focus_tile(&mut self, host: HWND) -> Option<usize> {
        let position = self
            .remote_tiles
            .iter()
            .position(|tile| tile.host == host)?;
        let session = self.remote_tiles[position].session;
        self.active_root = self.remote_tiles[position].root;
        self.active_session = session;
        if session != 0 {
            session::focus_remote_input(session);
        }
        Some(position)
    }

    unsafe fn handle_session_action(&mut self, action: usize) {
        trace_ui(&format!("action={action} fullscreen={} iconic={}", self.fullscreen, IsIconic(self.window)));
        let now = Instant::now();
        if self.last_action.is_some_and(|(previous, time)| {
            previous == action && now.duration_since(time) < std::time::Duration::from_millis(800)
        }) {
            return;
        }
        self.last_action = Some((action, now));
        match action {
            session::ACTION_MINIMIZE => {
                let resume_fullscreen = self.fullscreen.then_some(self.fullscreen_tile);
                if self.fullscreen {
                    self.restore_fullscreen_after_minimize = true;
                    self.restore_fullscreen_tile = self.fullscreen_tile;
                    bar::hide(self.connection_bar);
                    for tile in &self.remote_tiles {
                        if tile.session != 0 && GetParent(tile.session) == 0 {
                            // 用最小化代替隐藏：隐藏后再显示，mstsc 的画面会一直黑着。
                            let _ = ShowWindow(tile.session, SW_MINIMIZE);
                        }
                    }
                    let _ = ShowWindow(self.window, SW_MINIMIZE);
                    return;
                }
                if let Some(tile) = resume_fullscreen {
                    self.restore_fullscreen_after_minimize = true;
                    self.restore_fullscreen_tile = tile;
                }
                let _ = ShowWindow(self.window, SW_MINIMIZE);
            }
            session::ACTION_RESTORE => {
                if IsIconic(self.window) != 0 || self.restore_fullscreen_after_minimize {
                    // 最小化时“还原”只负责恢复窗口；WM_SIZE 会把远程画面带回原全屏。
                    // 之前未置位时会误走 enter_fullscreen，导致最小化后按键看起来没反应。
                    let _ = ShowWindow(self.window, SW_RESTORE);
                } else if self.fullscreen {
                    self.exit_fullscreen();
                } else {
                    self.enter_fullscreen(None);
                }
            }
            session::ACTION_CONNECTION_BAR => {
                // “显示连接栏”快捷键：显示我们自绘的那条（不再依赖 mstsc 原生连接栏）。
                if let Some(tile) = self
                    .fullscreen_single_tile()
                    .and_then(|index| self.remote_tiles.get(index))
                {
                    self.bar_expected = true;
                    bar::show(
                        self.connection_bar,
                        tile.session,
                        &bar::short_label(&tile.label),
                    );
                }
            }
            session::ACTION_HIDE_BAR => {
                // 连接栏上的「收起」：只藏这条栏，会话和全屏都不动。
                self.bar_expected = false;
                trace_ui("bar hide action:hide_bar");
                bar::hide(self.connection_bar);
            }
            session::ACTION_CLOSE => {
                let root = self
                    .fullscreen_single_tile()
                    .and_then(|index| self.remote_tiles.get(index))
                    .map(|tile| tile.root)
                    .or_else(|| {
                        self.remote_tiles
                            .iter()
                            .find(|tile| tile.root == self.active_root && tile.root != 0)
                            .map(|tile| tile.root)
                    })
                    .or_else(|| {
                        self.remote_tiles
                            .iter()
                            .find(|tile| tile.session != 0)
                            .map(|tile| tile.root)
                    })
                    .unwrap_or(0);
                if root != 0 {
                    session::disconnect(root);
                }
            }
            _ => {}
        }
    }

    fn reload(&mut self) {
        self.connections = self.repository.load_all().unwrap_or_default();
        let mut groups = vec![GroupFilter::All];
        if self
            .connections
            .iter()
            .any(|connection| connection.group.trim().is_empty())
        {
            groups.push(GroupFilter::Ungrouped);
        }
        let mut custom: Vec<String> = self
            .connections
            .iter()
            .map(|connection| connection.group.trim().to_string())
            .filter(|group| !group.is_empty())
            .collect();
        custom.sort_by_key(|group| group.to_lowercase());
        custom.dedup();
        groups.extend(custom.into_iter().map(GroupFilter::Custom));
        let selected_label = self
            .groups
            .get(self.selected)
            .cloned()
            .unwrap_or(GroupFilter::All);
        self.selected = groups
            .iter()
            .position(|group| group == &selected_label)
            .unwrap_or(0);
        self.groups = groups;
        unsafe {
            self.rebuild_sidebar();
        }
        self.filter_connections();
    }

    unsafe fn rebuild_sidebar(&self) {
        let _ = SendMessageW(self.sidebar, LB_RESETCONTENT, 0, 0);
        for (index, group) in self.groups.iter().enumerate() {
            let label = wide(&group.label());
            let item = SendMessageW(self.sidebar, LB_ADDSTRING, 0, label.as_ptr() as isize) as i32;
            if item >= 0 {
                let _ = SendMessageW(self.sidebar, LB_SETITEMDATA, item as usize, index as isize);
            }
        }
        if self.selected < self.groups.len() {
            let _ = SendMessageW(self.sidebar, LB_SETCURSEL, self.selected, 0);
        }
    }

    fn filter_connections(&mut self) {
        let query = unsafe { get_text(self.search) }.trim().to_lowercase();
        let filter = self
            .groups
            .get(self.selected)
            .cloned()
            .unwrap_or(GroupFilter::All);
        self.visible = self
            .connections
            .iter()
            .enumerate()
            .filter_map(|(index, connection)| {
                let group_match = match &filter {
                    GroupFilter::All => true,
                    GroupFilter::Ungrouped => connection.group.trim().is_empty(),
                    GroupFilter::Custom(name) => connection.group.trim() == name,
                };
                let search_match = query.is_empty()
                    || [
                        connection.name.as_str(),
                        connection.address.as_str(),
                        connection.group.as_str(),
                        connection.id.as_str(),
                    ]
                    .iter()
                    .any(|value| value.to_lowercase().contains(&query));
                (group_match && search_match).then_some(index)
            })
            .collect();
        unsafe {
            let _ = SendMessageW(self.cards, LB_RESETCONTENT, 0, 0);
            let _ = SendMessageW(self.cards_right, LB_RESETCONTENT, 0, 0);
            self.selected_card_list = 0;
            for (row, &index) in self.visible.iter().enumerate() {
                let connection = &self.connections[index];
                let label = wide(&format!(
                    "{}\n{}\n{}",
                    connection.display_name(),
                    connection.address,
                    connection.group
                ));
                let list = if row % 2 == 0 {
                    self.cards
                } else {
                    self.cards_right
                };
                let item = SendMessageW(list, LB_ADDSTRING, 0, label.as_ptr() as isize) as i32;
                if item >= 0 {
                    let _ = SendMessageW(list, LB_SETITEMDATA, item as usize, index as isize);
                }
            }
            set_text(self.group_title, &filter.label());
            set_text(self.count, &format!("连接数：{}", self.visible.len()));
            let _ = InvalidateRect(self.cards, std::ptr::null(), 1);
            let _ = InvalidateRect(self.cards_right, std::ptr::null(), 1);
            let _ = ShowWindow(
                self.cards_right,
                if self.visible.len() > 1 {
                    SW_SHOW
                } else {
                    SW_HIDE
                },
            );
        }
        if !self.remote_tiles.is_empty() {
            unsafe {
                self.layout();
            }
        }
    }

    fn selected_card(&self) -> Option<usize> {
        if self.selected_card_list == 0 {
            return None;
        }
        unsafe {
            let row = SendMessageW(self.selected_card_list, LB_GETCURSEL, 0, 0);
            if row < 0 {
                return None;
            }
            let index =
                SendMessageW(self.selected_card_list, LB_GETITEMDATA, row as usize, 0) as usize;
            (index < self.connections.len()).then_some(index)
        }
    }

    fn connect_index(&mut self, index: usize) {
        if self.remote_tiles.iter().any(|tile| tile.index == index) {
            if let Some(tile) = self
                .remote_tiles
                .iter()
                .position(|tile| tile.index == index)
            {
                unsafe {
                    self.fullscreen_tile = Some(tile);
                    if !self.fullscreen {
                        self.enter_fullscreen(Some(tile));
                    } else {
                        self.layout();
                    }
                }
            }
            return;
        }
        self.start_connection(index, true);
    }

    fn connect_visible(&mut self) {
        let indices = self.visible.clone();
        if indices.is_empty() {
            self.message("当前分组或搜索结果中没有连接。", false);
            return;
        }
        let mut started = 0;
        for index in indices {
            if self.remote_tiles.iter().any(|tile| tile.index == index) {
                continue;
            }
            if self.start_connection(index, false) {
                started += 1;
            }
        }
        if started > 1 {
            self.view_mode = if self.remote_tiles.len() <= 4 {
                ViewMode::Four
            } else {
                ViewMode::Nine
            };
            unsafe {
                self.layout();
            }
        }
        if started == 0 {
            self.message("所选连接已经全部打开。", false);
        }
    }

    /// 连接快捷键（Ctrl+1..0）的统一入口，管理界面和远程画面在前台时都走这里。
    /// 已经连着的连接不再开第二个 mstsc，直接把那个画面提到前面。
    fn open_connection(&mut self, index: usize) {
        let Some(&connection) = self.visible.get(index) else {
            trace_ui(&format!(
                "connect shortcut index={index} ignored, visible={}",
                self.visible.len()
            ));
            return;
        };
        trace_ui(&format!(
            "connect shortcut index={index} connection={connection} fullscreen={}",
            self.fullscreen
        ));
        if let Some(position) = self
            .remote_tiles
            .iter()
            .position(|tile| tile.index == connection && tile.session != 0)
        {
            let host = self.remote_tiles[position].host;
            let session = self.remote_tiles[position].session;
            unsafe {
                self.focus_tile(host);
                if session != 0 {
                    session::activate_remote_window(session);
                }
            }
            return;
        }
        let fullscreen = self.fullscreen;
        self.start_connection(connection, fullscreen);
    }

    fn start_connection(&mut self, index: usize, fullscreen: bool) -> bool {
        let Some(mut connection) = self.connections.get(index).cloned() else {
            trace_ui(&format!("start_connection index={index} missing"));
            return false;
        };
        if connection.address.trim().is_empty() {
            self.message("请先填写完整地址。", false);
            self.open_editor(connection, false);
            return false;
        }
        // 统一用窗口模式连接：屏幕尺寸照样按显示器分辨率协商（desktopwidth/height），
        // 但 mstsc 窗口本身是普通窗口，才能被 RDPDock 无框全屏、缩小、塞回卡片。
        connection
            .document
            .set_int("screen mode id", Some(1));
        // keyboardhook=1：Windows 键组合（Win+Shift+S 截图等）一律发到远程计算机。
        // 之前是 2（仅原生全屏），而 RDPDock 的全屏不是 mstsc 原生全屏，导致远程收不到。
        connection
            .document
            .set_int("keyboardhook", Some(1));
        // 连接栏由 RDPDock 自己画，关闭 mstsc 原生的那条，避免出现两条。
        connection
            .document
            .set_int("displayconnectionbar", Some(0));
        let _ = fullscreen;
        connection.document.set_int("pinconnectionbar", Some(0));
        connection.document.set_int("smart sizing", Some(1));
        // 动态分辨率更新：窗口被 RDPDock 摆到格子大小后，让 mstsc 把远程会话
        // 分辨率同步成窗口大小，而不是等比缩放留黑边。
        connection
            .document
            .set_int("dynamic resolution", Some(1));
        let (desktop_width, desktop_height) = self.remote_cell_size();
        connection
            .document
            .set_int("desktopwidth", Some(desktop_width));
        connection
            .document
            .set_int("desktopheight", Some(desktop_height));
        if connection.save().is_err() {
            self.message("保存连接文件失败。", false);
            return false;
        }
        let tile_index = self.remote_tiles.len();
        match session::connect(self.window, &connection.path) {
            Ok(root) => {
                trace_ui(&format!("start_connection index={index} root={root}"));
                self.connecting_roots.insert(root, tile_index);
                self.pending_fullscreen.insert(root, fullscreen);
                unsafe {
                    self.create_remote_tile(index);
                }
                if let Some(tile) = self.remote_tiles.last_mut() {
                    tile.root = root;
                    tile.label = if connection.name.trim().is_empty() {
                        connection.address.clone()
                    } else {
                        connection.name.clone()
                    };
                }
                true
            }
            Err(error) => {
                trace_ui(&format!("start_connection index={index} failed: {error}"));
                self.message("无法启动 Windows 远程桌面。", false);
                false
            }
        }
    }

    /// 给远程会话协商「和它将要显示的位置一样大」的桌面分辨率。
    ///
    /// 4/9 屏时一个格子只有屏幕的 1/4、1/9，如果还按整屏分辨率去协商，
    /// mstsc 只能等比缩放画面，宽高比对不上就会在左右各留一条黑边
    /// （1920×1080 的画面塞进 960×516 的格子，左右各约 21px）。
    fn remote_cell_size(&self) -> (i32, i32) {
        let mut width = 1280;
        let mut height = 720;
        unsafe {
            let monitor = MonitorFromWindow(self.window, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(monitor, &mut info) != 0 {
                if !self.fullscreen && self.view_mode != ViewMode::One {
                    // 非全屏时按当前视图的格子给：管理界面点连接 → 4 屏全屏后正好铺满。
                    let area_width = info.rcWork.right - info.rcWork.left;
                    let area_height = info.rcWork.bottom - info.rcWork.top;
                    let columns = self.view_mode.columns();
                    let rows = ((self.view_mode.capacity() as i32 + columns - 1) / columns).max(1);
                    // 不要在这里抬下限：9 屏格子只有 640×344，抬到 360 会让远程分辨率
                    // 比格子高，mstsc 又得等比缩小，两侧黑边又回来了。
                    width = (area_width / columns).max(200);
                    height = (area_height / rows).max(200);
                } else {
                    width = info.rcMonitor.right - info.rcMonitor.left;
                    height = info.rcMonitor.bottom - info.rcMonitor.top;
                }
            }
        }
        // 下限只防呆（RDP 最小 200×200），不能比格子大，否则 mstsc 又得缩回去留黑边。
        (width.max(200), height.max(200))
    }

    fn open_editor(&mut self, connection: Connection, is_new: bool) {
        if self.editor.is_some() {
            return;
        }
        unsafe {
            let editor = CreateWindowExW(
                WS_EX_DLGMODALFRAME | WS_EX_WINDOWEDGE,
                EDITOR_CLASS.as_ptr(),
                wide(if is_new {
                    "添加连接"
                } else {
                    "编辑连接"
                })
                .as_ptr(),
                WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN,
                0,
                0,
                500,
                492,
                self.window,
                0,
                self.hinstance,
                std::ptr::null_mut(),
            );
            if editor == 0 {
                return;
            }
            EnableWindow(self.window, 0);
            let create = |class: &[u16], text: &str, style: u32, id: i32| {
                CreateWindowExW(
                    if id >= 201 && id <= 206 {
                        WS_EX_CLIENTEDGE
                    } else {
                        0
                    },
                    class.as_ptr(),
                    wide(text).as_ptr(),
                    style,
                    0,
                    0,
                    0,
                    0,
                    editor,
                    id as isize,
                    self.hinstance,
                    std::ptr::null_mut(),
                )
            };
            let label = |text: &str, id: i32| {
                let h = create(STATIC_CLASS, text, WS_CHILD | WS_VISIBLE, id);
                let _ = SendMessageW(h, WM_SETFONT, self.font as usize, 1);
                h
            };
            let field = |text: &str, id: i32| {
                let h = create(
                    EDIT_CLASS,
                    text,
                    WS_CHILD | WS_VISIBLE | WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL,
                    id,
                );
                let _ = SendMessageW(h, WM_SETFONT, self.font as usize, 1);
                h
            };
            label("名称", 210);
            label("完整地址", 211);
            label("分组", 212);
            label("背景图片", 213);
            label("起始显示器", 214);
            label("显示器数量", 215);
            let name = field(&connection.name, ID_NAME);
            let address = field(&connection.address, ID_ADDRESS);
            let group = field(&connection.group, ID_GROUP_EDIT);
            let background = field(&connection.background, ID_BACKGROUND);
            let monitor_from = field(
                &connection
                    .monitor_from
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
                ID_MONITOR_FROM,
            );
            let monitor_span = field(
                &connection
                    .monitor_span
                    .map(|value| value.to_string())
                    .unwrap_or_default(),
                ID_MONITOR_SPAN,
            );
            let pinned = create(
                BUTTON_CLASS,
                "置顶此连接",
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_AUTOCHECKBOX,
                ID_PINNED,
            );
            let _ = SendMessageW(pinned, WM_SETFONT, self.font as usize, 1);
            let _ = SendMessageW(
                pinned,
                BM_SETCHECK,
                i32::from(connection.pinned) as usize,
                0,
            );
            for (id, text) in [
                (ID_SAVE, "保存"),
                (ID_CANCEL, "取消"),
                (ID_DELETE, "删除"),
                (ID_ADVANCED, "远程桌面属性"),
            ] {
                let button = create(
                    BUTTON_CLASS,
                    text,
                    WS_CHILD
                        | WS_VISIBLE
                        | WS_TABSTOP
                        | if id == ID_SAVE { BS_DEFPUSHBUTTON } else { 0 },
                    id,
                );
                let _ = SendMessageW(button, WM_SETFONT, self.font as usize, 1);
            }
            self.editor = Some(EditorState {
                connection,
                is_new,
                name,
                address,
                group,
                background,
                monitor_from,
                monitor_span,
                pinned,
                window: editor,
            });
            let state = self.editor.as_mut().unwrap();
            layout_editor(state);
            let mut rect = RECT::default();
            GetWindowRect(self.window, &mut rect);
            let x = rect.left + ((rect.right - rect.left) - 500) / 2;
            let y = rect.top + ((rect.bottom - rect.top) - 492) / 2;
            let _ = SetWindowPos(editor, 0, x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER);
            let _ = ShowWindow(editor, SW_SHOW);
            let _ = SetFocus(name);
        }
    }

    fn close_editor(&mut self, save: bool) {
        let Some(mut state) = self.editor.take() else {
            return;
        };
        unsafe {
            if save {
                state.connection.name = get_text(state.name).trim().to_string();
                state.connection.address = get_text(state.address).trim().to_string();
                state.connection.group = get_text(state.group).trim().to_string();
                state.connection.background = get_text(state.background).trim().to_string();
                state.connection.pinned =
                    SendMessageW(state.pinned, BM_GETCHECK, 0, 0) as u32 & 1 != 0;
                state.connection.monitor_from = get_text(state.monitor_from).trim().parse().ok();
                state.connection.monitor_span = get_text(state.monitor_span).trim().parse().ok();
                if state.connection.address.is_empty() {
                    self.editor = Some(state);
                    self.message("请填写完整地址。", false);
                    return;
                }
                if state.connection.monitor_from.is_some()
                    && state.connection.monitor_span.is_none()
                {
                    state.connection.monitor_span = Some(1);
                }
                if state.connection.monitor_from.is_none() {
                    state.connection.monitor_span = None;
                }
                if self.repository.save(&state.connection).is_err() {
                    self.editor = Some(state);
                    self.message("保存连接文件失败。", false);
                    return;
                }
            } else if state.is_new {
                let _ = self.repository.delete(&state.connection);
            }
            let _ = DestroyWindow(state.window);
            EnableWindow(self.window, 1);
            let _ = SetForegroundWindow(self.window);
        }
        self.reload();
    }

    fn delete_connection(&mut self, index: usize) {
        let Some(connection) = self.connections.get(index) else {
            return;
        };
        if !self.message(
            &format!("确定删除连接“{}”吗？", connection.display_name()),
            true,
        ) {
            return;
        }
        if self.repository.delete(connection).is_ok() {
            self.reload();
        }
    }

    fn pin_connection(&mut self, index: usize) {
        if let Some(mut connection) = self.connections.get(index).cloned() {
            connection.pinned = !connection.pinned;
            if connection.save().is_ok() {
                self.reload();
            }
        }
    }

    fn message(&self, text: &str, question: bool) -> bool {
        let result = unsafe {
            MessageBoxW(
                self.window,
                wide(text).as_ptr(),
                wide("RDP Dock").as_ptr(),
                if question {
                    MB_OKCANCEL | MB_ICONINFORMATION
                } else {
                    MB_OK | MB_ICONERROR
                },
            )
        };
        result == 1
    }

    unsafe fn open_shortcut_settings(&mut self) {
        if self.shortcut_settings.is_some() || self.editor.is_some() {
            return;
        }
        // 全局热键会优先抢键，录入框就收不到按键了；先撤掉，关闭时再注册回来。
        session::unregister_connect_hotkeys(self.window);
        let mut owner_rect = RECT::default();
        let _ = GetWindowRect(self.window, &mut owner_rect);
        let window_width = 760;
        let window_height = 560;
        let x = owner_rect.left + (owner_rect.right - owner_rect.left - window_width) / 2;
        let y = (owner_rect.top + (owner_rect.bottom - owner_rect.top - window_height) / 2).max(0);
        let window = CreateWindowExW(
            WS_EX_DLGMODALFRAME | WS_EX_WINDOWEDGE,
            SHORTCUT_SETTINGS_CLASS.as_ptr(),
            wide("快捷键设置").as_ptr(),
            WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_CLIPCHILDREN,
            x,
            y,
            window_width,
            window_height,
            self.window,
            0,
            self.hinstance,
            std::ptr::null_mut(),
        );
        if window == 0 {
            self.message("无法打开快捷键设置窗口。", false);
            return;
        }
        let create = |class: &[u16], text: &str, style: u32, id: i32| {
            CreateWindowExW(
                0,
                class.as_ptr(),
                wide(text).as_ptr(),
                style,
                0,
                0,
                0,
                0,
                window,
                id as isize,
                self.hinstance,
                std::ptr::null_mut(),
            )
        };
        let values = self.settings.shortcuts;
        let title = create(
            STATIC_CLASS,
            "快捷键设置",
            WS_CHILD | WS_VISIBLE,
            ID_SHORTCUT_TITLE,
        );
        let hint = create(
            STATIC_CLASS,
            "点击任意快捷键框，再按下新的组合键；按 Esc 取消录制。",
            WS_CHILD | WS_VISIBLE,
            ID_SHORTCUT_HINT,
        );
        let _ = SendMessageW(title, WM_SETFONT, self.bold_font as usize, 1);
        let _ = SendMessageW(hint, WM_SETFONT, self.font as usize, 1);
        let _ = MoveWindow(title, 24, 16, 300, 30, 1);
        let _ = MoveWindow(hint, 24, 50, 700, 24, 1);
        for (id, text, x, width) in [
            (ID_SHORTCUT_GROUP, "连接列表", 24, 320),
            (ID_SHORTCUT_GROUP + 1, "界面与远程桌面", 420, 310),
        ] {
            let group = create(STATIC_CLASS, text, WS_CHILD | WS_VISIBLE, id);
            let _ = SendMessageW(group, WM_SETFONT, self.bold_font as usize, 1);
            let _ = MoveWindow(group, x, 84, width, 24, 1);
        }
        for index in 0..COUNT {
            let left_column = index < shortcuts::SEARCH;
            let row = if left_column {
                index
            } else {
                index - shortcuts::SEARCH
            };
            let x = if left_column { 24 } else { 420 };
            let y = if left_column {
                116 + row as i32 * 34
            } else {
                116 + row as i32 * 40
            };
            let label = create(
                STATIC_CLASS,
                shortcuts::label(index),
                WS_CHILD | WS_VISIBLE,
                ID_SHORTCUT_LABEL_FIRST + index as i32,
            );
            let _ = SendMessageW(label, WM_SETFONT, self.font as usize, 1);
            let _ = MoveWindow(label, x, y, if left_column { 142 } else { 152 }, 28, 1);
            let input = create(
                SHORTCUT_INPUT_CLASS,
                &values.get(index).display(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP,
                ID_SHORTCUT_FIRST + index as i32,
            );
            let _ = MoveWindow(
                input,
                x + if left_column { 148 } else { 156 },
                y,
                if left_column { 172 } else { 154 },
                28,
                1,
            );
        }
        for (offset, text, y) in [
            (1, "连接快捷键仅在连接管理界面生效。", 348),
            (2, "远程快捷键在窗口最小化或全屏时继续生效。", 370),
        ] {
            let note = create(
                STATIC_CLASS,
                text,
                WS_CHILD | WS_VISIBLE,
                ID_SHORTCUT_HINT + offset,
            );
            let _ = SendMessageW(note, WM_SETFONT, self.font as usize, 1);
            let _ = MoveWindow(note, 420, y, 310, 24, 1);
        }
        let error = create(STATIC_CLASS, "", WS_CHILD | WS_VISIBLE, ID_SHORTCUT_ERROR);
        let _ = SendMessageW(error, WM_SETFONT, self.font as usize, 1);
        let _ = MoveWindow(error, 226, 478, 310, 26, 1);
        let position_label = create(
            STATIC_CLASS,
            "原生连接栏位置",
            WS_CHILD | WS_VISIBLE,
            ID_SHORTCUT_HINT + 3,
        );
        let _ = SendMessageW(position_label, WM_SETFONT, self.font as usize, 1);
        let _ = MoveWindow(position_label, 420, 404, 130, 28, 1);
        for (id, text, x, selected) in [
            (
                ID_CONTROL_POSITION_TOP,
                "顶部",
                550,
                !self.settings.remote_controls_bottom,
            ),
            (
                ID_CONTROL_POSITION_BOTTOM,
                "底部",
                625,
                self.settings.remote_controls_bottom,
            ),
        ] {
            let radio = create(
                BUTTON_CLASS,
                text,
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | 0x0000_0009,
                id,
            );
            let _ = SendMessageW(radio, WM_SETFONT, self.font as usize, 1);
            let _ = MoveWindow(radio, x, 404, 70, 28, 1);
            let _ = SendMessageW(radio, BM_SETCHECK, usize::from(selected), 0);
        }
        for (id, text, x, default) in [
            (ID_SHORTCUT_SAVE, "保存", 24, true),
            (ID_SHORTCUT_CANCEL, "取消", 124, false),
            (ID_SHORTCUT_RESET, "恢复默认", 536, false),
        ] {
            let button = create(
                BUTTON_CLASS,
                text,
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | if default { BS_DEFPUSHBUTTON } else { 0 },
                id,
            );
            let _ = SendMessageW(button, WM_SETFONT, self.button_font as usize, 1);
            let _ = MoveWindow(
                button,
                x,
                472,
                if id == ID_SHORTCUT_RESET { 104 } else { 90 },
                34,
                1,
            );
        }
        self.shortcut_settings = Some(ShortcutSettingsState {
            owner: self.window,
            window,
            values,
            recording: 0,
            error,
            remote_controls_bottom: self.settings.remote_controls_bottom,
        });
        let _ = EnableWindow(self.window, 0);
        let _ = ShowWindow(window, SW_SHOW);
        let _ = UpdateWindow(window);
        let _ = SetFocus(GetDlgItem(window, ID_SHORTCUT_FIRST));
        let _ = SetForegroundWindow(window);
    }

    fn close_shortcut_settings(&mut self, save: bool) {
        let Some(state) = self.shortcut_settings.take() else {
            return;
        };
        if save
            && (self.settings.shortcuts != state.values
                || self.settings.remote_controls_bottom != state.remote_controls_bottom)
        {
            let previous_shortcuts = self.settings.shortcuts;
            let previous_position = self.settings.remote_controls_bottom;
            self.settings.shortcuts = state.values;
            self.settings.remote_controls_bottom = state.remote_controls_bottom;
            if self.settings.save(&self.base).is_err() {
                self.settings.shortcuts = previous_shortcuts;
                self.settings.remote_controls_bottom = previous_position;
                self.message("保存快捷键设置失败。", false);
                self.shortcut_settings = Some(state);
                return;
            }
            session::refresh_hotkeys(self.window, &self.settings.shortcuts);
            session::register_connect_hotkeys(self.window, &self.settings.shortcuts);
            // 「控制条位置」改了：自绘连接栏跟着换边，并回到该边的默认横向位置。
            bar::set_bottom(self.settings.remote_controls_bottom);
            if bar::is_visible(self.connection_bar) {
                if let Some(tile) = self
                    .fullscreen_single_tile()
                    .and_then(|index| self.remote_tiles.get(index))
                {
                    bar::show(
                        self.connection_bar,
                        tile.session,
                        &bar::short_label(&tile.label),
                    );
                }
            }
        }
        // 关掉设置窗口后恢复连接快捷键（哪怕没改动，前面 open 时撤掉过）。
        session::register_connect_hotkeys(self.window, &self.settings.shortcuts);
        self.sync_hotkeys();
        unsafe {
            let _ = DestroyWindow(state.window);
            let _ = EnableWindow(state.owner, 1);
            let _ = SetForegroundWindow(state.owner);
        }
    }

    fn reset_shortcuts(&mut self) {
        let Some(state) = self.shortcut_settings.as_mut() else {
            return;
        };
        state.values = ShortcutSettings::default();
        state.recording = 0;
        unsafe {
            set_text(state.error, "");
            for index in 0..COUNT {
                set_text(
                    GetDlgItem(state.window, ID_SHORTCUT_FIRST + index as i32),
                    &state.values.get(index).display(),
                );
            }
            let _ = InvalidateRect(state.window, std::ptr::null(), 1);
        }
    }

    fn begin_shortcut_recording(&mut self, id: i32) {
        let Some(state) = self.shortcut_settings.as_mut() else {
            return;
        };
        unsafe {
            if state.recording != 0 && state.recording != id {
                let previous_index = (state.recording - ID_SHORTCUT_FIRST) as usize;
                set_text(
                    GetDlgItem(state.window, state.recording),
                    &state.values.get(previous_index).display(),
                );
            }
            state.recording = id;
            set_text(GetDlgItem(state.window, id), "请按下快捷键…");
            let _ = InvalidateRect(GetDlgItem(state.window, id), std::ptr::null(), 1);
        }
    }

    fn record_shortcut(&mut self, id: i32, key: u16) {
        let Some(state) = self.shortcut_settings.as_mut() else {
            return;
        };
        if state.recording != id {
            return;
        }
        if key == 0x1b {
            state.recording = 0;
            unsafe {
                let index = (id - ID_SHORTCUT_FIRST) as usize;
                set_text(
                    GetDlgItem(state.window, id),
                    &state.values.get(index).display(),
                );
                let _ = InvalidateRect(GetDlgItem(state.window, id), std::ptr::null(), 1);
            }
            return;
        }
        let hotkey = Hotkey::pressed(key);
        if hotkey.is_modifier() {
            return;
        }
        let index = (id - ID_SHORTCUT_FIRST) as usize;
        if let Err(existing) = state.values.set(index, hotkey) {
            unsafe {
                set_text(
                    state.error,
                    &format!("此快捷键已用于“{}”。", shortcuts::label(existing)),
                );
                let _ = InvalidateRect(state.error, std::ptr::null(), 1);
            }
            return;
        }
        state.recording = 0;
        unsafe {
            set_text(state.error, "");
            set_text(GetDlgItem(state.window, id), &hotkey.display());
            let _ = InvalidateRect(GetDlgItem(state.window, id), std::ptr::null(), 1);
            let _ = InvalidateRect(state.error, std::ptr::null(), 1);
        }
    }

    fn hide_donation(&mut self) {
        self.donation_visible = false;
        unsafe {
            let _ = ShowWindow(self.footer, SW_HIDE);
            let _ = ShowWindow(self.donate_close, SW_HIDE);
        }
    }

    unsafe fn open_donation(&self) {
        let operation = wide("open");
        let url = wide(DONATE_URL);
        let result = ShellExecuteW(
            self.window,
            operation.as_ptr(),
            url.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            5,
        );
        if result <= 32 {
            self.message("无法打开捐赠页面，请稍后重试。", false);
        }
    }

    unsafe fn context_menu(&mut self, list: HWND, point: POINT) {
        if list != self.cards && list != self.cards_right {
            return;
        }
        let mut client_point = point;
        let _ = ScreenToClient(list, &mut client_point);
        let result = SendMessageW(
            list,
            LB_ITEMFROMPOINT,
            0,
            MAKELPARAM(client_point.x as i16, client_point.y as i16),
        );
        let row = (result as u32 & 0xffff) as usize;
        let count = SendMessageW(list, LB_GETCOUNT, 0, 0);
        if row >= count as usize {
            return;
        }
        let _ = SendMessageW(list, LB_SETCURSEL, row, 0);
        self.selected_card_list = list;
        let Some(index) = self.selected_card() else {
            return;
        };
        let connection = self.connections[index].clone();
        let menu = CreatePopupMenu();
        if menu == 0 {
            return;
        }
        let _ = AppendMenuW(menu, MF_STRING, 1, wide("连接").as_ptr());
        let _ = AppendMenuW(menu, MF_STRING, 8, wide("全屏").as_ptr());
        let _ = AppendMenuW(menu, MF_STRING, 2, wide("编辑").as_ptr());
        let _ = AppendMenuW(
            menu,
            MF_STRING | if connection.pinned { MF_CHECKED } else { 0 },
            3,
            wide("置顶").as_ptr(),
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        let _ = AppendMenuW(menu, MF_STRING, 4, wide("远程桌面属性").as_ptr());
        let _ = AppendMenuW(menu, MF_STRING, 5, wide("记事本打开").as_ptr());
        let _ = AppendMenuW(menu, MF_STRING, 6, wide("在文件夹中显示").as_ptr());
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        let _ = AppendMenuW(menu, MF_STRING, 7, wide("删除").as_ptr());
        let _ = SetForegroundWindow(self.window);
        let command = TrackPopupMenu(
            menu,
            TPM_RETURNCMD,
            point.x,
            point.y,
            0,
            self.window,
            std::ptr::null(),
        ) as usize;
        let _ = DestroyMenu(menu);
        match command {
            1 => {
                self.start_connection(index, false);
            }
            8 => {
                self.start_connection(index, true);
            }
            2 => self.open_editor(connection, false),
            3 => self.pin_connection(index),
            4 => {
                let _ = session::edit(&connection.path);
            }
            5 => {
                let _ = Command::new("notepad.exe").arg(&connection.path).spawn();
            }
            6 => {
                let _ = Command::new("explorer.exe")
                    .arg(format!("/select,{}", connection.path.display()))
                    .spawn();
            }
            7 => self.delete_connection(index),
            _ => {}
        }
    }

    unsafe fn remote_context_menu(&mut self, root: u64, point: POINT) {
        let Some(position) = self.remote_tiles.iter().position(|tile| tile.root == root) else {
            return;
        };
        let tile = &self.remote_tiles[position];
        let menu = CreatePopupMenu();
        if menu == 0 {
            return;
        }
        let _ = AppendMenuW(menu, MF_STRING, 1, wide("连接").as_ptr());
        let _ = AppendMenuW(menu, MF_STRING, 2, wide("全屏此画面").as_ptr());
        if tile.session != 0 {
            let _ = AppendMenuW(menu, MF_STRING, 3, wide("断开此连接").as_ptr());
        }
        let _ = SetForegroundWindow(self.window);
        let command = TrackPopupMenu(
            menu,
            TPM_RETURNCMD,
            point.x,
            point.y,
            0,
            self.window,
            std::ptr::null(),
        ) as usize;
        let _ = DestroyMenu(menu);
        match command {
            1 => {
                if tile.session != 0 {
                    let _ = SetForegroundWindow(tile.session);
                    let _ = SetFocus(tile.session);
                }
            }
            2 => {
                if root != 0 && tile.session == 0 {
                    self.pending_fullscreen.insert(root, true);
                }
                self.enter_fullscreen(Some(position));
            }
            3 => session::disconnect(root),
            _ => {}
        }
    }

    unsafe fn remote_tile_context(&mut self, host: HWND, point: POINT) {
        let Some(position) = self.focus_tile(host) else {
            return;
        };
        let root = self.remote_tiles[position].root;
        if root != 0 {
            self.remote_context_menu(root, point);
            return;
        }
        let menu = CreatePopupMenu();
        if menu == 0 {
            return;
        }
        let _ = AppendMenuW(menu, MF_STRING, 1, wide("连接").as_ptr());
        let _ = AppendMenuW(menu, MF_STRING, 2, wide("全屏此画面").as_ptr());
        let _ = SetForegroundWindow(self.window);
        let command = TrackPopupMenu(
            menu,
            TPM_RETURNCMD,
            point.x,
            point.y,
            0,
            self.window,
            std::ptr::null(),
        ) as usize;
        let _ = DestroyMenu(menu);
        if command == 1 {
            if let Some(index) = self.remote_tiles.get(position).map(|tile| tile.index) {
                let _ = self.start_connection(index, false);
            }
        } else if command == 2 {
            if let Some(index) = self.remote_tiles.get(position).map(|tile| tile.index) {
                let _ = self.start_connection(index, true);
            }
        }
    }

    unsafe fn draw_card(&mut self, draw: &DRAWITEMSTRUCT) {
        let index = draw.itemData as usize;
        let Some(connection) = self.connections.get(index) else {
            return;
        };
        let rect = draw.rcItem;
        let selected = draw.itemState & ODS_SELECTED != 0;
        let fill = CreateSolidBrush(if selected {
            COLOR_SOFT_BLUE
        } else {
            COLOR_WHITE
        });
        let border = CreateSolidBrush(if selected { COLOR_BLUE } else { COLOR_LINE });
        let previous_brush = SelectObject(draw.hDC, fill);
        let previous_pen = SelectObject(draw.hDC, border);
        let _ = RoundRect(
            draw.hDC,
            rect.left,
            rect.top,
            rect.right,
            rect.bottom,
            10,
            10,
        );
        SelectObject(draw.hDC, previous_pen);
        SelectObject(draw.hDC, previous_brush);
        let _ = DeleteObject(fill);
        let _ = DeleteObject(border);
        let thumb = RECT {
            left: rect.left + 8,
            top: rect.top + 8,
            right: rect.left + (rect.right - rect.left) * 42 / 100,
            bottom: rect.bottom - 8,
        };
        let mut image_drawn = false;
        if !connection.background.is_empty() {
            if !self.image_cache.contains_key(&connection.background) {
                self.image_cache.insert(
                    connection.background.clone(),
                    load_image(&self.base, &connection.background),
                );
            }
            if let Some(Some(image)) = self.image_cache.get(&connection.background) {
                draw_image_cover(draw.hDC, thumb, image);
                image_drawn = true;
            }
        }
        if image_drawn {
            let thumb_border = CreateSolidBrush(COLOR_LINE);
            let _ = FrameRect(draw.hDC, &thumb, thumb_border);
            let _ = DeleteObject(thumb_border);
        } else {
            let thumb_fill = CreateSolidBrush(COLOR_SOFT_BLUE);
            let _ = FillRect(draw.hDC, &thumb, thumb_fill);
            let icon = CreateSolidBrush(COLOR_WHITE);
            let screen = RECT {
                left: thumb.left + (thumb.right - thumb.left) / 4,
                top: thumb.top + (thumb.bottom - thumb.top) / 4,
                right: thumb.right - (thumb.right - thumb.left) / 4,
                bottom: thumb.bottom - (thumb.bottom - thumb.top) / 4,
            };
            let stand = RECT {
                left: thumb.left + (thumb.right - thumb.left) * 2 / 5,
                top: thumb.bottom - (thumb.bottom - thumb.top) / 5,
                right: thumb.right - (thumb.right - thumb.left) * 2 / 5,
                bottom: thumb.bottom - (thumb.bottom - thumb.top) / 5 + 3,
            };
            let base = RECT {
                left: thumb.left + (thumb.right - thumb.left) / 3,
                top: thumb.bottom - (thumb.bottom - thumb.top) / 7,
                right: thumb.right - (thumb.right - thumb.left) / 3,
                bottom: thumb.bottom - (thumb.bottom - thumb.top) / 7 + 3,
            };
            let _ = FrameRect(draw.hDC, &screen, icon);
            let _ = FillRect(draw.hDC, &stand, icon);
            let _ = FillRect(draw.hDC, &base, icon);
            let _ = DeleteObject(icon);
            let _ = DeleteObject(thumb_fill);
        }
        let text_x = thumb.right + 16;
        let text_height = rect.bottom - rect.top;
        draw_text(
            draw.hDC,
            &connection.display_name(),
            RECT {
                left: text_x,
                top: rect.top + text_height * 12 / 100,
                right: rect.right - 14,
                bottom: rect.top + text_height * 36 / 100,
            },
            self.bold_font,
            COLOR_TEXT,
        );
        draw_text(
            draw.hDC,
            &connection.address,
            RECT {
                left: text_x,
                top: rect.top + text_height * 38 / 100,
                right: rect.right - 14,
                bottom: rect.top + text_height * 56 / 100,
            },
            self.font,
            COLOR_MUTED,
        );
        draw_text(
            draw.hDC,
            &format!(
                "分组：{}",
                if connection.group.is_empty() {
                    "无分组"
                } else {
                    &connection.group
                }
            ),
            RECT {
                left: text_x,
                top: rect.top + text_height * 58 / 100,
                right: rect.right - 14,
                bottom: rect.top + text_height * 76 / 100,
            },
            self.font,
            COLOR_MUTED,
        );
        let hint = if connection.pinned {
            "★ 双击框内打开 · 右键更多"
        } else {
            "双击框内打开 · 右键更多"
        };
        draw_text(
            draw.hDC,
            hint,
            RECT {
                left: text_x,
                top: rect.top + text_height * 78 / 100,
                right: rect.right - 14,
                bottom: rect.bottom - text_height * 6 / 100,
            },
            self.font,
            COLOR_BLUE,
        );
    }

    unsafe fn draw_sidebar_item(&self, draw: &DRAWITEMSTRUCT) {
        let row = draw.itemID as usize;
        let Some(group) = self.groups.get(row) else {
            return;
        };
        let rect = draw.rcItem;
        let selected = draw.itemState & ODS_SELECTED != 0;
        let _ = FillRect(draw.hDC, &rect, self.sidebar_brush);
        let pill = RECT {
            left: rect.left + 7,
            top: rect.top + 4,
            right: rect.right - 7,
            bottom: rect.bottom - 4,
        };
        if selected {
            let fill = CreateSolidBrush(COLOR_SOFT_BLUE);
            let previous_brush = SelectObject(draw.hDC, fill);
            let previous_pen = SelectObject(draw.hDC, fill);
            let _ = RoundRect(draw.hDC, pill.left, pill.top, pill.right, pill.bottom, 8, 8);
            SelectObject(draw.hDC, previous_pen);
            SelectObject(draw.hDC, previous_brush);
            let _ = DeleteObject(fill);
        }
        let marker = CreateSolidBrush(if selected {
            COLOR_BLUE
        } else {
            rgb(164, 176, 192)
        });
        let marker_rect = RECT {
            left: rect.left + 19,
            top: rect.top + 16,
            right: rect.left + 29,
            bottom: rect.top + 26,
        };
        let previous_brush = SelectObject(draw.hDC, marker);
        let previous_pen = SelectObject(draw.hDC, marker);
        let _ = RoundRect(
            draw.hDC,
            marker_rect.left,
            marker_rect.top,
            marker_rect.right,
            marker_rect.bottom,
            3,
            3,
        );
        SelectObject(draw.hDC, previous_pen);
        SelectObject(draw.hDC, previous_brush);
        let _ = DeleteObject(marker);
        draw_text(
            draw.hDC,
            &group.label(),
            RECT {
                left: rect.left + 39,
                top: rect.top,
                right: rect.right - 10,
                bottom: rect.bottom,
            },
            self.font,
            if selected { COLOR_BLUE } else { COLOR_TEXT },
        );
    }

    unsafe fn draw_button(&self, draw: &DRAWITEMSTRUCT) {
        let id = draw.CtlID as i32;
        if id == ID_FOOTER || id == ID_DONATE_CLOSE {
            let rect = draw.rcItem;
            let pressed = draw.itemState & ODS_SELECTED != 0;
            let fill = CreateSolidBrush(if id == ID_DONATE_CLOSE {
                COLOR_BG
            } else if pressed {
                rgb(248, 244, 240)
            } else {
                COLOR_WHITE
            });
            let _ = FillRect(draw.hDC, &rect, fill);
            if id == ID_FOOTER {
                let border = CreateSolidBrush(COLOR_LINE);
                let previous_brush = SelectObject(draw.hDC, fill);
                let previous_pen = SelectObject(draw.hDC, border);
                let _ = RoundRect(
                    draw.hDC,
                    rect.left,
                    rect.top,
                    rect.right,
                    rect.bottom,
                    14,
                    14,
                );
                SelectObject(draw.hDC, previous_pen);
                SelectObject(draw.hDC, previous_brush);
                let _ = DeleteObject(border);
                draw_donation_text(
                    draw.hDC,
                    rect,
                    self.donation_heart_font,
                    self.footer_font,
                    COLOR_TEXT,
                );
            } else {
                draw_centered_text(draw.hDC, "×", rect, self.bold_font, COLOR_MUTED);
            }
            let _ = DeleteObject(fill);
            return;
        }
        let primary = id == ID_ADD;
        let active = match id {
            ID_VIEW_ONE => self.view_mode == ViewMode::One,
            ID_VIEW_FOUR => self.view_mode == ViewMode::Four,
            ID_VIEW_NINE => self.view_mode == ViewMode::Nine,
            _ => false,
        };
        let pressed = draw.itemState & ODS_SELECTED != 0;
        let disabled = draw.itemState & ODS_DISABLED != 0;
        let fill_color = if disabled {
            rgb(210, 218, 230)
        } else if primary {
            if pressed {
                COLOR_BLUE_DARK
            } else {
                COLOR_BLUE
            }
        } else if active {
            COLOR_SOFT_BLUE
        } else if pressed {
            rgb(224, 232, 244)
        } else {
            rgb(237, 241, 247)
        };
        let fill = CreateSolidBrush(fill_color);
        let border = CreateSolidBrush(if active {
            COLOR_BLUE
        } else if primary && !disabled {
            fill_color
        } else {
            COLOR_LINE
        });
        let previous_brush = SelectObject(draw.hDC, fill);
        let previous_pen = SelectObject(draw.hDC, border);
        let rect = draw.rcItem;
        let _ = RoundRect(draw.hDC, rect.left, rect.top, rect.right, rect.bottom, 8, 8);
        SelectObject(draw.hDC, previous_pen);
        SelectObject(draw.hDC, previous_brush);
        let _ = DeleteObject(fill);
        let _ = DeleteObject(border);
        let text = match id {
            ID_REMOTE_BACK => "← 返回",
            ID_REMOTE_FULLSCREEN => "全屏",
            ID_CONNECT_ALL => "全部连接",
            ID_VIEW_ONE => "▣ 1",
            ID_VIEW_FOUR => "▦ 4",
            ID_VIEW_NINE => "▤ 9",
            ID_VIEW_FULLSCREEN => "⛶ 全屏",
            _ if primary => "＋ 添加连接",
            _ => "刷新",
        };
        let mut text = wide(text);
        let previous_font = SelectObject(draw.hDC, self.button_font);
        SetTextColor(
            draw.hDC,
            if primary && !disabled {
                COLOR_WHITE
            } else if active {
                COLOR_BLUE
            } else {
                COLOR_TEXT
            },
        );
        SetBkMode(draw.hDC, TRANSPARENT);
        let mut rect = rect;
        let _ = DrawTextW(
            draw.hDC,
            text.as_mut_ptr(),
            text.len().saturating_sub(1) as i32,
            &mut rect,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(draw.hDC, previous_font);
    }

    fn save_settings(&mut self) {
        unsafe {
            let mut placement = WINDOWPLACEMENT {
                length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            if GetWindowPlacement(self.window, &mut placement) == 0 {
                return;
            }
            if IsZoomed(self.window) != 0 {
                self.settings.maximized = true;
            } else {
                self.settings.maximized = false;
                self.settings.width =
                    placement.rcNormalPosition.right - placement.rcNormalPosition.left;
                self.settings.height =
                    placement.rcNormalPosition.bottom - placement.rcNormalPosition.top;
            }
        }
        let _ = self.settings.save(&self.base);
    }
}

impl Drop for App {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.font);
            let _ = DeleteObject(self.bold_font);
            let _ = DeleteObject(self.button_font);
            let _ = DeleteObject(self.footer_font);
            let _ = DeleteObject(self.donation_heart_font);
            let _ = DeleteObject(self.background_brush);
            let _ = DeleteObject(self.white_brush);
            let _ = DeleteObject(self.sidebar_brush);
            let _ = DeleteObject(self.black_brush);
        }
    }
}

fn claim_single_instance() -> std::io::Result<Option<isize>> {
    let name = wide("Local\\RDPDock.SingleInstance");
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if handle == 0 {
        return Err(std::io::Error::last_os_error());
    }
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            let _ = CloseHandle(handle);
        }
        return Ok(None);
    }
    Ok(Some(handle))
}

pub fn run() -> std::io::Result<()> {
    let _single_instance = claim_single_instance()?;
    if _single_instance.is_none() {
        let message: Vec<u16> = "RDPDock 已经在运行，请使用已经打开的窗口。"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let title = wide("RDP Dock");
        unsafe {
            crate::win32::MessageBoxW(
                0,
                message.as_ptr(),
                title.as_ptr(),
                crate::win32::MB_ICONINFORMATION | crate::win32::MB_OK,
            );
        }
        return Ok(());
    }
    unsafe {
        let hinstance = GetModuleHandleW(std::ptr::null());
        if hinstance == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let icon = LoadIconW(hinstance, 1usize as *const u16);
        let icon = if icon != 0 {
            icon
        } else {
            LoadIconW(0, IDI_APPLICATION as *const u16)
        };
        let cursor = LoadCursorW(0, IDC_ARROW as *const u16);
        let class = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(main_wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: icon,
            hCursor: cursor,
            hbrBackground: CreateSolidBrush(COLOR_BG),
            lpszMenuName: std::ptr::null(),
            lpszClassName: MAIN_CLASS.as_ptr(),
            hIconSm: icon,
        };
        if RegisterClassExW(&class) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let class = WNDCLASSEXW {
            lpfnWndProc: Some(editor_wndproc),
            lpszClassName: EDITOR_CLASS.as_ptr(),
            ..class
        };
        if RegisterClassExW(&class) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let class = WNDCLASSEXW {
            lpfnWndProc: Some(remote_tile_wndproc),
            lpszClassName: REMOTE_TILE_CLASS.as_ptr(),
            ..class
        };
        if RegisterClassExW(&class) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let class = WNDCLASSEXW {
            lpfnWndProc: Some(shortcut_settings_wndproc),
            lpszClassName: SHORTCUT_SETTINGS_CLASS.as_ptr(),
            ..class
        };
        if RegisterClassExW(&class) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let class = WNDCLASSEXW {
            lpfnWndProc: Some(shortcut_input_wndproc),
            lpszClassName: SHORTCUT_INPUT_CLASS.as_ptr(),
            ..class
        };
        if RegisterClassExW(&class) == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let exe = std::env::current_exe()?;
        let base = exe.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
        let mut app = Box::new(App::new(hinstance, base)?);
        SetWindowLongPtrW(app.window, GWLP_USERDATA, &mut *app as *mut App as isize);
        if app.settings.maximized {
            let _ = ShowWindow(app.window, SW_MAXIMIZE);
        } else {
            let _ = ShowWindow(app.window, SW_SHOWDEFAULT);
        }
        let _ = UpdateWindow(app.window);
        let mut message = MSG::default();
        while GetMessageW(&mut message, 0, 0, 0) != 0 {
            if app.editor.is_some()
                && IsDialogMessageW(app.editor.as_ref().unwrap().window, &mut message) != 0
            {
                continue;
            }
            if app.shortcut_settings.is_some() {
                let recording_input = app.shortcut_settings.as_ref().and_then(|state| {
                    (state.recording != 0).then(|| GetDlgItem(state.window, state.recording))
                });
                let capturing = recording_input.is_some_and(|input| message.hwnd == input);
                if !capturing
                    && IsDialogMessageW(
                        app.shortcut_settings.as_ref().unwrap().window,
                        &mut message,
                    ) != 0
                {
                    continue;
                }
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        session::disconnect_all(app.window);
        Ok(())
    }
}

unsafe extern "system" fn main_wndproc(
    window: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> LRESULT {
    let app = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut App;
    if app.is_null() {
        return DefWindowProcW(window, message, wparam, lparam);
    }
    let app = &mut *app;
    match message {
        WM_SIZE => {
            if wparam == SIZE_MINIMIZED {
                // 顶层远程窗口不会随主窗口自动最小化，显式收起；
                // 它们都是 TOOLWINDOW，不占任务栏，所以任务栏只剩 RDPDock 一个按钮。
                if app.fullscreen {
                    app.restore_fullscreen_after_minimize = true;
                    app.restore_fullscreen_tile = app.fullscreen_tile;
                }
                bar::hide(app.connection_bar);
                for tile in &app.remote_tiles {
                    let _ = ShowWindow(tile.host, SW_HIDE);
                    if tile.session != 0 && GetParent(tile.session) == 0 {
                        // 顶层远程窗口不会跟着主窗口最小化，这里让它一起最小化
                        // （不要用 SW_HIDE，隐藏再显示 mstsc 画面会变黑）。
                        let _ = ShowWindow(tile.session, SW_MINIMIZE);
                    }
                }
                return 0;
            }
            if wparam == SIZE_RESTORED && app.restore_fullscreen_after_minimize {
                app.restore_fullscreen_after_minimize = false;
                let tile = app.restore_fullscreen_tile.take();
                if app.fullscreen {
                    app.session_settle_until = Instant::now() + Duration::from_secs(5);
                    for tile in &app.remote_tiles {
                        if tile.session != 0 {
                            let _ = ShowWindow(tile.session, SW_RESTORE);
                            let _ = ShowWindow(tile.session, SW_SHOW);
                        }
                    }
                    app.layout_remote();
                    let target = tile
                        .or_else(|| {
                            app.remote_tiles
                                .iter()
                                .position(|tile| tile.session == app.active_session)
                        })
                        .and_then(|index| app.remote_tiles.get(index))
                        .map(|tile| tile.session)
                        .unwrap_or(0);
                    if target != 0 {
                        session::activate_remote_window(target);
                    }
                    if let Some(tile) = app
                        .fullscreen_single_tile()
                        .or(tile)
                        .and_then(|index| app.remote_tiles.get(index))
                    {
                        app.bar_expected = app.fullscreen_single_tile().is_some();
                        bar::show(
                            app.connection_bar,
                            tile.session,
                            &bar::short_label(&tile.label),
                        );
                    }
                    // 网格全屏要让出桌面（主窗口隐藏）；单画面全屏压到最底层，
                    // 远程画面（TOPMOST）盖住它，任务栏按钮还能点回来。
                    app.apply_fullscreen_backdrop();
                } else {
                    app.enter_fullscreen(tile);
                }
                return 0;
            }
            app.layout();
            return 0;
        }
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let dc = BeginPaint(window, &mut paint);
            let mut rect = RECT::default();
            GetClientRect(window, &mut rect);
            let client = RECT {
                left: 0,
                top: 0,
                right: rect.right - rect.left,
                bottom: rect.bottom - rect.top,
            };
            if app.fullscreen && (!app.remote_tiles.is_empty() || !app.connecting_roots.is_empty())
            {
                let _ = FillRect(dc, &client, app.black_brush);
                let _ = EndPaint(window, &paint);
                return 0;
            }
            let _ = FillRect(dc, &client, app.background_brush);
            let _ = FillRect(
                dc,
                &RECT {
                    left: 0,
                    top: 0,
                    right: 120,
                    bottom: client.bottom,
                },
                app.sidebar_brush,
            );
            let line = CreateSolidBrush(COLOR_LINE);
            let _ = FillRect(
                dc,
                &RECT {
                    left: 120,
                    top: 53,
                    right: client.right,
                    bottom: 54,
                },
                line,
            );
            let _ = FillRect(
                dc,
                &RECT {
                    left: 120,
                    top: 54,
                    right: 121,
                    bottom: client.bottom,
                },
                line,
            );
            let _ = FillRect(
                dc,
                &RECT {
                    left: 128,
                    top: client.bottom - 42,
                    right: client.right - 12,
                    bottom: client.bottom - 41,
                },
                line,
            );
            let _ = DeleteObject(line);
            let _ = EndPaint(window, &paint);
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_GETMINMAXINFO => {
            let info = &mut *(lparam as *mut MINMAXINFO);
            info.ptMinTrackSize.x = 800;
            info.ptMinTrackSize.y = 520;
            return 0;
        }
        WM_COMMAND => {
            let id = (wparam & 0xffff) as i32;
            let notification = ((wparam >> 16) & 0xffff) as u32;
            let _control = lparam as isize;
            match id {
                ID_REMOTE_BACK => {
                    for tile in app.remote_tiles.clone() {
                        if tile.root != 0 {
                            session::disconnect(tile.root);
                        }
                    }
                    app.connecting_roots.clear();
                    app.return_to_manager();
                }
                ID_REMOTE_FULLSCREEN => app.enter_fullscreen(None),
                ID_CONNECT_ALL => app.connect_visible(),
                ID_VIEW_ONE | ID_VIEW_FOUR | ID_VIEW_NINE => {
                    app.view_mode = match id {
                        ID_VIEW_ONE => ViewMode::One,
                        ID_VIEW_FOUR => ViewMode::Four,
                        _ => ViewMode::Nine,
                    };
                    app.layout();
                    // 全屏时切换视图：单画面要重新亮出连接栏，4/9 网格要收起。
                    if app.fullscreen {
                        if let Some(tile) = app
                            .fullscreen_single_tile()
                            .and_then(|index| app.remote_tiles.get(index))
                        {
                            app.bar_expected = true;
                            bar::show(
                                app.connection_bar,
                                tile.session,
                                &bar::short_label(&tile.label),
                            );
                        } else {
                            app.bar_expected = false;
                            trace_ui("bar hide view:grid");
                            bar::hide(app.connection_bar);
                        }
                        // 1↔4↔9 之间切：主窗口该藏就藏、该压底就压底。
                        // 否则"先进全屏再切 4 屏"会留下主窗口挡住本该露桌面的格子。
                        app.apply_fullscreen_backdrop();
                    }
                }
                ID_VIEW_FULLSCREEN => app.enter_fullscreen(None),
                ID_ADD => {
                    match app.repository.create(
                        app.groups
                            .get(app.selected)
                            .and_then(|group| {
                                if let GroupFilter::Custom(name) = group {
                                    Some(name.clone())
                                } else {
                                    None
                                }
                            })
                            .unwrap_or_default(),
                    ) {
                        Ok(connection) => app.open_editor(connection, true),
                        Err(_) => {
                            app.message("创建连接文件失败。", false);
                        }
                    }
                }
                ID_REFRESH => app.reload(),
                ID_SETTINGS => app.open_shortcut_settings(),
                ID_FOOTER => app.open_donation(),
                ID_DONATE_CLOSE => app.hide_donation(),
                ID_SEARCH if notification == EN_CHANGE => app.filter_connections(),
                ID_CARDS | ID_CARDS_RIGHT if notification == LBN_SELCHANGE => {
                    app.selected_card_list = _control;
                }
                ID_SIDEBAR if notification == LBN_SELCHANGE => {
                    let row = SendMessageW(app.sidebar, LB_GETCURSEL, 0, 0) as usize;
                    if row < app.groups.len() {
                        app.selected = row;
                        app.filter_connections();
                    }
                }
                ID_CARDS | ID_CARDS_RIGHT if notification == LBN_DBLCLK => {
                    app.selected_card_list = _control;
                    if let Some(index) = app.selected_card() {
                        app.connect_index(index);
                    }
                }
                _ => {}
            }
            return 0;
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let hotkey = Hotkey::pressed(wparam as u16);
            if hotkey == app.settings.shortcuts.get(shortcuts::SEARCH) {
                let _ = SetFocus(app.search);
                let _ = SendMessageW(app.search, EM_SETSEL, 0, -1);
            } else if hotkey == app.settings.shortcuts.get(shortcuts::REFRESH) {
                app.reload();
            } else if app.active_session == 0 {
                for index in 0..shortcuts::SEARCH {
                    if hotkey == app.settings.shortcuts.get(index) {
                        if let Some(&connection) = app.visible.get(index) {
                            app.start_connection(connection, false);
                        }
                        break;
                    }
                }
            }
            return 0;
        }
        WM_CONTEXTMENU => {
            let point = POINT {
                x: (lparam & 0xffff) as i16 as i32,
                y: ((lparam >> 16) & 0xffff) as i16 as i32,
            };
            app.context_menu(wparam as isize, point);
            return 0;
        }
        WM_DRAWITEM => {
            let draw = &*(lparam as *const DRAWITEMSTRUCT);
            match (draw.CtlType, draw.CtlID as i32) {
                (ODT_LISTBOX, ID_CARDS | ID_CARDS_RIGHT) => {
                    app.draw_card(draw);
                    return 1;
                }
                (ODT_LISTBOX, ID_SIDEBAR) => {
                    app.draw_sidebar_item(draw);
                    return 1;
                }
                (
                    ODT_BUTTON,
                    ID_ADD | ID_REFRESH | ID_CONNECT_ALL | ID_REMOTE_BACK | ID_REMOTE_FULLSCREEN
                    | ID_VIEW_ONE | ID_VIEW_FOUR | ID_VIEW_NINE | ID_VIEW_FULLSCREEN | ID_FOOTER
                    | ID_DONATE_CLOSE,
                ) => {
                    app.draw_button(draw);
                    return 1;
                }
                _ => {}
            }
        }
        WM_CTLCOLORLISTBOX => {
            let control = lparam as isize;
            if control == app.sidebar {
                return app.sidebar_brush as isize;
            }
            return app.background_brush as isize;
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            let control = lparam as isize;
            SetBkMode(wparam as isize, TRANSPARENT);
            if control == app.title {
                SetTextColor(wparam as isize, COLOR_BLUE);
            } else if control == app.count || control == app.section_hint {
                SetTextColor(wparam as isize, COLOR_MUTED);
            } else {
                SetTextColor(wparam as isize, COLOR_TEXT);
            }
            if control == app.sidebar {
                return app.sidebar_brush as isize;
            }
            if control == app.remote_host {
                return app.black_brush as isize;
            }
            return app.background_brush as isize;
        }
        WM_CTLCOLOREDIT => {
            SetBkMode(wparam as isize, TRANSPARENT);
            return app.white_brush as isize;
        }
        WM_POWERBROADCAST => {
            let event = wparam as u32;
            if matches!(
                event,
                PBT_APMSUSPEND | PBT_APMRESUMESUSPEND | PBT_APMRESUMEAUTOMATIC
            ) {
                if event != PBT_APMSUSPEND {
                    session::refresh_hotkeys(window, &app.settings.shortcuts);
                }
            }
            return 0;
        }
        WM_TIMER => {
            // 单画面全屏禁用全部热键；窗口模式（含 4/9 屏）才启用。
            app.sync_hotkeys();
            // 连接栏被「收起」后不用键盘：鼠标移到屏幕底边即可唤回；不注入任何按键。
            if app.fullscreen
                && app.fullscreen_single_tile().is_some()
                && !app.bar_expected
            {
                let mut cursor = POINT::default();
                if GetCursorPos(&mut cursor) != 0
                    && cursor.y >= GetSystemMetrics(SM_CYSCREEN) - 2
                {
                    if let Some(tile) = app
                        .fullscreen_single_tile()
                        .and_then(|index| app.remote_tiles.get(index))
                    {
                        trace_ui("bar restore by mouse");
                        bar::show(
                            app.connection_bar,
                            tile.session,
                            &bar::short_label(&tile.label),
                        );
                        app.bar_expected = true;
                    }
                }
            }
            if app.fullscreen && IsIconic(app.window) == 0 {
                // 自绘连接栏兜底：单画面全屏时如果它被系统/别的置顶窗口藏起来或压住，
                // 250ms 内一定重新显示并压回置顶带最前。用户主动点了「收起」时
                // bar_expected 是 false，不会被这条逻辑强行弹出来（Ctrl+Num4 可再叫回）。
                if app.bar_expected {
                    if let Some(tile) = app
                        .fullscreen_single_tile()
                        .and_then(|index| app.remote_tiles.get(index))
                    {
                        if bar::is_visible(app.connection_bar) {
                            bar::raise(app.connection_bar);
                        } else {
                            trace_ui("bar restore by timer");
                            bar::show(
                                app.connection_bar,
                                tile.session,
                                &bar::short_label(&tile.label),
                            );
                        }
                    }
                }
            }
            if app.fullscreen
                && IsIconic(app.window) == 0
                && !app.remote_tiles.is_empty()
                && Instant::now() < app.session_settle_until
            {
                if app.fullscreen {
                    app.layout_remote();
                } else {
                    app.layout_card_previews();
                }
            }
            return 0;
        }
        session::WM_REGISTER_HOTKEYS => {
            session::register_hotkeys(app.window, wparam, lparam, &app.settings.shortcuts);
            return 0;
        }
        session::WM_UNREGISTER_HOTKEYS => {
            session::unregister_hotkeys(app.window);
            return 0;
        }
        session::WM_SESSION_ATTACHED => {
            app.attach_remote(wparam, lparam as isize);
            return 0;
        }
        session::WM_SESSION_DETACHED => {
            app.detach_remote(wparam);
            return 0;
        }
        session::WM_SESSION_ACTION => {
            app.handle_session_action(wparam);
            return 0;
        }
        session::WM_OPEN_SHORTCUT_SETTINGS => {
            // 从全屏远程回到管理界面并打开快捷键设置（右键连接栏触发）。
            if app.fullscreen {
                app.exit_fullscreen();
            }
            let _ = ShowWindow(window, SW_RESTORE);
            let _ = SetForegroundWindow(window);
            app.open_shortcut_settings();
            return 0;
        }
        WM_REMOTE_CONTEXT => {
            app.remote_context_menu(
                wparam as u64,
                POINT {
                    x: (lparam & 0xffff) as i16 as i32,
                    y: ((lparam >> 16) & 0xffff) as i16 as i32,
                },
            );
            return 0;
        }
        WM_HOTKEY => {
            trace_ui(&format!("WM_HOTKEY id={wparam}"));
            // 双保险：单画面全屏时即使有迟到的 WM_HOTKEY 也不执行任何动作。
            if session::hotkeys_suspended() {
                return 0;
            }
            if let Some(index) = session::connect_index_from_hotkey(wparam) {
                app.open_connection(index);
                return 0;
            }
            let action = session::hotkey_action(wparam);
            if action != 0 {
                session::handle_action(app.window, action);
            }
            return 0;
        }
        WM_CLOSE => {
            if app.fullscreen {
                app.exit_fullscreen();
            }
            session::disconnect_all(window);
            app.save_settings();
            let _ = DestroyWindow(window);
            return 0;
        }
        WM_DESTROY => {
            session::disconnect_all(app.window);
            session::shutdown_hotkeys(app.window);
            PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(window, message, wparam, lparam)
}

unsafe extern "system" fn remote_tile_wndproc(
    window: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> LRESULT {
    let app = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut App;
    if !app.is_null() {
        let app = &mut *app;
        match message {
            WM_LBUTTONDBLCLK => {
                if let Some(position) = app.remote_tiles.iter().position(|tile| tile.host == window)
                {
                    app.enter_fullscreen(Some(position));
                }
                return 0;
            }
            WM_RBUTTONUP => {
                let mut point = POINT { x: 0, y: 0 };
                GetCursorPos(&mut point);
                app.remote_tile_context(window, point);
                return 0;
            }
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                let dc = BeginPaint(window, &mut paint);
                let mut rect = RECT::default();
                GetClientRect(window, &mut rect);
                let _ = FillRect(dc, &rect, app.black_brush);
                if let Some(tile) = app.remote_tiles.iter().find(|tile| tile.host == window) {
                    if tile.session == 0 {
                        let label = app
                            .connections
                            .get(tile.index)
                            .map(|c| c.display_name())
                            .unwrap_or("正在连接…");
                        draw_text(
                            dc,
                            &format!("{label}\n正在连接…"),
                            rect,
                            app.font,
                            rgb(190, 200, 214),
                        );
                    }
                }
                let _ = EndPaint(window, &paint);
                return 0;
            }
            _ => {}
        }
    }
    DefWindowProcW(window, message, wparam, lparam)
}

unsafe extern "system" fn remote_session_wndproc(
    window: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> LRESULT {
    let app = GetPropW(window, RDPDOCK_APP_PROPERTY.as_ptr()) as *mut App;
    if !app.is_null() {
        let app = &mut *app;
        if message == WM_RBUTTONUP {
            if let Some(tile) = app.remote_tiles.iter().find(|tile| tile.session == window) {
                let root = tile.root;
                let mut point = POINT { x: 0, y: 0 };
                GetCursorPos(&mut point);
                app.remote_context_menu(root, point);
                return 0;
            }
        }
        if let Some(tile) = app.remote_tiles.iter().find(|tile| tile.session == window) {
            if tile.previous_proc != 0 {
                return CallWindowProcW(tile.previous_proc, window, message, wparam, lparam);
            }
        }
    }
    DefWindowProcW(window, message, wparam, lparam)
}

unsafe extern "system" fn shortcut_settings_wndproc(
    window: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> LRESULT {
    let owner = GetWindow(window, GW_OWNER);
    let app = GetWindowLongPtrW(owner, GWLP_USERDATA) as *mut App;
    if app.is_null() {
        return DefWindowProcW(window, message, wparam, lparam);
    }
    let app = &mut *app;
    match message {
        WM_COMMAND => {
            let id = (wparam & 0xffff) as i32;
            match id {
                ID_SHORTCUT_SAVE => app.close_shortcut_settings(true),
                ID_SHORTCUT_CANCEL => app.close_shortcut_settings(false),
                ID_SHORTCUT_RESET => app.reset_shortcuts(),
                ID_CONTROL_POSITION_TOP | ID_CONTROL_POSITION_BOTTOM => {
                    if let Some(state) = app.shortcut_settings.as_mut() {
                        state.remote_controls_bottom = id == ID_CONTROL_POSITION_BOTTOM;
                    }
                }
                _ => {}
            }
            return 0;
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            SetBkMode(wparam as isize, TRANSPARENT);
            if lparam as isize
                == app
                    .shortcut_settings
                    .as_ref()
                    .map(|state| state.error)
                    .unwrap_or(0)
            {
                SetTextColor(wparam as isize, rgb(190, 45, 45));
            }
            return app.background_brush as isize;
        }
        WM_KEYDOWN if wparam == 0x1b => {
            app.close_shortcut_settings(false);
            return 0;
        }
        WM_CLOSE => {
            app.close_shortcut_settings(false);
            return 0;
        }
        WM_DESTROY => {
            let _ = EnableWindow(owner, 1);
            let _ = SetForegroundWindow(owner);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(window, message, wparam, lparam)
}

unsafe extern "system" fn shortcut_input_wndproc(
    window: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> LRESULT {
    let settings = GetParent(window);
    let owner = GetWindow(settings, GW_OWNER);
    let app = GetWindowLongPtrW(owner, GWLP_USERDATA) as *mut App;
    if app.is_null() {
        return DefWindowProcW(window, message, wparam, lparam);
    }
    let app = &mut *app;
    let id = GetDlgCtrlID(window);
    match message {
        WM_LBUTTONDOWN => {
            let _ = SetFocus(window);
            app.begin_shortcut_recording(id);
            return 0;
        }
        WM_SETFOCUS => {
            app.begin_shortcut_recording(id);
            return 0;
        }
        WM_KILLFOCUS => {
            if let Some(state) = app.shortcut_settings.as_mut() {
                if state.recording == id {
                    state.recording = 0;
                    let index = (id - ID_SHORTCUT_FIRST) as usize;
                    set_text(window, &state.values.get(index).display());
                    let _ = InvalidateRect(window, std::ptr::null(), 1);
                }
            }
            return 0;
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            app.record_shortcut(id, wparam as u16);
            return 0;
        }
        WM_CHAR => return 0,
        WM_GETDLGCODE => return (DLGC_WANTARROWS | DLGC_WANTCHARS | DLGC_WANTTAB) as isize,
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let dc = BeginPaint(window, &mut paint);
            let mut rect = RECT::default();
            GetClientRect(window, &mut rect);
            let _ = FillRect(dc, &rect, app.white_brush);
            let recording = app
                .shortcut_settings
                .as_ref()
                .is_some_and(|state| state.recording == id);
            let border = CreateSolidBrush(if recording { COLOR_BLUE } else { COLOR_LINE });
            let _ = FrameRect(dc, &rect, border);
            let _ = DeleteObject(border);
            draw_text(
                dc,
                &get_text(window),
                RECT {
                    left: rect.left + 10,
                    top: rect.top,
                    right: rect.right - 8,
                    bottom: rect.bottom,
                },
                app.font,
                if recording { COLOR_BLUE } else { COLOR_TEXT },
            );
            let _ = EndPaint(window, &mut paint);
            return 0;
        }
        WM_ERASEBKGND => return 1,
        _ => {}
    }
    DefWindowProcW(window, message, wparam, lparam)
}

unsafe extern "system" fn editor_wndproc(
    window: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> LRESULT {
    let owner = GetWindow(window, GW_OWNER);
    let app = GetWindowLongPtrW(owner, GWLP_USERDATA) as *mut App;
    if app.is_null() {
        return DefWindowProcW(window, message, wparam, lparam);
    }
    let app = &mut *app;
    match message {
        WM_COMMAND => {
            let id = (wparam & 0xffff) as i32;
            match id {
                ID_SAVE => app.close_editor(true),
                ID_CANCEL => app.close_editor(false),
                ID_DELETE => {
                    if let Some(state) = &app.editor {
                        if app.message(
                            &format!("确定删除连接“{}”吗？", state.connection.display_name()),
                            true,
                        ) {
                            let _ = app.repository.delete(&state.connection);
                            app.close_editor(false);
                        }
                    }
                }
                ID_ADVANCED => {
                    if let Some(state) = &app.editor {
                        let _ = session::edit(&state.connection.path);
                    }
                }
                _ => {}
            }
            return 0;
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            SetBkMode(wparam as isize, TRANSPARENT);
            return app.background_brush as isize;
        }
        WM_CTLCOLOREDIT => {
            SetBkMode(wparam as isize, TRANSPARENT);
            return app.white_brush as isize;
        }
        WM_CLOSE => {
            app.close_editor(false);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(window, message, wparam, lparam)
}

unsafe fn layout_editor(state: &EditorState) {
    let fields = [
        (state.name, 60),
        (state.address, 106),
        (state.group, 152),
        (state.background, 198),
        (state.monitor_from, 244),
        (state.monitor_span, 290),
    ];
    for (id, y) in [
        (210, 60),
        (211, 106),
        (212, 152),
        (213, 198),
        (214, 244),
        (215, 290),
    ] {
        let label = GetDlgItem(state.window, id);
        let _ = MoveWindow(label, 20, y, 94, 29, 1);
    }
    for (control, y) in fields {
        let _ = MoveWindow(control, 122, y, 344, 29, 1);
    }
    let _ = MoveWindow(state.pinned, 122, 338, 150, 28, 1);
    for (control, x) in [
        (state_handle(state, ID_SAVE), 20),
        (state_handle(state, ID_CANCEL), 104),
        (state_handle(state, ID_DELETE), 188),
        (state_handle(state, ID_ADVANCED), 272),
    ] {
        let _ = MoveWindow(
            control,
            x,
            404,
            if control == state_handle(state, ID_ADVANCED) {
                190
            } else {
                76
            },
            34,
            1,
        );
    }
}

unsafe fn state_handle(state: &EditorState, id: i32) -> HWND {
    GetDlgItem(state.window, id)
}

unsafe fn make_font(height: i32, weight: i32) -> std::io::Result<HFONT> {
    let mut font = LOGFONTW {
        lfHeight: -height,
        lfWeight: weight,
        ..Default::default()
    };
    let name = wide("Microsoft YaHei UI");
    font.lfFaceName[..name.len() - 1].copy_from_slice(&name[..name.len() - 1]);
    let handle = CreateFontIndirectW(&font);
    if handle == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(handle)
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe fn get_text(window: HWND) -> String {
    let length = GetWindowTextLengthW(window).max(0) as usize;
    let mut buffer = vec![0u16; length + 1];
    let copied = GetWindowTextW(window, buffer.as_mut_ptr(), buffer.len() as i32).max(0) as usize;
    String::from_utf16_lossy(&buffer[..copied])
}

unsafe fn set_text(window: HWND, text: &str) {
    let _ = SetWindowTextW(window, wide(text).as_ptr());
}

unsafe fn draw_text(dc: HDC, text: &str, rect: RECT, font: HFONT, color: COLORREF) {
    let previous = SelectObject(dc, font);
    let mut text = wide(text);
    SetTextColor(dc, color);
    SetBkMode(dc, TRANSPARENT);
    let count = text.len().saturating_sub(1) as i32;
    let mut rect = rect;
    let _ = DrawTextW(
        dc,
        text.as_mut_ptr(),
        count,
        &mut rect,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
    );
    SelectObject(dc, previous);
}

unsafe fn draw_centered_text(dc: HDC, text: &str, rect: RECT, font: HFONT, color: COLORREF) {
    let previous = SelectObject(dc, font);
    let mut text = wide(text);
    SetTextColor(dc, color);
    SetBkMode(dc, TRANSPARENT);
    let count = text.len().saturating_sub(1) as i32;
    let mut rect = rect;
    let _ = DrawTextW(
        dc,
        text.as_mut_ptr(),
        count,
        &mut rect,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
    SelectObject(dc, previous);
}

unsafe fn draw_donation_text(
    dc: HDC,
    rect: RECT,
    heart_font: HFONT,
    text_font: HFONT,
    color: COLORREF,
) {
    let previous = SelectObject(dc, heart_font);
    SetBkMode(dc, TRANSPARENT);

    let mut heart = wide("♡");
    let mut label = wide("请作者喝咖啡");
    let mut heart_rect = rect;
    let mut label_rect = rect;
    let _ = DrawTextW(
        dc,
        heart.as_mut_ptr(),
        heart.len().saturating_sub(1) as i32,
        &mut heart_rect,
        DT_CALCRECT | DT_SINGLELINE,
    );
    SelectObject(dc, text_font);
    let _ = DrawTextW(
        dc,
        label.as_mut_ptr(),
        label.len().saturating_sub(1) as i32,
        &mut label_rect,
        DT_CALCRECT | DT_SINGLELINE,
    );

    let heart_width = heart_rect.right - heart_rect.left;
    let label_width = label_rect.right - label_rect.left;
    let gap = 7;
    let left = rect.left + (rect.right - rect.left - heart_width - gap - label_width) / 2;
    heart_rect = RECT {
        left,
        top: rect.top,
        right: left + heart_width,
        bottom: rect.bottom,
    };
    label_rect = RECT {
        left: left + heart_width + gap,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    };

    SelectObject(dc, heart_font);
    SetTextColor(dc, rgb(226, 55, 65));
    let _ = DrawTextW(
        dc,
        heart.as_mut_ptr(),
        heart.len().saturating_sub(1) as i32,
        &mut heart_rect,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
    SelectObject(dc, text_font);
    SetTextColor(dc, color);
    let _ = DrawTextW(
        dc,
        label.as_mut_ptr(),
        label.len().saturating_sub(1) as i32,
        &mut label_rect,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );
    SelectObject(dc, previous);
}

fn load_image(base: &std::path::Path, name: &str) -> Option<RgbaImage> {
    let file_name = std::path::Path::new(name).file_name()?.to_str()?;
    let external = base.join("Images").join(file_name);
    std::fs::read(external)
        .ok()
        .and_then(|bytes| image::load_from_memory(&bytes).ok())
        .map(|image| image.to_rgba8())
}

fn draw_image_cover(dc: HDC, target: RECT, image: &RgbaImage) {
    unsafe {
        let target_width = target.right - target.left;
        let target_height = target.bottom - target.top;
        let source_width = image.width() as f32;
        let source_height = image.height() as f32;
        let scale = (target_width as f32 / source_width).max(target_height as f32 / source_height);
        let crop_width = (target_width as f32 / scale).round() as u32;
        let crop_height = (target_height as f32 / scale).round() as u32;
        let source_x = image.width().saturating_sub(crop_width) / 2;
        let source_y = image.height().saturating_sub(crop_height) / 2;
        let info = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: crop_width as i32,
            biHeight: -(crop_height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        };
        let bitmap_info = BITMAPINFO {
            bmiHeader: info,
            ..Default::default()
        };
        let _ = StretchDIBits(
            dc,
            target.left,
            target.top,
            target_width,
            target_height,
            source_x as i32,
            source_y as i32,
            crop_width as i32,
            crop_height as i32,
            image.as_raw().as_ptr() as *const c_void,
            &bitmap_info,
            SRCCOPY,
            0,
        );
    }
}
