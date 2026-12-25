use crate::{Result, tape::*};
use rune::{Key, KeyEvent, Mods};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Event {
    Reply,
    Palette,
    Esc,
    Compose,
    Outside,
    DragOut,
    Blur,
    Pick,
    Filter,
    Next,
    Prev,
    Hover,
    Tab,
    Wait,
}
use Event::*;
const EVENTS: &[Event] = &[
    Reply, Palette, Esc, Compose, Outside, DragOut, Blur, Pick, Filter, Next, Prev, Hover, Tab,
    Wait,
];
// Always cover short, high-risk transitions before the random walk.
const PREFIX: &[Event] = &[
    Reply, Palette, Esc, Esc, Compose, Esc, Compose, Outside, DragOut, Blur, Pick, Filter, Esc,
    Esc, Esc, Next, Prev, Next, Filter, Hover,
];
fn generate(mut seed: u64, n: usize) -> Vec<Event> {
    (0..n)
        .map(|i| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            PREFIX
                .get(i)
                .copied()
                .unwrap_or(EVENTS[(seed >> 32) as usize % EVENTS.len()])
        })
        .collect()
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layers {
    reply: bool,
    palette: bool,
    dialog: bool,
}
impl Layers {
    fn read(rt: &Rt) -> Self {
        let s = &rt.state;
        Self {
            reply: s.reply_open,
            palette: s.palette.is_open(),
            dialog: s.dialog.is_some(),
        }
    }
    fn pop(mut self) -> Self {
        if self.dialog {
            self.dialog = false
        } else if self.palette {
            self.palette = false
        } else {
            self.reply = false
        }
        self
    }
    fn overlay(self) -> bool {
        self.palette || self.dialog
    }
}
fn failure(before: Layers, e: Event, after: Layers) -> Option<&'static str> {
    match e {
        Esc if before.pop() != after => Some("escape priority"),
        DragOut | Blur if !before.overlay() && after.dialog => {
            Some("cancelled press activated compose")
        }
        Outside if before.overlay() && after != before.pop() => Some("outside dismissal"),
        Palette if !before.dialog && before.palette == after.palette => Some("palette toggle"),
        _ if after.dialog && after.palette => Some("overlapping modal and palette"),
        _ => None,
    }
}
struct Fault {
    index: usize,
    rule: &'static str,
    detail: String,
}
fn replay(trace: &[Event]) -> Vec<Fault> {
    let mut faults = Vec::new();
    let mut rt = runtime();
    rt.frame(0.);
    for (index, &e) in trace.iter().enumerate() {
        let before = Layers::read(&rt);
        let was_editing = rt.presented_focus_key() == Some("reply-body");
        let input = match e {
            Reply => dispatch(&mut rt, Action::Char("r")),
            Compose => dispatch(&mut rt, Action::Tap("compose")),
            Palette => {
                key(&mut rt, Key::Command('k'));
                Ok(())
            }
            Esc => dispatch(&mut rt, Action::Escape),
            Outside => {
                rt.pointer_move(4., 4.);
                rt.pointer_down(4., 4.);
                rt.pointer_up(4., 4.);
                Ok(())
            }
            DragOut | Blur => dispatch(&mut rt, Action::Down("compose")).map(|()| {
                if e == Blur {
                    rt.window_focus(false);
                    rt.frame(1. / 120.);
                    rt.window_focus(true);
                    if let Some((x, y)) = rt.find("compose") {
                        rt.pointer_up(x, y)
                    }
                } else {
                    rt.pointer_move(4., 4.);
                    rt.pointer_up(4., 4.)
                }
            }),
            Pick => {
                rt.key(KeyEvent {
                    key: Key::Down,
                    mods: Mods {
                        shift: true,
                        ..Mods::NONE
                    },
                });
                Ok(())
            }
            // The bulk toolbar replaces tabs. Search still filters the selected set.
            Filter if !rt.state.list.picked.is_empty() => {
                if !rt.state.search.open {
                    key(&mut rt, Key::Text("/".into()));
                    rt.frame(1. / 120.);
                }
                rt.paste("zzzz");
                Ok(())
            }
            Filter => {
                let target = if rt.state.split.key() == "people" {
                    "tab-notices"
                } else {
                    "tab-people"
                };
                dispatch(&mut rt, Action::Tap(target))
            }
            Next | Prev | Tab => {
                key(
                    &mut rt,
                    match e {
                        Next => Key::Down,
                        Prev => Key::Up,
                        _ => Key::Tab,
                    },
                );
                Ok(())
            }
            Hover => dispatch(&mut rt, Action::Move("mail-toolbar")),
            Wait => Ok(()),
        };
        for _ in 0..if e == Wait { 36 } else { 1 } {
            rt.frame(1. / 120.);
        }
        let after = Layers::read(&rt);
        let s = &rt.state;
        let visible = s.visible();
        let stale = s.list.selected > visible.len().saturating_sub(1)
            || s.list
                .picked
                .iter()
                .any(|id| !visible.iter().any(|&i| s.threads[i].id == id));
        let mut pressed = false;
        if matches!(e, Blur | DragOut) {
            rt.visit_layout(|node| pressed |= node.pressed)
        }
        let rule = if pressed {
            Some("stale pointer capture")
        } else if input.is_err() {
            Some("missing target")
        } else if stale && e == Filter {
            Some("stale selection")
        } else if e == Esc
            && !before.overlay()
            && before == after
            && was_editing
            && rt.presented_focus_key() != Some("reply-body")
        {
            // The editor can consume the first Escape to release text focus.
            None
        } else {
            failure(before, e, after)
        };
        if let Some(rule) = rule {
            faults.push(Fault {
                index,
                rule,
                detail: format!(
                    "{before:?} → {after:?} focus={:?} input={input:?} visible={} picked={:?}",
                    rt.presented_focus_key(),
                    visible.len(),
                    s.list.picked
                ),
            });
        }
        if e == Esc && before.dialog && !after.dialog {
            for _ in 0..48 {
                rt.frame(1. / 120.);
            }
            if rt.presented_focus_key() != Some("compose") {
                faults.push(Fault {
                    index,
                    rule: "compose focus return",
                    detail: format!("got {:?}", rt.presented_focus_key()),
                });
            }
        }
    }
    faults
}
fn minimize<T: Copy>(mut trace: Vec<T>, fails: impl Fn(&[T]) -> bool) -> Vec<T> {
    let mut size = trace.len() / 2;
    while size > 0 {
        let mut i = 0;
        while i + size <= trace.len() {
            let mut candidate = trace.clone();
            candidate.drain(i..i + size);
            if fails(&candidate) {
                trace = candidate
            } else {
                i += 1
            }
        }
        size /= 2
    }
    trace
}
fn diagnose(trace: &[Event]) -> Result {
    let faults = replay(trace);
    let mut rules = std::collections::HashSet::new();
    for f in &faults {
        if !rules.insert(f.rule) {
            continue;
        }
        let small = minimize(trace[..=f.index].to_vec(), |t| {
            replay(t).iter().any(|x| x.rule == f.rule)
        });
        let tape = small
            .iter()
            .map(|e| format!("{e:?}"))
            .collect::<Vec<_>>()
            .join(",");
        eprintln!(
            "event {} {:?}: {} {}\nrepro: cargo run -p rune-ui-lab -- fuzz --trace {tape}",
            f.index, trace[f.index], f.rule, f.detail
        );
    }
    if faults.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} violations ({} distinct) in {} events",
            faults.len(),
            rules.len(),
            trace.len()
        ))
    }
}
pub fn trace(raw: &str) -> Result {
    let events = raw
        .split(',')
        .map(|name| {
            EVENTS
                .iter()
                .copied()
                .find(|e| format!("{e:?}") == name)
                .ok_or_else(|| format!("unknown event {name}"))
        })
        .collect::<Result<Vec<_>>>()?;
    diagnose(&events)
}
pub fn check(seed: u64, steps: usize) -> Result {
    println!("seed={seed} steps={steps}");
    diagnose(&generate(seed, steps))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn double_escape() {
        let empty = Layers {
            reply: false,
            palette: false,
            dialog: false,
        };
        let stack = Layers {
            reply: true,
            palette: true,
            ..empty
        };
        assert_eq!(failure(stack, Esc, empty), Some("escape priority"));
        assert_eq!(failure(stack, Esc, stack.pop()), None);
        let shrunk = minimize(vec![Wait, Reply, Wait, Palette, Tab, Esc, Wait], |events| {
            let mut stack = empty;
            for &e in events {
                match e {
                    Reply => stack.reply = true,
                    Palette => stack.palette = true,
                    Esc => return failure(stack, Esc, empty).is_some(),
                    _ => (),
                }
            }
            false
        });
        assert_eq!(shrunk, [Reply, Palette, Esc]);
    }
}
