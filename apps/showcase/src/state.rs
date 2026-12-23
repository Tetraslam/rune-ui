//! Rune UI Studio state: active direction theme, appearance, density, shell style,
//! realistic split-pane Workspace mini-app, and component showcase panes.

use rune::{Icon, Shortcut, TextEdit, Tx};
use rune_ui::{
    Channel, ChordState, ComposerAttachment, ComposerState, ConfirmState, CopyButtonState, Density, DirectionTheme,
    ListState, MenuState, PaletteState, PermissionStatus, PickerState, ScrimBounds, SearchBarState, SettingEntry,
    SettingsSearchState, ShellStyle, ShortcutRecorderState, SidebarState, SplitState, Toast, ToastHost, Tone,
    UpdateStatus, icons,
};

pub const PRIMARY: &str = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" };

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Pane {
    #[default]
    Workspace,
    Themes,
    Controls,
    Settings,
    Shortcuts,
    Modals,
    About,
}

impl Pane {
    pub const ALL: [Pane; 7] = [
        Self::Workspace,
        Self::Themes,
        Self::Controls,
        Self::Settings,
        Self::Shortcuts,
        Self::Modals,
        Self::About,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Themes => "themes",
            Self::Controls => "controls",
            Self::Settings => "settings",
            Self::Shortcuts => "shortcuts",
            Self::Modals => "modals",
            Self::About => "about",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Workspace => "Workspace",
            Self::Themes => "Themes",
            Self::Controls => "Controls",
            Self::Settings => "Settings",
            Self::Shortcuts => "Shortcuts",
            Self::Modals => "Modals",
            Self::About => "About",
        }
    }

    pub fn icon(self) -> &'static Icon {
        match self {
            Self::Workspace => &icons::INBOX,
            Self::Themes => &icons::PALETTE,
            Self::Controls => &icons::SLIDERS,
            Self::Settings => &icons::SETTINGS,
            Self::Shortcuts => &icons::KEYBOARD,
            Self::Modals => &icons::LAYERS,
            Self::About => &icons::INFO,
        }
    }

    pub fn from_key(key: &str) -> Option<Pane> {
        Self::ALL.into_iter().find(|p| p.key() == key)
    }

    pub fn digit(self) -> char {
        match self {
            Self::Workspace => '1',
            Self::Themes => '2',
            Self::Controls => '3',
            Self::Settings => '4',
            Self::Shortcuts => '5',
            Self::Modals => '6',
            Self::About => '7',
        }
    }

    pub fn from_digit(digit: char) -> Option<Pane> {
        Self::ALL.into_iter().find(|p| p.digit() == digit)
    }

    pub const fn is_full_bleed(self) -> bool {
        matches!(self, Self::Workspace)
    }
}

/// One realistic dispatch / thread item in the Workspace mini-app.
#[derive(Clone, Debug)]
pub struct ThreadItem {
    pub id: String,
    pub group: &'static str,
    pub sender: &'static str,
    pub handle: &'static str,
    pub subject: &'static str,
    pub snippet: &'static str,
    pub body: &'static str,
    pub time: &'static str,
    pub tab: &'static str,
    pub tag: &'static str,
    pub tag_tone: Tone,
    pub unread: bool,
    pub starred: bool,
    pub attachments: Vec<(&'static str, &'static str)>,
}

