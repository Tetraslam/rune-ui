//! Clean 24×24 geometric stroke icons for desktop shells, navigation, toolbars, and workspaces.
//!
//! Every icon uses `currentColor` on a `24` viewBox so it scales and tints cleanly with [`rune::icon`].

use rune::Icon;

macro_rules! stroke_icon {
    ($name:ident, $id:literal, $body:literal) => {
        pub static $name: Icon = Icon { name: $id, view: 24.0, body: $body };
    };
}

stroke_icon!(
    LAYOUT_LEFT,
    "ui-layout-left",
    r#"<rect x="3" y="4" width="18" height="16" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M9 4v16" fill="none" stroke="currentColor" stroke-width="1.75"/>"#
);
stroke_icon!(
    LAYOUT_RIGHT,
    "ui-layout-right",
    r#"<rect x="3" y="4" width="18" height="16" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M15 4v16" fill="none" stroke="currentColor" stroke-width="1.75"/>"#
);
stroke_icon!(
    SETTINGS,
    "ui-settings",
    r#"<circle cx="12" cy="12" r="3.2" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M12 2.8v2.2M12 19v2.2M4.9 4.9l1.6 1.6M17.5 17.5l1.6 1.6M2.8 12H5M19 12h2.2M4.9 19.1l1.6-1.6M17.5 6.5l1.6-1.6" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
stroke_icon!(
    PALETTE,
    "ui-palette",
    r#"<path d="M12 3a9 9 0 0 0 0 18h1.4a2.2 2.2 0 0 0 1.6-3.7 2.2 2.2 0 0 1 1.6-3.7H18a3 3 0 0 0 3-3A7.6 7.6 0 0 0 12 3Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/><circle cx="7.5" cy="10.5" r="1" fill="currentColor"/><circle cx="10.5" cy="7.5" r="1" fill="currentColor"/><circle cx="14.5" cy="7.5" r="1" fill="currentColor"/>"#
);
stroke_icon!(
    SLIDERS,
    "ui-sliders",
    r#"<path d="M4 7h10M18 7h2M4 17h4M12 17h8M4 12h6M14 12h6" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><circle cx="16" cy="7" r="2" fill="none" stroke="currentColor" stroke-width="1.75"/><circle cx="12" cy="12" r="2" fill="none" stroke="currentColor" stroke-width="1.75"/><circle cx="10" cy="17" r="2" fill="none" stroke="currentColor" stroke-width="1.75"/>"#
);
stroke_icon!(
    INBOX,
    "ui-inbox",
    r#"<path d="M4 13V6.5A2.5 2.5 0 0 1 6.5 4h11A2.5 2.5 0 0 1 20 6.5V13m-16 0v4.5A2.5 2.5 0 0 0 6.5 20h11a2.5 2.5 0 0 0 2.5-2.5V13m-16 0h4.5l1.5 2.5h4l1.5-2.5H20" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>"#
);
stroke_icon!(
    MAIL,
    "ui-mail",
    r#"<rect x="3" y="5" width="18" height="14" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="m4 7 8 6 8-6" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    SEND,
    "ui-send",
    r#"<path d="M21 3 10 14M21 3l-6.5 18-3.5-7.5L3.5 10 21 3Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>"#
);
stroke_icon!(
    ARCHIVE,
    "ui-archive",
    r#"<rect x="3" y="4" width="18" height="4.5" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M5 8.5V18a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8.5M10 13h4" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
stroke_icon!(
    TRASH,
    "ui-trash",
    r#"<path d="M4 7h16M9.5 4h5M7 7l.8 12a2 2 0 0 0 2 1.8h4.4a2 2 0 0 0 2-1.8L17 7M10 11v6M14 11v6" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    STAR,
    "ui-star",
    r#"<path d="m12 3.2 2.7 5.5 6.1.9-4.4 4.3 1 6.1-5.4-2.9-5.4 2.9 1-6.1-4.4-4.3 6.1-.9L12 3.2Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>"#
);
stroke_icon!(
    SEARCH,
    "ui-search",
    r#"<circle cx="11" cy="11" r="6.5" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="m16 16 4.5 4.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
stroke_icon!(
    FILTER,
    "ui-filter",
    r#"<path d="M4 6h16M7 12h10M10 18h4" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
stroke_icon!(
    SHIELD,
    "ui-shield",
    r#"<path d="M12 3 5 6v5.5c0 4.6 3 8.2 7 9.5 4-1.3 7-4.9 7-9.5V6l-7-3Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>"#
);
stroke_icon!(
    INFO,
    "ui-info",
    r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M12 11v5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/><circle cx="12" cy="7.8" r="1" fill="currentColor"/>"#
);
stroke_icon!(
    KEYBOARD,
    "ui-keyboard",
    r#"<rect x="2.5" y="5.5" width="19" height="13" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M6.5 10h1M10 10h1M13.5 10h1M17 10h.5M7 14h10" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
stroke_icon!(
    GLOBE,
    "ui-globe",
    r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M3.5 9h17M3.5 15h17M12 3a13 13 0 0 1 0 18M12 3a13 13 0 0 0 0 18" fill="none" stroke="currentColor" stroke-width="1.5"/>"#
);
stroke_icon!(
    FOLDER,
    "ui-folder",
    r#"<path d="M3 7.5A2.5 2.5 0 0 1 5.5 5H9l2 2.5h7.5A2.5 2.5 0 0 1 21 10v7.5A2.5 2.5 0 0 1 18.5 20h-13A2.5 2.5 0 0 1 3 17.5v-10Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>"#
);
stroke_icon!(
    FILE,
    "ui-file",
    r#"<path d="M6 3.5h8l4 4v13a1.5 1.5 0 0 1-1.5 1.5h-10A1.5 1.5 0 0 1 5 20.5v-15A2 2 0 0 1 6 3.5Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/><path d="M14 3.5v4h4" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>"#
);
stroke_icon!(
    PAPERCLIP,
    "ui-paperclip",
    r#"<path d="m17.5 11.5-6.8 6.8a4 4 0 0 1-5.6-5.6l7.5-7.5a2.6 2.6 0 0 1 3.7 3.7l-7.5 7.5a1.2 1.2 0 0 1-1.7-1.7l6.4-6.4" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
stroke_icon!(
    PLUS,
    "ui-plus",
    r#"<path d="M12 5v14M5 12h14" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#
);
stroke_icon!(
    CLOSE,
    "ui-close",
    r#"<path d="m6 6 12 12M18 6 6 18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#
);
stroke_icon!(
    CHECK,
    "ui-check",
    r#"<path d="m5 12.5 4.5 4.5L19 7.5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    MORE,
    "ui-more",
    r#"<circle cx="6" cy="12" r="1.5" fill="currentColor"/><circle cx="12" cy="12" r="1.5" fill="currentColor"/><circle cx="18" cy="12" r="1.5" fill="currentColor"/>"#
);
stroke_icon!(
    SUN,
    "ui-sun",
    r#"<circle cx="12" cy="12" r="4" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M12 2.5v2M12 19.5v2M4.5 12h-2M21.5 12h-2M6.3 6.3 4.9 4.9M19.1 19.1l-1.4-1.4M17.7 6.3l1.4-1.4M4.9 19.1l1.4-1.4" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
stroke_icon!(
    MOON,
    "ui-moon",
    r#"<path d="M20 14.5A8 8 0 0 1 9.5 4a8 8 0 1 0 10.5 10.5Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/>"#
);
stroke_icon!(
    BELL,
    "ui-bell",
    r#"<path d="M6.5 16.5h11l-1.5-2.5V10a4 4 0 0 0-8 0v4l-1.5 2.5ZM10 19a2 2 0 0 0 4 0" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    CLOCK,
    "ui-clock",
    r#"<circle cx="12" cy="12" r="8.5" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M12 7.5V12l3 2" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    LOCK,
    "ui-lock",
    r#"<rect x="5" y="10.5" width="14" height="10" rx="2" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M8 10.5V7.5a4 4 0 0 1 8 0v3" fill="none" stroke="currentColor" stroke-width="1.75"/>"#
);
stroke_icon!(
    REFRESH,
    "ui-refresh",
    r#"<path d="M20 11a8 8 0 0 0-14.2-4.8M4 4.5v3.8h3.8M4 13a8 8 0 0 0 14.2 4.8M20 19.5v-3.8h-3.8" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    TERMINAL,
    "ui-terminal",
    r#"<rect x="3" y="4.5" width="18" height="15" rx="2.5" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="m7.5 9.5 3 2.5-3 2.5M12.5 14.5h4" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    LAYERS,
    "ui-layers",
    r#"<path d="m12 3.5 9 4.5-9 4.5-9-4.5 9-4.5ZM3 12l9 4.5 9-4.5M3 16l9 4.5 9-4.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    BOOK,
    "ui-book",
    r#"<path d="M4.5 5.5A2.5 2.5 0 0 1 7 3h12.5v16.5H7A2.5 2.5 0 0 0 4.5 21V5.5Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/><path d="M4.5 18.5A2.5 2.5 0 0 1 7 16h12.5" fill="none" stroke="currentColor" stroke-width="1.75"/>"#
);
stroke_icon!(
    MONITOR,
    "ui-monitor",
    r#"<rect x="3" y="4" width="18" height="12.5" rx="2" fill="none" stroke="currentColor" stroke-width="1.75"/><path d="M8.5 20h7M12 16.5V20" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
stroke_icon!(
    WAVEFORM,
    "ui-waveform",
    r#"<path d="M4 12v0M7.5 8.5v7M11 5.5v13M14.5 8v8M18 10v4M21 12v0" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#
);
stroke_icon!(
    POWER,
    "ui-power",
    r#"<path d="M12 3.5v7M7.2 6.6a7.5 7.5 0 1 0 9.6 0" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
stroke_icon!(
    DOWNLOAD,
    "ui-download",
    r#"<path d="M12 4v11m0 0-4-4m4 4 4-4M4.5 19.5h15" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    TAG,
    "ui-tag",
    r#"<path d="M4 10.5V4h6.5L20 13.5 13.5 20 4 10.5Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/><circle cx="8.5" cy="8.5" r="1.2" fill="currentColor"/>"#
);
stroke_icon!(
    LINK,
    "ui-link",
    r#"<path d="M10 14a4.5 4.5 0 0 1 0-6.4l2.2-2.2a4.5 4.5 0 0 1 6.4 6.4L17.2 13M14 10a4.5 4.5 0 0 1 0 6.4l-2.2 2.2a4.5 4.5 0 0 1-6.4-6.4L6.8 11" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
stroke_icon!(
    SPARKLES,
    "ui-sparkles",
    r#"<path d="M12 3.5 13.8 8.8 19 10.5l-5.2 1.7L12 17.5l-1.8-5.3L5 10.5l5.2-1.7L12 3.5Z" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round"/><path d="M18.5 3.5v3M17 5h3M5.5 17.5v3M4 19h3" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>"#
);
stroke_icon!(
    APP_MARK,
    "ui-app-mark",
    r#"<rect x="4.5" y="4.5" width="15" height="15" rx="3.5" fill="none" stroke="currentColor" stroke-width="1.8"/><path d="M9 15V9h3.5a2.2 2.2 0 0 1 0 4.4H9m3.2 0L15 15" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    CHEVRON_UP_DOWN,
    "ui-chevron-up-down",
    r#"<path d="m8 9.5 4-4 4 4M8 14.5l4 4 4-4" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    PENCIL,
    "ui-pencil",
    r#"<path d="M4 20h4L19.5 8.5a2.1 2.1 0 0 0-3-3L5 17v3Z" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linejoin="round"/><path d="m14.5 7.5 3 3" fill="none" stroke="currentColor" stroke-width="1.75"/>"#
);
stroke_icon!(
    REPLY,
    "ui-reply",
    r#"<path d="M9.5 7 4.5 12l5 5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="M5 12h9a5.5 5.5 0 0 1 5.5 5.5V19" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
stroke_icon!(
    CHART,
    "ui-chart",
    r#"<path d="M4 4v16h16" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/><path d="m7.5 15 3.5-4.5 3 2.5 5-6.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"/>"#
);
stroke_icon!(
    HOURGLASS,
    "ui-hourglass",
    r#"<path d="M7 3.5h10M7 20.5h10M8 3.5c0 4.5 4 5 4 8.500000000000002s-4 4-4 8.5M16 3.5c0 4.5-4 5-4 8.5s4 4 4 8.5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"/>"#
);
