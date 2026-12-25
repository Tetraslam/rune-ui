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
    fn write(&mut self, key: &str, value: Option<&str>) -> impl Future<Output = Result<(), Self::Error>> + Send;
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
        Receipt { save: self, result }
    }
}
#[derive(Debug)]
#[must_use = "acknowledge this receipt before dispatching another write"]
pub struct Receipt<E> {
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
        let value = [env, disk]
            .into_iter()
            .flatten()
            .find_map(|s| (codec.decode)(s).and_then(codec.normalize))
            .unwrap_or_else(|| default.clone());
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
        })
    }
    pub fn get(&self) -> &T {
        &self.value
    }
    pub fn is_default(&self) -> bool {
        self.value == self.default
    }
    pub fn dirty(&self) -> bool {
        self.flight.is_some() || self.due.is_some() || self.ready
    }
    pub fn set(&mut self, next: T, now: f64) -> bool {
        let Some(next) = (self.codec.normalize)(next) else {
            return false;
        };
        if next == self.value {
            return false;
        }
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
        let Receipt { save, result } = receipt;
        if save.key != self.key || self.flight != Some(save.revision) {
            return result.map(|_| false);
        }
        self.flight = None;
        if result.is_err() && save.revision == self.revision {
            self.due = Some(now + self.debounce.max(0.35))
        }
        result.map(|_| save.revision == self.revision)
    }
}
impl<T> Tickable for Slot<T> {
    fn advance(&mut self, now: f64) -> bool {
        if self.due.take_if(|t| now >= *t).is_some() {
            self.ready = true;
            true
        } else {
            false
        }
    }
    fn deadline(&self) -> Option<f64> {
        self.due
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Breakpoint {
    Compact,
    Half,
    Full,
    Ultrawide,
}
impl Breakpoint {
    pub fn of(w: f32) -> Self {
        if w < 800. {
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
}
impl<Op> Default for History<Op> {
    fn default() -> Self {
        Self {
            entries: vec![],
            cursor: 0,
            window: 0.4,
            boundary: false,
        }
    }
}
impl<Op> History<Op> {
    pub fn commit(&mut self, label: impl Into<String>, op: Op, key: Option<u64>, now: f64) {
        self.entries.truncate(self.cursor);
        if !self.boundary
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
        self.cursor += 1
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
        assert_eq!(*Slot::load("k", 1, codec(), Some("3"), Some("-1")).unwrap().get(), 3);
        assert_eq!(*Slot::load("k", 1, codec(), Some("bad"), None).unwrap().get(), 1);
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
        let s = Slot::load("w", BreakpointMemory([0.; 4]), codec, Some(&raw), Some("NaN,1,2,3")).unwrap();
        assert_eq!(*s.get(), m);
    }
}