pub fn sample_threads() -> Vec<ThreadItem> {
    vec![
        ThreadItem {
            id: "t-1".into(),
            group: "Today",
            sender: "Ada Lovelace",
            handle: "ada@engine.org",
            subject: "Bernoulli verification table & kernel timings",
            snippet: "Uploaded the updated 256-step trace and latency histogram.",
            body: "The new scheduler removes the 14ms stall on cold start and holds frame pacing flat at 120 Hz across every density rail.\n\nAttached the trace capture and notes for Friday's review. Let me know if we should tighten the compact row floor from 40pt to 38pt before tagging v0.2.",
            time: "14:22",
            tab: "priority",
            tag: "Review",
            tag_tone: Tone::Accent,
            unread: true,
            starred: true,
            attachments: vec![("frame-trace.json", "412 KB"), ("timings.pdf", "1.4 MB")],
        },
        ThreadItem {
            id: "t-2".into(),
            group: "Today",
            sender: "Dieter Rams",
            handle: "atelier@braun.design",
            subject: "Signal color restraint on the front panel",
            snippet: "Reserve the orange indicator strictly for live state.",
            body: "When every button competes in the accent hue, none of them carries priority. Keep neutral controls quiet in stone and off-white, and let the signal mark announce only what changed.",
            time: "11:08",
            tab: "priority",
            tag: "Design",
            tag_tone: Tone::Warning,
            unread: true,
            starred: false,
            attachments: vec![("front-panel-spec.svg", "84 KB")],
        },
        ThreadItem {
            id: "t-3".into(),
            group: "Today",
            sender: "MAGI System",
            handle: "ops@nerv.internal",
            subject: "Cluster sync completed — 43 themes verified",
            snippet: "All 86 Light & Dark palettes cleared WCAG 2.1 contrast gates.",
            body: "Automated contrast audit passed on every direction surface (panel, card, sidebar, overlay, and status washes). Deuteranopia and protanopia separation delta-E remains above threshold.",
            time: "09:45",
            tab: "all",
            tag: "Passed",
            tag_tone: Tone::Success,
            unread: false,
            starred: false,
            attachments: vec![],
        },
        ThreadItem {
            id: "t-4".into(),
            group: "Yesterday",
            sender: "Massimo Vignelli",
            handle: "wayfinding@nycta.org",
            subject: "Line hierarchy & baseline grid alignment",
            snippet: "Keep destination, direction, and service identity distinct.",
            body: "A clear hierarchy eliminates the need for decorative frames. Use tabular figures for counts and timestamps so columns never jitter when live values update.",
            time: "Yesterday",
            tab: "awaiting",
            tag: "Spec",
            tag_tone: Tone::Neutral,
            unread: false,
            starred: true,
            attachments: vec![("signage-grid.pdf", "3.2 MB")],
        },
        ThreadItem {
            id: "t-5".into(),
            group: "Yesterday",
            sender: "Edward Tufte",
            handle: "press@edwardtufte.com",
            subject: "High data-ink ratio in narrow split panes",
            snippet: "Collapse chrome before truncating the actual artifact.",
            body: "Never hide evidence behind nested tabs when a direct side-by-side comparison fits inside the viewport. Subordinate rules and dividers so the reader's eye lands on the data first.",
            time: "Yesterday",
            tab: "awaiting",
            tag: "Note",
            tag_tone: Tone::Muted,
            unread: false,
            starred: false,
            attachments: vec![],
        },
        ThreadItem {
            id: "t-6".into(),
            group: "Earlier this week",
            sender: "Release Bot",
            handle: "ci@build.local",
            subject: "Warning: deprecated border halo in legacy snapshot",
            snippet: "1 outer spread shadow detected on secondary dialog.",
            body: "Outer zero-blur rings anti-alias separately from the fill and halo around continuous corners. Migrate to inner border gradients or theme-native surface physics.",
            time: "Mon",
            tab: "priority",
            tag: "Alert",
            tag_tone: Tone::Danger,
            unread: true,
            starred: false,
            attachments: vec![("clippy-report.txt", "18 KB")],
        },
    ]
}

#[derive(Clone, Debug)]
pub struct WorkspaceState {
    pub threads: Vec<ThreadItem>,
    pub list: ListState,
    pub tab: String,
    pub search: SearchBarState,
    pub split: SplitState,
    pub composer: ComposerState,
    pub chord: ChordState,
}

impl Default for WorkspaceState {
    fn default() -> Self {
        let mut composer = ComposerState::new("Looks great — let's lock the 40pt compact floor and ship it.");
        composer.attachments.push(ComposerAttachment {
            id: "att-draft-1".into(),
            filename: "theme-audit.md".into(),
            size_label: "24 KB".into(),
        });
        Self {
            threads: sample_threads(),
            list: ListState::new(),
            tab: "all".into(),
            search: SearchBarState::new(),
            split: SplitState::new(430.0, 300.0, 620.0),
            composer,
            chord: ChordState::new("g"),
        }
    }
}

