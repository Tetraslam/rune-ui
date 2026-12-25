//! The specimen app's state: which direction it is drawn in, which view is open, and what the
//! reader has done to the mail and the runs.

use rune::{Shortcut, TextEdit, Tx};
use rune_ui::layers::{DismissReason, FocusReturn, Layer, LayerKind, LayerStack, ModalScope};
use rune_ui::{
    ComposerState, CopyButtonState, Density, DirectionTheme, ListState, PaletteState, PickerState,
    SearchBarState, ShellStyle, ShortcutRecorderState, SidebarState, SplitState, Toast, ToastHost,
};

use crate::data::{self, Mailbox, Thread};

pub const PRIMARY: &str = if cfg!(target_os = "macos") { "⌘" } else { "Ctrl" };
/// The window the app opens at, in points.
pub const WINDOW: (f32, f32) = (1280.0, 800.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum View {
    Mail(Mailbox),
    Runs,
    Settings,
}

impl View {
    pub fn from_key(key: &str) -> Option<View> {
        match key {
            "runs" => Some(Self::Runs),
            "settings" => Some(Self::Settings),
            other => Mailbox::ALL.into_iter().find(|m| m.key() == other).map(Self::Mail),
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Mail(m) => m.title(),
            Self::Runs => "Runs",
            Self::Settings => "Settings",
        }
    }
}

/// Which of the inbox's splits is showing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Split {
    #[default]
    People,
    Notices,
    Everything,
}

impl Split {
    pub const ALL: [Split; 3] = [Self::People, Self::Notices, Self::Everything];

    pub const fn key(self) -> &'static str {
        match self {
            Self::People => "people",
            Self::Notices => "notices",
            Self::Everything => "everything",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::People => "People",
            Self::Notices => "Notices",
            Self::Everything => "Everything",
        }
    }

    pub fn from_key(key: &str) -> Split {
        Self::ALL.into_iter().find(|s| s.key() == key).unwrap_or_default()
    }

    pub fn holds(self, t: &Thread) -> bool {
        match self {
            Self::People => !t.notice,
            Self::Notices => t.notice,
            Self::Everything => true,
        }
    }
}

/// Which runs the table shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RunFilter {
    #[default]
    All,
    Better,
    Worse,
}

impl RunFilter {
    pub const ALL: [RunFilter; 3] = [Self::All, Self::Better, Self::Worse];

    pub const fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Better => "better",
            Self::Worse => "worse",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All runs",
            Self::Better => "Beat the baseline",
            Self::Worse => "Fell short",
        }
    }

    pub fn from_key(key: &str) -> RunFilter {
        Self::ALL.into_iter().find(|f| f.key() == key).unwrap_or_default()
    }

    pub fn holds(self, run: &data::Run) -> bool {
        match self {
            Self::All => true,
            Self::Better => run.delta().is_some_and(|d| d < -0.05),
            Self::Worse => run.delta().is_some_and(|d| d > 0.05) || matches!(run.outcome, data::Outcome::Diverged { .. }),
        }
    }
}

/// A question the app is waiting on an answer to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dialog {
    /// Stop the run at this index of [`data::RUNS`].
    StopRun(usize),
    SignOut,
    Shortcuts,
    Compose,
}

/// A message being written from scratch.
#[derive(Default)]
pub struct Compose {
    pub to: TextEdit,
    pub to_error: Option<&'static str>,
    pub subject: TextEdit,
    pub body: ComposerState,
}

pub const MARK_READ: [&str; 3] = ["When opened", "After 2 seconds", "Never"];
pub const MARK_READ_IDS: [&str; 3] = ["opened", "delay", "never"];
pub const APPEARANCES: [&str; 3] = ["Light", "Dark", "System"];

pub struct Settings {
    pub snippets: bool,
    pub group_by_day: bool,
    pub mark_read: usize,
    pub mark_read_picker: PickerState,
    pub notify_mail: bool,
    pub notify_runs: bool,
    pub quiet_hours: bool,
    pub palette_key: ShortcutRecorderState,
    pub compose_key: ShortcutRecorderState,
    pub copy_token: CopyButtonState,
}

