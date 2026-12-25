//! Allocation-free state projections and deterministic clocks.
pub struct Lens<S, T> {
    pub get: fn(&S) -> &T,
    pub get_mut: fn(&mut S) -> &mut T,
}
impl<S, T> Copy for Lens<S, T> {}
impl<S, T> Clone for Lens<S, T> {
    fn clone(&self) -> Self {
        *self
    }
}
/// Project a nested field without allocating or requiring the root to be `Copy`.
///
/// ```
/// use rune_ui::{lens, PickerState};
/// struct App { language: PickerState }
/// let language = lens!(App => language);
/// let mut app = App { language: PickerState::new() };
/// (language.get_mut)(&mut app).close();
/// assert!(!(language.get)(&app).is_open());
/// ```
#[macro_export]
macro_rules! lens {
    ($root:ty => $($field:ident).+) => {
        $crate::Lens::<$root, _> {
            get: |s| &s.$($field).+,
            get_mut: |s| &mut s.$($field).+,
        }
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeReason {
    PointerPress,
    PointerDrag,
    KeyNav,
    Typeahead,
    Commit,
    Undo,
    Redo,
    Reset,
    Imperative,
    Dismiss(crate::layers::DismissReason),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change<T, R = ChangeReason> {
    pub value: T,
    pub reason: R,
    pub canceled: bool,
}
impl<T, R> Change<T, R> {
    pub fn new(value: T, reason: R) -> Self {
        Self {
            value,
            reason,
            canceled: false,
        }
    }
    pub fn cancel(&mut self) {
        self.canceled = true
    }
}

/// Absolute seconds in the host clock. No deadline means no idle polling.
pub trait Tickable {
    fn advance(&mut self, _now: f64) -> bool {
        false
    }
    fn deadline(&self) -> Option<f64> {
        None
    }
    fn tick(&mut self, now: f64, tx: &mut rune::Tx) -> bool {
        let changed = self.advance(now);
        if let Some(at) = self.deadline() {
            tx.wake_at(at)
        }
        changed
    }
}
/// Borrow disjoint fields for one poll. `tick` visits all members even when an
/// earlier member changed. Use `advance` and `deadline` for pure controllers;
/// Rune adapters such as `ToastHost` require `tick` to deliver native effects.
pub struct TickGroup<'a, const N: usize>(pub [&'a mut dyn Tickable; N]);
impl Tickable for crate::ConfirmState {
    fn advance(&mut self, now: f64) -> bool {
        self.tick(now)
    }
    fn deadline(&self) -> Option<f64> {
        match self {
            Self::Idle => None,
            Self::Armed { until } => Some(*until),
        }
    }
}
impl Tickable for crate::ToastHost {
    fn tick(&mut self, now: f64, tx: &mut rune::Tx) -> bool {
        crate::ToastHost::tick(self, now, tx)
    }
}
impl<const N: usize> Tickable for TickGroup<'_, N> {
    fn tick(&mut self, now: f64, tx: &mut rune::Tx) -> bool {
        let mut changed = false;
        for item in &mut self.0 {
            changed |= item.tick(now, tx);
        }
        changed
    }
    fn advance(&mut self, now: f64) -> bool {
        let mut changed = false;
        for item in &mut self.0 {
            changed |= item.advance(now)
        }
        changed
    }
    fn deadline(&self) -> Option<f64> {
        self.0.iter().filter_map(|x| x.deadline()).min_by(f64::total_cmp)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_without_copy_bounds() {
        struct App {
            inner: Inner,
        }
        struct Inner {
            name: String,
        }
        let mut s = App {
            inner: Inner { name: String::new() },
        };
        let l = lens!(App=>inner.name);
        let other = l;
        (l.get_mut)(&mut s).push('a');
        assert_eq!((other.get)(&s), "a");
        let mut c = Change::new(5, ChangeReason::Reset);
        c.cancel();
        assert!(c.canceled)
    }
    #[test]
    fn ticks_every_member() {
        struct Clock(Option<f64>);
        impl Tickable for Clock {
            fn deadline(&self) -> Option<f64> {
                self.0
            }
            fn advance(&mut self, t: f64) -> bool {
                if self.0.is_some_and(|x| x <= t) {
                    self.0 = None;
                    true
                } else {
                    false
                }
            }
        }
        let (mut a, mut b) = (Clock(Some(3.)), Clock(Some(2.)));
        let mut g = TickGroup([&mut a, &mut b]);
        assert_eq!(g.deadline(), Some(2.));
        assert!(g.advance(3.));
        assert_eq!(g.deadline(), None)
    }
}