impl WorkspaceState {
    pub fn visible_indices(&self) -> Vec<usize> {
        let q = self.search.query().to_ascii_lowercase();
        self.threads
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                let tab_ok = match self.tab.as_str() {
                    "priority" => t.tab == "priority" || t.unread,
                    "awaiting" => t.tab == "awaiting",
                    "starred" => t.starred,
                    _ => true,
                };
                if !tab_ok {
                    return false;
                }
                if q.is_empty() {
                    return true;
                }
                t.sender.to_ascii_lowercase().contains(&q)
                    || t.subject.to_ascii_lowercase().contains(&q)
                    || t.snippet.to_ascii_lowercase().contains(&q)
                    || t.tag.to_ascii_lowercase().contains(&q)
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn active_thread(&self) -> Option<&ThreadItem> {
        let vis = self.visible_indices();
        let idx = vis.get(self.list.selected).or_else(|| vis.first()).copied()?;
        self.threads.get(idx)
    }

    pub fn is_typing(&self) -> bool {
        self.search.open
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModalKind {
    Confirm,
    Form,
    Reference,
}

impl ModalKind {
    pub const fn trigger_key(self) -> &'static str {
        match self {
            Self::Confirm => "open-confirm",
            Self::Form => "open-form",
            Self::Reference => "open-reference",
        }
    }
}

#[derive(Clone, Debug)]
pub struct General {
    pub launch_at_login: bool,
    pub menu_bar: bool,
    pub open_at: usize,
    pub sync: bool,
    pub sync_advanced_open: bool,
    pub sync_interval: usize,
    pub conflict_policy: usize,
    pub channel: Channel,
    pub language: usize,
    pub language_picker: PickerState,
}

impl Default for General {
    fn default() -> Self {
        Self {
            launch_at_login: true,
            menu_bar: true,
            open_at: 0,
            sync: true,
            sync_advanced_open: false,
            sync_interval: 1,
            conflict_policy: 0,
            channel: Channel::Beta,
            language: 0,
            language_picker: PickerState::new(),
        }
    }
}

pub const LANGUAGES: [&str; 5] = ["English", "Deutsch", "Español", "Français", "日本語"];
pub const LANGUAGE_IDS: [&str; 5] = ["en", "de", "es", "fr", "ja"];
pub const SYNC_INTERVALS: [&str; 3] = ["Realtime", "5 min", "Manual"];
pub const CONFLICT_POLICIES: [&str; 2] = ["Keep newest", "Ask me"];

pub struct StripKey {
    pub id: &'static str,
    pub legend: &'static str,
    pub modifier: bool,
}

pub const STRIP: [StripKey; 8] = [
    StripKey { id: "ctrl", legend: "⌃", modifier: true },
    StripKey { id: "alt", legend: "⌥", modifier: true },
    StripKey { id: "shift", legend: "⇧", modifier: true },
    StripKey { id: "cmd", legend: "⌘", modifier: true },
    StripKey { id: "k", legend: "K", modifier: false },
    StripKey { id: "j", legend: "J", modifier: false },
    StripKey { id: "space", legend: "Space", modifier: false },
    StripKey { id: "return", legend: "↩", modifier: false },
];

#[derive(Clone)]
pub struct Shortcuts {
    pub dictation: ShortcutRecorderState,
    pub capture: ShortcutRecorderState,
    pub vault: ShortcutRecorderState,
    pub held: Option<usize>,
    pub latched: [bool; 4],
    pub last_key: Option<usize>,
}

pub fn chord(spec: &str) -> Option<Shortcut> {
    spec.parse().ok()
}

pub const DICTATION: &str = "alt+space";
pub const CAPTURE: &str = "mod+shift+2";
pub const VAULT: &str = "mod+shift+v";

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            dictation: ShortcutRecorderState::new(chord(DICTATION)),
            capture: ShortcutRecorderState::new(chord(CAPTURE)),
            vault: ShortcutRecorderState::new(chord(VAULT)),
            held: None,
            latched: [false, false, false, true],
            last_key: Some(4),
        }
    }
}

#[derive(Default)]
pub struct Form {
    pub name: TextEdit,
    pub name_error: Option<&'static str>,
    pub note: TextEdit,
}

pub struct About {
    pub version: String,
    pub update: UpdateStatus,
    pub check_until: Option<f64>,
    pub release_notes_open: bool,
}