impl Default for Settings {
    fn default() -> Self {
        let chord = |spec: &str| spec.parse::<Shortcut>().ok();
        Self {
            snippets: true,
            group_by_day: true,
            mark_read: 0,
            mark_read_picker: PickerState::new(),
            notify_mail: true,
            notify_runs: true,
            quiet_hours: false,
            palette_key: ShortcutRecorderState::new(chord("mod+k")),
            compose_key: ShortcutRecorderState::new(chord("mod+n")),
            copy_token: CopyButtonState::new(),
        }
    }
}

pub struct App {
    pub theme: DirectionTheme,
    pub dark: Option<bool>,
    pub density: Density,
    pub shell: ShellStyle,
    pub view: View,
    pub sidebar: SidebarState,
    pub palette: PaletteState,
    pub toasts: ToastHost,
    pub dialog: Option<Dialog>,
    layers: LayerStack,
    pub chord: rune_ui::behaviors::CommandRegistry<&'static str>,
    pub compose: Compose,

    pub threads: Vec<Thread>,
    pub split: Split,
    pub list: ListState,
    pub reader: SplitState,
    pub search: SearchBarState,
    pub reply_open: bool,
    pub composer: ComposerState,

    pub run: usize,
    pub run_table: rune_kit::TableState,
    pub sample: Option<usize>,
    pub run_filter: RunFilter,
    pub report: SplitState,
    pub copy_run: CopyButtonState,
    /// Runs the reader has stopped, by index.
    pub stopped: Vec<usize>,

    pub settings: Settings,
    pub token_shown: bool,
    last_archived: Option<usize>,
}

impl Default for App {
    fn default() -> Self {
        let env = |name: &str| std::env::var(name).ok();
        let theme = env("RUNE_THEME").and_then(|id| DirectionTheme::from_id(&id)).unwrap_or(DirectionTheme::BraunFunctionalism);
        let dark = Some(matches!(env("RUNE_DARK").as_deref(), Some("1" | "true" | "dark")));
        let view = env("RUNE_VIEW").and_then(|k| View::from_key(&k)).unwrap_or(View::Mail(Mailbox::Inbox));
        let density = theme.recommended_density();
        Self {
            theme,
            dark,
            density,
            shell: theme.recommended_shell(),
            view,
            sidebar: SidebarState::new(SIDEBAR_W),
            palette: PaletteState::default(),
            toasts: ToastHost::new(),
            dialog: None,
            layers: LayerStack::default(),
            chord: crate::commands::navigation(),
            compose: Compose::default(),
            threads: data::threads(),
            split: Split::default(),
            list: ListState::new(),
            reader: SplitState::new(470.0, 380.0, 680.0),
            search: SearchBarState::new(),
            reply_open: false,
            composer: ComposerState::new(""),
            run: 1,
            run_table: {
                let mut table = rune_kit::TableState::new().key("runs-scroll");
                table.select(data::RUNS[1].id);
                table
            },
            sample: None,
            run_filter: RunFilter::default(),
            report: SplitState::new(436.0, 380.0, 600.0),
            copy_run: CopyButtonState::new(),
            stopped: Vec::new(),
            settings: Settings::default(),
            token_shown: false,
            last_archived: None,
        }
    }
}

/// The sidebar's width: enough for the longest direction name, no more.
pub const SIDEBAR_W: f32 = 244.0;

impl App {
    pub fn go(&mut self, view: View) {
        self.chord.cancel();
        if self.view != view {
            self.list = ListState::new();
            self.reply_open = false;
        }
        self.view = view;
        self.settings.mark_read_picker.close();
    }

    pub fn set_theme(&mut self, theme: DirectionTheme) {
        self.theme = theme;
        self.shell = theme.recommended_shell();
        self.density = theme.recommended_density();
    }

    /// Steps to the next or previous direction in the catalogue, wrapping.
    pub fn step_theme(&mut self, by: isize) {
        let all = DirectionTheme::VANGUARD;
        let at = all.iter().position(|&t| t == self.theme).unwrap_or(0) as isize;
        self.set_theme(all[(at + by).rem_euclid(all.len() as isize) as usize]);
        self.sync_direction_list();
    }

