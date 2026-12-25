//! Independent typed preference slots. A single owner per key serializes writes;
//! backend futures never borrow app state. Return the receipt even on failure.
//!
//! ```
//! use rune_ui::prefs::{Codec, MemoryBackend, Slot};
//! # async fn demo() -> Option<()> {
//! let mut store = MemoryBackend::default();
//! let mut rows = Slot::load("rows", 20_u32, Codec::default(), Some("30"), None)?;
//! rows.set(40, 0.0);
//! assert!(rows.take_save(0.1).is_none());
//! let job = rows.take_save(0.4)?;
//! // The job can run on another task while editing continues.
//! let receipt = job.run(&mut store).await;
//! assert_eq!(rows.acknowledge(receipt, 0.5), Ok(true));
//! # Some(())
//! # }
//! ```
use crate::Tickable;
use std::collections::HashMap;
use std::future::Future;

pub struct Codec<T> {
    pub encode: fn(&T) -> String,
    pub decode: fn(&str) -> Option<T>,
    pub normalize: fn(T) -> Option<T>,
}
impl<T: ToString + std::str::FromStr> Default for Codec<T> {
    fn default() -> Self {
        Self {
            encode: ToString::to_string,
            decode: |raw| raw.parse().ok(),
            normalize: Some,
        }
    }
}
#[derive(Debug, Default)]
pub struct MemoryBackend(pub HashMap<String, String>);
pub trait Backend {
    type Error;
    /// Backends with displayable errors can provide context without imposing
    /// a Debug or Display bound on existing callers of Slot::acknowledge.
    fn describe_error(_: &Self::Error) -> String {
        std::any::type_name::<Self::Error>().into()
    }
    fn write(
        &mut self,
        key: &str,
        value: Option<&str>,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send;
}
impl Backend for MemoryBackend {
    type Error = std::convert::Infallible;
    async fn write(&mut self, key: &str, value: Option<&str>) -> Result<(), Self::Error> {
        if let Some(v) = value {
            self.0.insert(key.into(), v.into());
        } else {
            self.0.remove(key);
        }
        Ok(())
    }
}
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

/// One length-prefixed UTF-8 map per application. Run writes on a blocking worker.
/// A stable sibling lock serializes read/modify/rename even across processes.
#[derive(Clone, Debug)]
pub struct FileBackend(PathBuf);
impl FileBackend {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }
    pub fn xdg(app: &str) -> io::Result<Self> {
        if !matches!(
            Path::new(app).components().collect::<Vec<_>>().as_slice(),
            [std::path::Component::Normal(_)]
        ) {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .ok_or(io::ErrorKind::NotFound)?;
        Ok(Self(base.join(app).join("preferences")))
    }
    pub fn read(&self) -> io::Result<HashMap<String, String>> {
        let data = match fs::read_to_string(&self.0) {
            Ok(d) => d,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(HashMap::new()),
            Err(e) => return Err(e),
        };
        let mut rest = data.as_str();
        let mut map = HashMap::new();
        fn field<'a>(rest: &mut &'a str) -> io::Result<&'a str> {
            let (len, tail) = rest.split_once(':').ok_or(io::ErrorKind::InvalidData)?;
            let n = len
                .parse::<usize>()
                .map_err(|_| io::ErrorKind::InvalidData)?;
            let (v, r) = tail.split_at_checked(n).ok_or(io::ErrorKind::InvalidData)?;
            *rest = r;
            Ok(v)
        }
        while !rest.is_empty() {
            map.insert(field(&mut rest)?.to_owned(), field(&mut rest)?.to_owned());
        }
        Ok(map)
    }
    fn commit(&self, jobs: &[Save]) -> io::Result<()> {
        let dir = self
            .0
            .parent()
            .filter(|d| !d.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(dir)?;
        let sibling = |suffix: &str| {
            let mut name = self.0.as_os_str().to_owned();
            name.push(suffix);
            PathBuf::from(name)
        };
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(sibling(".lock"))?;
        lock.lock()?;
        let mut map = self.read()?;
        for job in jobs {
            if let Some(v) = &job.value {
                map.insert(job.key.clone(), v.clone());
            } else {
                map.remove(&job.key);
            }
        }
        // Never unlink a sibling we didn't create, even after a prior process crashed.
        static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let (temp, mut f) = loop {
            let n = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = sibling(&format!(".{}.{}.tmp", std::process::id(), n));
            match options.open(&path) {
                Ok(file) => break (path, file),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        };
        let result = (|| {
            for (k, v) in map {
                write!(f, "{}:{k}{}:{v}", k.len(), v.len())?;
            }
            f.sync_all()?;
            drop(f);
            fs::rename(&temp, &self.0)?;
            #[cfg(unix)]
            File::open(dir)?.sync_all()?;
            Ok(())
        })();
        if result.is_err() {
            drop(fs::remove_file(temp));
        }
        result
    }
    /// All slots share one atomic commit; acknowledge each receipt separately.
    pub fn batch(&self, jobs: Vec<Save>) -> Vec<Receipt<io::Error>> {
        if jobs.is_empty() {
            return vec![];
        }
        let result = self.commit(&jobs);
        jobs.into_iter()
            .map(|save| Receipt {
                diagnostic: result.as_ref().err().map(Self::describe_error),
                save,
                result: result
                    .as_ref()
                    .map(|_| ())
                    .map_err(|e| io::Error::new(e.kind(), e.to_string())),
            })
            .collect()
    }
}
impl Backend for FileBackend {
    type Error = io::Error;
    fn describe_error(error: &Self::Error) -> String {
        error.to_string()
    }
    async fn write(&mut self, key: &str, value: Option<&str>) -> io::Result<()> {
        self.commit(&[Save {
            key: key.into(),
            value: value.map(str::to_owned),
            revision: 0,
        }])
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Default,
    Disk,
    Env,
    User,
}
#[derive(Debug)]
#[must_use = "dispatch this write and acknowledge its receipt"]
pub struct Save {
    key: String,
    value: Option<String>,
    revision: u64,
}
impl Save {
    pub async fn run<B: Backend>(self, backend: &mut B) -> Receipt<B::Error> {
        let result = backend.write(&self.key, self.value.as_deref()).await;
        Receipt {
            diagnostic: result.as_ref().err().map(B::describe_error),
            save: self,
            result,
        }
    }
}
#[derive(Debug)]
#[must_use = "acknowledge this receipt before dispatching another write"]
pub struct Receipt<E> {
    diagnostic: Option<String>,
    save: Save,
    result: Result<(), E>,
}

pub struct Slot<T> {
    key: String,
    value: T,
    default: T,
    codec: Codec<T>,
    revision: u64,
    flight: Option<u64>,
    due: Option<f64>,
    ready: bool,
    pub debounce: f64,
    source: Source,
    failures: u8,
    error: Option<String>,
}
impl<T: Clone + PartialEq> Slot<T> {
    /// Invalid overrides fall through to the next source. An invalid default rejects
    /// the declaration. Loading an environment override never writes it back.
    pub fn load(
        key: impl Into<String>,
        default: T,
        codec: Codec<T>,
        disk: Option<&str>,
        env: Option<&str>,
    ) -> Option<Self> {
        let default = (codec.normalize)(default)?;
        let (value, source) = [(env, Source::Env), (disk, Source::Disk)]
            .into_iter()
            .find_map(|(s, source)| {
                (codec.decode)(s?)
                    .and_then(codec.normalize)
                    .map(|v| (v, source))
            })
            .unwrap_or_else(|| (default.clone(), Source::Default));
        Some(Self {
            key: key.into(),
            value,
            default,
            codec,
            revision: 0,
            flight: None,
            due: None,
            ready: false,
            debounce: 0.35,
            source,
            failures: 0,
            error: None,
        })
    }
    pub fn source(&self) -> Source {
        self.source
    }
    pub fn last_error(&self) -> Option<&str> {
        self.error.as_deref()
    }
    pub fn get(&self) -> &T {
        &self.value
    }
    pub fn is_default(&self) -> bool {
        self.value == self.default
    }
    pub fn dirty(&self) -> bool {
        self.flight.is_some() || self.due.is_some() || self.ready || self.error.is_some()
    }
    pub fn set(&mut self, next: T, now: f64) -> bool {
        if !now.is_finite() || !self.debounce.is_finite() {
            return false;
        }
        let Some(next) = (self.codec.normalize)(next) else {
            return false;
        };
        if next == self.value {
            return false;
        }
        self.source = Source::User;
        self.failures = 0;
        self.error = None;
        self.value = next;
        self.revision = self.revision.wrapping_add(1);
        self.ready = false;
        self.due = Some(now + self.debounce.max(0.));
        true
    }
    pub fn update(&mut self, edit: impl FnOnce(&mut T), now: f64) -> bool {
        let mut v = self.value.clone();
        edit(&mut v);
        self.set(v, now)
    }
    pub fn reset(&mut self, now: f64) -> bool {
        self.set(self.default.clone(), now)
    }
    /// Dispatch the owned job on the app's executor. Only one write may be in flight.
    pub fn take_save(&mut self, now: f64) -> Option<Save> {
        if !now.is_finite() {
            return None;
        }
        self.advance(now);
        if self.flight.is_some() || !self.ready {
            return None;
        }
        self.ready = false;
        self.flight = Some(self.revision);
        Some(Save {
            key: self.key.clone(),
            value: (!self.is_default()).then(|| (self.codec.encode)(&self.value)),
            revision: self.revision,
        })
    }
    pub fn acknowledge<E>(&mut self, receipt: Receipt<E>, now: f64) -> Result<bool, E> {
        let Receipt {
            save,
            result,
            diagnostic,
        } = receipt;
        if save.key != self.key || self.flight != Some(save.revision) {
            return result.map(|_| false);
        }
        self.flight = None;
        if save.revision == self.revision {
            self.error = diagnostic;
            if result.is_err() && self.failures < 5 && now.is_finite() {
                self.due = Some(now + self.debounce.max(0.35) * 2f64.powi(self.failures.into()));
                self.failures += 1;
            }
        }
        result.map(|_| save.revision == self.revision)
    }
}
impl<T> Tickable for Slot<T> {
    fn advance(&mut self, now: f64) -> bool {
        if now.is_finite() && self.due.take_if(|t| now >= *t).is_some() {
            self.ready = true;
            true
        } else {
            false
        }
    }
    fn deadline(&self) -> Option<f64> {
        self.due
            .or_else(|| (self.ready && self.flight.is_none()).then_some(0.))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Breakpoint {
    Compact,
    Half,
    #[default]
    Full,
    Ultrawide,
}
impl Breakpoint {
    pub fn of(w: f32) -> Self {
        if w < crate::ShellLayout::COMPACT_NAV_WIDTH {
            Self::Compact
        } else if w < 1300. {
            Self::Half
        } else if w < 1800. {
            Self::Full
        } else {
            Self::Ultrawide
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct BreakpointMemory<T>(pub [T; 4]);
impl<T> BreakpointMemory<T> {
    pub fn get(&self, b: Breakpoint) -> &T {
        &self.0[b as usize]
    }
    pub fn set(&mut self, b: Breakpoint, value: T) {
        self.0[b as usize] = value
    }
}
/// Snapshot at pointer down. Reuse this constraint through commit, even if resized.
#[derive(Clone, Copy, Debug)]
pub struct PaneBounds {
    bucket: Breakpoint,
    min: f32,
    max: f32,
}
impl PaneBounds {
    pub fn new(window: f32, min: f32, max_ratio: f32) -> Self {
        let min = min.max(0.);
        Self {
            bucket: Breakpoint::of(window),
            min,
            max: (window * max_ratio).max(min),
        }
    }
    pub fn clamp(self, v: f32) -> f32 {
        v.max(self.min).min(self.max)
    }
}
impl BreakpointMemory<f32> {
    /// Exact four-field round trip for a width slot. Reject non-finite widths
    /// before they enter host state; clamp to the active viewport on read.
    pub fn codec() -> Codec<Self> {
        Codec {
            encode: |m| m.0.map(|v| v.to_string()).join(","),
            decode: |s| {
                let mut it = s.split(',');
                let widths = Self([
                    it.next()?.parse().ok()?,
                    it.next()?.parse().ok()?,
                    it.next()?.parse().ok()?,
                    it.next()?.parse().ok()?,
                ]);
                it.next().is_none().then_some(widths)
            },
            normalize: |m| m.0.iter().all(|v| v.is_finite() && *v >= 0.).then_some(m),
        }
    }
    pub fn read(&self, b: PaneBounds) -> f32 {
        b.clamp(*self.get(b.bucket))
    }
    pub fn commit(&mut self, b: PaneBounds, width: f32) {
        self.set(b.bucket, b.clamp(width))
    }
    pub fn width_for(&self, w: f32, min: f32, ratio: f32) -> f32 {
        self.read(PaneBounds::new(w, min, ratio))
    }
    pub fn set_for(&mut self, w: f32, value: f32, min: f32, ratio: f32) {
        self.commit(PaneBounds::new(w, min, ratio), value)
    }
}

/// A coalesced edit retains all inverse operations. Undo in reverse, redo forward.
#[derive(Debug)]
pub struct HistoryEntry<Op> {
    pub label: String,
    pub ops: Vec<Op>,
    key: Option<u64>,
    at: f64,
}
#[derive(Debug)]
pub struct History<Op> {
    entries: Vec<HistoryEntry<Op>>,
    cursor: usize,
    pub window: f64,
    boundary: bool,
    saved: Option<usize>,
    pub max_entries: usize,
}
impl<Op> Default for History<Op> {
    fn default() -> Self {
        Self {
            entries: vec![],
            cursor: 0,
            window: 0.4,
            boundary: false,
            saved: Some(0),
            max_entries: 512,
        }
    }
}
impl<Op> History<Op> {
    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }
    pub fn can_redo(&self) -> bool {
        self.cursor < self.len()
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.entries
            .get(self.cursor.checked_sub(1)?)
            .map(|e| e.label.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.entries.get(self.cursor).map(|e| e.label.as_str())
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        self.cursor = 0;
        self.mark_saved();
    }
    pub fn break_coalesce(&mut self) {
        self.boundary = true;
    }
    pub fn mark_saved(&mut self) {
        self.saved = Some(self.cursor);
        self.break_coalesce();
    }
    pub fn is_dirty(&self) -> bool {
        self.saved != Some(self.cursor)
    }
    pub fn commit(&mut self, label: impl Into<String>, op: Op, key: Option<u64>, now: f64) {
        self.saved = self.saved.filter(|&n| n <= self.cursor);
        self.entries.truncate(self.cursor);
        if self.cursor <= self.max_entries
            && !self.boundary
            && key.is_some()
            && let Some(last) = self.entries.last_mut()
            && last.key == key
            && (0.0..=self.window).contains(&(now - last.at))
        {
            last.ops.push(op);
            last.at = now;
            last.label = label.into();
            return;
        }
        self.boundary = false;
        self.entries.push(HistoryEntry {
            label: label.into(),
            ops: vec![op],
            key,
            at: now,
        });
        self.cursor += 1;
        let excess = self.cursor.saturating_sub(self.max_entries);
        if excess > 0 {
            self.entries.drain(..excess);
            self.cursor -= excess;
            self.saved = self.saved.and_then(|n| n.checked_sub(excess));
        }
    }
    pub fn undo(&mut self) -> Option<&HistoryEntry<Op>> {
        self.cursor = self.cursor.checked_sub(1)?;
        self.boundary = true;
        self.entries.get(self.cursor)
    }
    pub fn redo(&mut self) -> Option<&HistoryEntry<Op>> {
        let entry = self.entries.get(self.cursor)?;
        self.cursor += 1;
        self.boundary = true;
        Some(entry)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::task::{Context, Poll, Waker};
    fn run(job: Save, b: &mut MemoryBackend) -> Receipt<std::convert::Infallible> {
        let mut f = std::pin::pin!(job.run(b));
        let Poll::Ready(receipt) = f.as_mut().poll(&mut Context::from_waker(Waker::noop())) else {
            panic!("memory backend yielded")
        };
        receipt
    }
    #[test]
    fn precedence_and_concurrent_edit() {
        let codec = || Codec {
            normalize: |n: i32| (n >= 0).then_some(n.min(10)),
            ..Default::default()
        };
        let mut s = Slot::load("k", 1, codec(), Some("3"), Some("11")).unwrap();
        assert_eq!(*s.get(), 10);
        assert!(!s.dirty());
        assert_eq!(
            *Slot::load("k", 1, codec(), Some("3"), Some("-1"))
                .unwrap()
                .get(),
            3
        );
        assert_eq!(
            *Slot::load("k", 1, codec(), Some("bad"), None)
                .unwrap()
                .get(),
            1
        );
        assert!(!s.set(-1, 0.));
        s.set(4, 0.);
        s.set(5, 0.2);
        assert!(s.take_save(0.4).is_none());
        let a = s.take_save(0.56).unwrap();
        s.reset(0.6);
        assert!(s.take_save(1.).is_none());
        let mut b = MemoryBackend::default();
        assert_eq!(s.acknowledge(run(a, &mut b), 1.), Ok(false));
        assert_eq!(b.0["k"], "5");
        assert!(s.dirty());
        assert_eq!(s.deadline(), Some(0.));
        let second = s.take_save(1.).unwrap();
        assert_eq!(s.acknowledge(run(second, &mut b), 1.), Ok(true));
        assert!(!s.dirty());
        assert!(b.0.is_empty())
    }
    #[test]
    fn failure_retries() {
        let mut s = Slot::load("a", 1, Codec::default(), None, None).unwrap();
        s.set(2, 0.);
        let save = s.take_save(1.).unwrap();
        assert_eq!(
            s.acknowledge(
                Receipt {
                    diagnostic: Some("disk".into()),
                    save,
                    result: Err("disk")
                },
                1.
            ),
            Err("disk")
        );
        assert!(s.dirty());
        assert!(s.take_save(1.1).is_none());
        assert!(s.take_save(1.4).is_some())
    }
    #[test]
    fn atomic_batch_and_backoff() {
        let dir = std::env::temp_dir().join(format!("rune-pref-test-{}", std::process::id()));
        let backend = FileBackend::new(dir.join("prefs"));
        let mut a = Slot::load("a", String::new(), Codec::default(), None, None).unwrap();
        assert!(!a.set("bad".into(), f64::NAN));
        a.set("a:雪\n".into(), 0.);
        let mut b = Slot::load("b", 0, Codec::default(), None, Some("2")).unwrap();
        assert_eq!(b.source(), Source::Env);
        b.set(3, 0.);
        let receipts = backend.batch(vec![a.take_save(1.).unwrap(), b.take_save(1.).unwrap()]);
        assert!(receipts.iter().all(|r| r.result.is_ok()));
        assert_eq!(backend.read().unwrap()["a"], "a:雪\n");
        fs::write(dir.join("prefs"), "invalid").unwrap();
        assert!(backend.commit(&[]).is_err());
        assert_eq!(fs::read_to_string(dir.join("prefs")).unwrap(), "invalid");
        fs::remove_dir_all(dir).unwrap();
        let mut s = Slot::load("k", 0, Codec::default(), None, None).unwrap();
        s.set(1, 0.);
        for i in 1..=6 {
            let now = i as f64 * 10.;
            let save = s.take_save(now).unwrap();
            assert!(
                s.acknowledge(
                    Receipt {
                        diagnostic: Some("full".into()),
                        save,
                        result: Err("full")
                    },
                    now
                )
                .is_err()
            );
        }
        assert!(s.last_error().is_some());
        assert_eq!(s.deadline(), None);
    }
    #[test]
    fn history_boundaries() {
        let mut h = History {
            max_entries: 2,
            ..Default::default()
        };
        h.commit("a", 1, Some(1), 0.);
        h.mark_saved();
        h.commit("b", 2, Some(1), 0.1);
        assert_eq!(h.undo_label(), Some("b"));
        h.undo();
        assert!(!h.is_dirty());
        assert_eq!(h.redo_label(), Some("b"));
        h.commit("c", 3, None, 1.);
        h.commit("d", 4, None, 2.);
        assert_eq!(h.len(), 2);
        assert!(!h.can_redo());
        h.undo();
        h.undo();
        assert!(!h.is_dirty());
        h.clear();
        assert!(!h.can_undo());
    }
    #[test]
    fn sweep() {
        let mut m = BreakpointMemory([390., 390., 540., 620.]);
        let half = PaneBounds::new(1299., 280., 0.56);
        m.commit(half, 300.);
        assert_eq!(m.width_for(1300., 280., 0.56), 540.);
        for w in 0..2400 {
            let b = PaneBounds::new(w as f32, 280., 0.56);
            for v in [f32::NAN, 0., 260., 350., 10000.] {
                m.commit(b, v);
                assert_eq!(m.read(b), b.clamp(v))
            }
        }
    }
    #[test]
    fn coalescing() {
        let mut h = History::default();
        h.commit("drag", 1, Some(1), 0.);
        h.commit("drag", 2, Some(1), 0.1);
        assert_eq!(h.undo().unwrap().ops, [1, 2]);
        assert!(h.undo().is_none());
        assert_eq!(h.redo().unwrap().ops, [1, 2]);
        h.commit("drag", 3, Some(1), 0.2);
        assert_eq!(h.undo().unwrap().ops, [3]);
        h.commit("new", 4, None, 0.3);
        assert!(h.redo().is_none())
    }

    #[test]
    fn width_codec_round_trip() {
        let m = BreakpointMemory([240., 390., 540., 640.5]);
        let codec = BreakpointMemory::codec();
        let raw = (codec.encode)(&m);
        let s = Slot::load(
            "w",
            BreakpointMemory([0.; 4]),
            codec,
            Some(&raw),
            Some("NaN,1,2,3"),
        )
        .unwrap();
        assert_eq!(*s.get(), m);
    }
}