impl Default for About {
    fn default() -> Self {
        Self {
            version: "0.1.0".to_owned(),
            update: UpdateStatus::UpToDate,
            check_until: None,
            release_notes_open: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Controls {
    pub segment: usize,
    pub delete_confirm: ConfirmState,
    pub demo_input: TextEdit,
}

impl Default for Controls {
    fn default() -> Self {
        Self {
            segment: 1,
            delete_confirm: ConfirmState::Idle,
            demo_input: TextEdit::new("Braun Functionalism"),
        }
    }
}

pub const SEGMENTS: [&str; 3] = ["Compact", "Standard", "Roomy"];
pub const CHECK_SECS: f64 = 1.6;

pub struct Permission {
    pub key: &'static str,
    pub title: &'static str,
    pub purpose: &'static str,
    pub icon: &'static Icon,
    pub relaunches: bool,
}

pub fn permissions() -> [Permission; 4] {
    [
        Permission {
            key: "microphone",
            title: "Microphone",
            purpose: "Hear dictation and meeting audio.",
            icon: &icons::WAVEFORM,
            relaunches: false,
        },
        Permission {
            key: "accessibility",
            title: "Accessibility",
            purpose: "Type dictated text into the active window.",
            icon: &icons::LAYOUT_LEFT,
            relaunches: true,
        },
        Permission {
            key: "screen",
            title: "Screen Recording",
            purpose: "Capture windows for snapshots and context.",
            icon: &icons::MONITOR,
            relaunches: true,
        },
        Permission {
            key: "notifications",
            title: "Notifications",
            purpose: "Notify when a background job completes.",
            icon: &icons::BELL,
            relaunches: false,
        },
    ]
}

pub fn searchable_settings() -> Vec<SettingEntry> {
    vec![
        SettingEntry::new("workspace", "Workspace", "inbox", "Workspace inbox & split pane")
            .keywords(&["mail", "threads", "list", "composer"]),
        SettingEntry::new("themes", "Themes", "gallery", "43 Design-direction themes")
            .keywords(&["palette", "direction", "light", "dark", "win95", "nerv", "braun", "swiss"]),
        SettingEntry::new("controls", "Controls", "buttons", "Buttons, inputs, badges & callouts")
            .keywords(&["ui", "widgets", "pills", "toasts"]),
        SettingEntry::new("settings", "Settings", "login", "Launch at login")
            .description("Start on login.")
            .keywords(&["startup", "boot"]),
        SettingEntry::new("settings", "Settings", "sync", "Workspace sync")
            .keywords(&["cloud", "backup"]),
        SettingEntry::new("settings", "Settings", "language", "Language")
            .keywords(&["locale", "i18n"]),
        SettingEntry::new("shortcuts", "Shortcuts", "dictation", "Toggle dictation")
            .keywords(&["hotkey", "keybind"]),
        SettingEntry::new("about", "About", "update-status", "Software update")
            .keywords(&["version", "upgrade"]),
    ]
}

pub struct Studio {
    pub pane: Pane,
    pub theme: DirectionTheme,
    pub dark: Option<bool>,
    pub density: Density,
    pub shell: ShellStyle,
    pub sidebar: SidebarState,
    pub palette: PaletteState,
    pub search: SettingsSearchState,
    pub toasts: ToastHost,
    pub workspace: WorkspaceState,
    pub general: General,
    pub general_menu: MenuState,
    pub prev_general: Option<General>,
    pub shortcuts: Shortcuts,
    pub permissions: [PermissionStatus; 4],
    pub prev_shortcuts: Option<Shortcuts>,
    pub modal: Option<ModalKind>,
    pub scrim: ScrimBounds,
    pub form: Form,
    pub about: About,
    pub controls: Controls,
    pub copy_path: CopyButtonState,
    pub copy_version: CopyButtonState,
    pub copy_demo: CopyButtonState,
}

impl Default for Studio {
    fn default() -> Self {
        let theme = std::env::var("RUNE_THEME")
            .ok()
            .and_then(|id| DirectionTheme::from_id(&id))
            .unwrap_or(DirectionTheme::BraunFunctionalism);
        let dark = match std::env::var("RUNE_DARK").ok().as_deref() {
            Some("1") | Some("true") | Some("dark") => Some(true),
            Some("0") | Some("false") | Some("light") => Some(false),
            _ => Some(false),
        };
        let pane = std::env::var("RUNE_PANE")
            .ok()
            .and_then(|k| Pane::from_key(&k))
            .unwrap_or(Pane::Workspace);
        let density = theme.recommended_density();
        let shell = theme.recommended_shell();
        Self {
            pane,
            theme,
            dark,
            density,
            shell,
            sidebar: SidebarState::new(density.metrics().sidebar_w),
            palette: PaletteState::default(),
            search: SettingsSearchState::default(),
            toasts: ToastHost::new(),
            workspace: WorkspaceState::default(),
            general: General::default(),
            general_menu: MenuState::new(),
            prev_general: None,
            shortcuts: Shortcuts::default(),
            permissions: [
                PermissionStatus::Granted,
                PermissionStatus::Required,
                PermissionStatus::NeedsRestart,
                PermissionStatus::Required,
            ],
            prev_shortcuts: None,
            modal: None,
            scrim: ScrimBounds::Window,
            form: Form {
                name: TextEdit::new("Atlas"),
                name_error: None,
                note: TextEdit::new("Research notes and drafts"),
            },
            about: About::default(),
            controls: Controls::default(),
            copy_path: CopyButtonState::new(),
            copy_version: CopyButtonState::new(),
            copy_demo: CopyButtonState::new(),
        }
    }
}

impl Studio {
    pub fn go(&mut self, pane: Pane) {
        self.pane = pane;
        self.general.language_picker.close();
        self.general_menu.close();
    }

    pub fn set_theme(&mut self, theme: DirectionTheme) {
        self.theme = theme;
        self.shell = theme.recommended_shell();
        self.set_density(theme.recommended_density());
    }

    pub fn set_density(&mut self, density: Density) {
        self.density = density;
        self.sidebar.set_width(density.metrics().sidebar_w);
    }

    pub fn set_dark(&mut self, dark: bool, tx: &mut Tx) {
        self.dark = Some(dark);
        tx.color_motion(rune::Spring::new(0.28, 0.0));
    }

    pub fn toast(&mut self, toast: Toast, tx: &mut Tx) {
        self.toasts.push(toast, tx);
    }

    pub fn handle_toast_action(&mut self, action_id: &str, tx: &mut Tx) {
        match action_id {
            "undo-general" => crate::actions::undo_reset(self, tx),
            "undo-shortcuts" => {
                if let Some(prev) = self.prev_shortcuts.take() {
                    self.shortcuts = prev;
                    self.toast(Toast::new("Restored previous shortcuts"), tx);
                }
            }
            _ => {}
        }
    }

    pub fn seed_sample_toasts(&mut self) {
        let mut tx = Tx::default();
        self.toasts.push(
            Toast::new("Workspace synced")
                .description("12 items verified across peers.")
                .persistent(),
            &mut tx,
        );
        self.toasts.push(
            Toast::warning("Beta channel active")
                .description("Builds arrive a week early.")
                .persistent(),
            &mut tx,
        );
        self.toasts.push(
            Toast::success("All checks passed")
                .description("86 themes cleared contrast gates.")
                .action("undo-general", "Undo")
                .persistent(),
            &mut tx,
        );
    }

    pub fn open_modal(&mut self, kind: ModalKind) {
        self.palette.close();
        self.modal = Some(kind);
    }

    pub fn advance_permission(&mut self, index: usize) {
        let relaunches = permissions().get(index).is_some_and(|p| p.relaunches);
        if let Some(status) = self.permissions.get_mut(index) {
            *status = match *status {
                PermissionStatus::Required if relaunches => PermissionStatus::NeedsRestart,
                PermissionStatus::Optional | PermissionStatus::Waiting => PermissionStatus::Granted,
                PermissionStatus::Required | PermissionStatus::NeedsRestart => PermissionStatus::Granted,
                PermissionStatus::Granted => PermissionStatus::Required,
            };
        }
    }

    pub fn reset_shortcuts(&mut self) {
        self.prev_shortcuts = Some(self.shortcuts.clone());
        self.shortcuts = Shortcuts::default();
    }

    pub fn update_action(&mut self, tx: &mut Tx) {
        match &self.about.update {
            UpdateStatus::Available { version } => {
                self.about.version = version.clone();
                self.about.update = UpdateStatus::UpToDate;
                let copy = format!("Installed {}", self.about.version);
                self.toast(Toast::success(copy).description("You're up to date."), tx);
            }
            UpdateStatus::Checking | UpdateStatus::Downloading | UpdateStatus::Disabled { .. } => {}
            UpdateStatus::UpToDate | UpdateStatus::Failed { .. } => {
                let until = tx.clock() + CHECK_SECS;
                self.about.update = UpdateStatus::Checking;
                self.about.check_until = Some(until);
                tx.wake_at(until);
            }
        }
    }

    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        if let Some(until) = self.about.check_until
            && now >= until
        {
            self.about.check_until = None;
            self.about.update = UpdateStatus::Available { version: next_version(&self.about.version) };
            tx.animated();
            changed = true;
        }
        changed |= self.toasts.tick(now, tx);
        changed |= self.search.tick(now);
        changed |= self.copy_path.poll(now);
        changed |= self.copy_version.poll(now);
        changed |= self.copy_demo.poll(now);
        changed |= self.controls.delete_confirm.tick(now);
        changed
    }
}

pub fn next_version(version: &str) -> String {
    let mut parts: Vec<u32> = version.split('.').filter_map(|p| p.parse().ok()).collect();
    parts.resize(3, 0);
    parts[1] += 1;
    parts[2] = 0;
    format!("{}.{}.{}", parts[0], parts[1], parts[2])
}