    /// Keeps the palette's open list of directions ticking the one actually in use.
    pub fn sync_direction_list(&mut self) {
        if self.palette.is_open() && self.palette.breadcrumbs().last().is_some_and(|step| step.id == "directions") {
            self.palette.pop_step();
            self.palette.push_step(crate::commands::theme_step(self.theme));
        }
    }

    pub fn is_dark(&self) -> bool {
        self.dark.unwrap_or(false)
    }

    pub fn set_dark(&mut self, dark: Option<bool>, tx: &mut Tx) {
        self.dark = dark;
        tx.color_motion(rune::Spring::new(0.28, 0.0));
    }

    pub fn toast(&mut self, toast: Toast, tx: &mut Tx) {
        self.toasts.push(toast, tx);
    }

    pub fn mailbox(&self) -> Option<Mailbox> {
        match self.view {
            View::Mail(m) => Some(m),
            _ => None,
        }
    }

    /// Indices into [`Self::threads`] of what the open mailbox, split and search show, in order.
    pub fn visible(&self) -> Vec<usize> {
        let Some(mailbox) = self.mailbox() else { return Vec::new() };
        let query = self.search.query().trim().to_lowercase();
        self.threads
            .iter()
            .enumerate()
            .filter(|(_, t)| t.mailbox == mailbox)
            .filter(|(_, t)| mailbox != Mailbox::Inbox || self.split.holds(t))
            .filter(|(_, t)| {
                query.is_empty()
                    || t.sender.to_lowercase().contains(&query)
                    || t.subject.to_lowercase().contains(&query)
                    || t.snippet.to_lowercase().contains(&query)
            })
            .map(|(i, _)| i)
            .collect()
    }

    pub fn open_thread(&self) -> Option<&Thread> {
        self.visible().get(self.list.selected).and_then(|&i| self.threads.get(i))
    }

    pub fn unread_in(&self, mailbox: Mailbox) -> usize {
        self.threads.iter().filter(|t| t.mailbox == mailbox && t.unread).count()
    }

    pub fn count_in(&self, mailbox: Mailbox) -> usize {
        self.threads.iter().filter(|t| t.mailbox == mailbox).count()
    }

    pub fn is_typing(&self) -> bool {
        self.search.open || self.reply_open
    }

    /// Flips read and unread on the open thread.
    pub fn toggle_read(&mut self) {
        let Some(&i) = self.visible().get(self.list.selected) else { return };
        let t = &mut self.threads[i];
        t.unread = !t.unread;
        if let Some(last) = t.messages.last_mut() {
            last.unread = t.unread;
        }
    }

    /// Moves the open thread to the archive, keeping the cursor where it was.
    pub fn archive(&mut self, tx: &mut Tx) {
        let visible = self.visible();
        let Some(&i) = visible.get(self.list.selected) else { return };
        if self.threads[i].mailbox == Mailbox::Archive {
            return;
        }
        self.list.picked.remove(self.threads[i].id);
        self.list.anchor = None;
        self.threads[i].mailbox = Mailbox::Archive;
        self.threads[i].unread = false;
        self.list.jump(self.list.selected, visible.len().saturating_sub(1));
        self.toast(Toast::new("Archived").action("undo-archive", "Undo"), tx);
        self.last_archived = Some(i);
    }

    pub fn toast_action(&mut self, action: &str, tx: &mut Tx) {
        if let ("undo-archive", Some(i)) = (action, self.last_archived.take()) {
            self.threads[i].mailbox = Mailbox::Inbox;
            self.toast(Toast::new("Back in the inbox"), tx);
        }
    }

    pub fn archive_picked(&mut self, tx: &mut Tx) {
        let picked = std::mem::take(&mut self.list.picked);
        let n = picked.len();
        for t in self.threads.iter_mut().filter(|t| picked.contains(t.id)) {
            t.mailbox = Mailbox::Archive;
            t.unread = false;
        }
        self.list = ListState::new();
        self.toast(Toast::new(format!("Archived {n} threads")), tx);
    }

    pub fn read_picked(&mut self) {
        let picked = std::mem::take(&mut self.list.picked);
        for t in self.threads.iter_mut().filter(|t| picked.contains(t.id)) {
            t.unread = false;
            for m in &mut t.messages {
                m.unread = false;
            }
        }
        self.list.clear_picked();
    }

    pub fn open_reply(&mut self, tx: &mut Tx) {
        self.reader.open = true;
        self.reply_open = true;
        tx.focus_when_shown("reply-body", false);
    }

    pub fn send_reply(&mut self, tx: &mut Tx) {
        self.composer = ComposerState::new("");
        self.reply_open = false;
        self.toast(Toast::new("Sent"), tx);
    }

    pub fn view_focus(&self) -> String {
        match self.view {
            View::Mail(_) if self.reply_open => "reply-body".into(),
            View::Mail(_) if self.search.is_active() => "search-input".into(),
            View::Mail(_) => "search".into(),
            View::Runs => format!("tab-{}", self.run_filter.key()),
            View::Settings => "change-direction".into(),
        }
    }

    pub fn open_dialog(&mut self, dialog: Dialog) {
        let trigger = match dialog {
            Dialog::Compose => "compose",
            Dialog::StopRun(_) => "stop-run",
            Dialog::SignOut => "sign-out-button",
            Dialog::Shortcuts if self.view == View::Settings => "all-shortcuts",
            Dialog::Shortcuts => "direction-switcher",
        };
        let mut layer = Layer::new("dialog", LayerKind::Modal { scope: ModalScope::Window });
        layer.focus_return = FocusReturn::Key(trigger.into());
        if self.layers.push(None, layer).is_some() {
            self.dialog = Some(dialog);
        }
    }

    pub fn close_dialog(&mut self, tx: &mut Tx) {
        let Some(dialog) = self.dialog.take() else { return };
        let owner = self.layers.hit("dialog")
            .map(|id| self.layers.close(id, DismissReason::Imperative, tx.clock()).focus)
            .unwrap_or_default();
        let target = match dialog {
            // Confirming a stop replaces the trigger in the same commit.
            Dialog::StopRun(i) if self.stopped.contains(&i) => "copy-run".into(),
            _ => owner.resolve(|key| self.sidebar.open || !matches!(key, "compose" | "direction-switcher"))
                .map(str::to_owned).unwrap_or_else(|| self.view_focus()),
        };
        let ring = tx.by_keys();
        if matches!(target.as_str(), "compose" | "direction-switcher") {
            // Compact windows have no sidebar tools, even if the desktop sidebar was open.
            tx.read_layout(target.clone(), move |s: &mut App, rect, tx| {
                tx.focus(if rect.is_some() { target } else { s.view_focus() }, ring);
            });
        } else {
            tx.focus(target, ring);
        }
    }

    pub fn start_compose(&mut self, tx: &mut Tx) {
        self.palette.close();
        self.open_dialog(Dialog::Compose);
        tx.focus_when_shown("compose-to-input", false);
    }

    pub fn send_compose(&mut self, tx: &mut Tx) {
        if self.compose.to.text.trim().is_empty() {
            self.compose.to_error = Some("Say who it is for.");
            return;
        }
        self.compose = Compose::default();
        self.close_dialog(tx);
        self.toast(Toast::new("Sent"), tx);
    }

    pub fn select_run(&mut self, index: usize) {
        self.run = index;
        self.run_table.select(data::RUNS[index].id);
        self.sample = None;
    }

    /// The runs the table shows, as indices into [`data::RUNS`].
    pub fn visible_runs(&self) -> Vec<usize> {
        (0..data::RUNS.len()).filter(|&i| self.run_filter.holds(&data::RUNS[i])).collect()
    }

    pub fn tick(&mut self, now: f64, tx: &mut Tx) -> bool {
        rune_ui::Tickable::tick(&mut rune_ui::TickGroup([&mut self.toasts, &mut self.chord]), now, tx)
    }
}
