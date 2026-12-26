use super::*;
pub const LANES: [&str; 4] = ["Backlog", "Doing", "Review", "Done"];
pub const PRIORITIES: [&str; 4] = ["Urgent", "High", "Medium", "Low"];
pub const OWNERS: [&str; 4] = ["MK", "TR", "AS", "WL"];
pub const POINTS: [usize; 5] = [1, 2, 3, 5, 8];
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub id: usize,
    pub title: String,
    pub lane: usize,
    pub priority: usize,
    pub points: usize,
    pub owner: &'static str,
    pub labels: Vec<String>,
    pub notes: &'static str,
}
impl Issue {
    pub fn key(&self) -> String {
        format!("RUN-{}", self.id)
    }
}
pub(super) fn seed() -> Vec<Issue> {
    [
 (412,"Pool descriptor sets",0,1,5,"MK","vulkan","Reuse per-frame pools after the submission fence signals. Track peak descriptor count on Intel Xe."),
 (416,"Bound atlas growth by evicting cold glyphs",0,2,3,"AS","perf","Evict cold glyph pages before allocating another texture. Preserve pinned fallback glyphs."),
 (423,"Announce focus changes",0,1,3,"WL","a11y","Send one focus event after layout resolves the active row. Check Orca output under rapid navigation."),
 (425,"Snap fractional insets",0,3,2,"TR","layout","Round shared edges once at 1.25× scale to avoid seams between split panes."),
 (418,"Fix present jitter",1,0,8,"TR","vulkan perf","Pace FIFO presents against the last vblank. Keep p99 frame time below 8.33 ms during resize on Intel Xe."),
 (419,"Batch clip masks",1,1,5,"MK","shader","Group adjacent masks by stencil reference. Preserve draw order across translucent layers."),
 (421,"Cache shaped runs",1,2,3,"AS","layout","Invalidate on font fallback or variation changes. Measure warm layout with mixed RTL text."),
 (427,"Trace missed frames",1,3,2,"WL","perf","Record the submit and present timestamps for frames over budget in the trace ring."),
 (414,"Fence image reuse",2,0,5,"MK","vulkan","Wait on the acquisition semaphore before reusing swapchain images after a resize."),
 (417,"Linearize mask edges",2,1,2,"AS","shader","Decode coverage before premultiplication. Compare grayscale ramps on both surface formats."),
 (424,"Restore grid focus after filtering rows",2,2,3,"WL","a11y","Return to the nearest visible cell when a filter removes the active row."),
 (422,"Trim staging copies",3,1,5,"TR","perf","Upload dirty tiles only. Confirmed a 38% reduction in PCIe traffic on the gallery trace."),
 (411,"Validate SPIR-V",3,2,3,"MK","shader","Validate generated modules against Vulkan 1.3 in CI before packaging the pipeline cache."),
 (413,"Align text baselines",3,3,2,"AS","layout","Resolve the first baseline from ascent and leading before snapping the row to device pixels."),
 (415,"Expose slider units",3,2,1,"WL","a11y","Report units alongside the rounded value in the platform accessibility tree."),
 ].into_iter().map(|(id,title,lane,priority,points,owner,tags,notes)|Issue{id,title:title.into(),lane,priority,points,owner,labels:tags.split_whitespace().map(String::from).collect(),notes}).collect()
}
#[derive(Clone, PartialEq)]
pub(super) struct Cycle {
    pub issues: Vec<Issue>,
    pub active: Option<usize>,
    pub lane: usize,
}
pub(super) struct Change(pub Cycle, pub Cycle);
impl Deck {
    pub fn issues(&self) -> &[Issue] {
        &self.cycle.issues
    }
    pub fn selected(&self) -> Option<&Issue> {
        self.issues()
            .iter()
            .find(|i| Some(i.id) == self.cycle.active)
    }
    pub fn target(&self) -> Option<usize> {
        self.drag.and_then(|d| d.1)
    }
    pub fn visible(&self) -> impl Iterator<Item = &Issue> {
        let q = self.search.query().trim().to_lowercase();
        self.issues().iter().filter(move |i| {
            (match self.filter {
                "Urgent" => i.priority == 0,
                "High" => i.priority == 1,
                "Open" => i.lane != 3,
                _ => true,
            }) && (self.label.is_empty() || i.labels.contains(&self.label))
                && (q.is_empty()
                    || [&i.key(), &i.title, i.owner, i.notes]
                        .into_iter()
                        .chain(i.labels.iter().map(String::as_str))
                        .any(|v| v.to_lowercase().contains(&q)))
        })
    }
    pub(super) fn select(&mut self, id: Option<usize>) {
        self.cycle.active = id;
        if let Some(i) = self.selected() {
            let (lane, title, tags, points) = (i.lane, i.title.clone(), i.labels.clone(), i.points);
            self.cycle.lane = lane;
            self.title = InlineEdit::new(title);
            self.tags = TagInput::new(tags);
            self.points = estimate(points);
        }
    }
    pub(super) fn reconcile(&mut self) {
        let next = self
            .visible()
            .min_by_key(|i| {
                (
                    Some(i.id) != self.cycle.active,
                    i.lane != self.cycle.lane,
                    i.lane,
                )
            })
            .map(|i| i.id);
        if next != self.cycle.active {
            self.select(next)
        }
    }
    pub(super) fn record(&mut self, before: Cycle, label: &str, tx: &Tx) {
        if self.cycle.issues != before.issues {
            self.reconcile();
            self.history
                .commit(label, Change(before, self.cycle.clone()), None, tx.clock())
        }
    }
    pub(super) fn edit(&mut self, label: &str, tx: &Tx, f: impl FnOnce(&mut Issue)) {
        let before = self.cycle.clone();
        if let Some(i) = self
            .cycle
            .issues
            .iter_mut()
            .find(|i| Some(i.id) == self.cycle.active)
        {
            f(i);
            self.record(before, label, tx)
        }
    }
    pub(super) fn replay(&mut self, redo: bool, tx: &mut Tx) {
        let e = if redo {
            self.history.redo()
        } else {
            self.history.undo()
        };
        if let Some(e) = e {
            let c = &e.ops[0];
            self.cycle = if redo { &c.1 } else { &c.0 }.clone();
            self.select(self.cycle.active);
            self.reconcile();
            self.focus(tx)
        }
    }
    pub(super) fn focus(&self, tx: &mut Tx) {
        if let Some(i) = self.selected() {
            tx.focus_when_shown(i.key(), true);
            tx.scroll_center(i.key())
        } else {
            tx.focus_when_shown(format!("lane-{}", self.cycle.lane), true)
        }
    }
    pub(super) fn move_to(&mut self, lane: usize, tx: &mut Tx) {
        if lane >= 4 || lane == self.cycle.lane {
            return;
        }
        let before = self.cycle.clone();
        if let Some(at) = self
            .issues()
            .iter()
            .position(|i| Some(i.id) == self.cycle.active)
        {
            let mut i = self.cycle.issues.remove(at);
            i.lane = lane;
            self.cycle.issues.push(i);
            self.cycle.lane = lane;
            self.record(before, "Move issue", tx);
            self.focus(tx)
        }
    }
    pub(super) fn navigate(&mut self, h: isize, v: isize, shift: bool, tx: &mut Tx) {
        let lane = self.cycle.lane.saturating_add_signed(h).min(3);
        if shift && h != 0 {
            return self.move_to(lane, tx);
        }
        let ids = |lane| {
            self.visible()
                .filter(|i| i.lane == lane)
                .map(|i| i.id)
                .collect::<Vec<_>>()
        };
        let old = ids(self.cycle.lane);
        let row = old
            .iter()
            .position(|id| Some(*id) == self.cycle.active)
            .unwrap_or_default();
        let next = ids(lane);
        let index = row
            .saturating_add_signed(v)
            .min(next.len().saturating_sub(1));
        let id = next.get(index).copied();
        if shift {
            if let (Some(a), Some(b)) = (
                self.issues()
                    .iter()
                    .position(|i| Some(i.id) == self.cycle.active),
                self.issues().iter().position(|i| Some(i.id) == id),
            ) {
                let before = self.cycle.clone();
                self.cycle.issues.swap(a, b);
                self.record(before, "Reorder issue", tx)
            }
        } else {
            self.cycle.lane = lane;
            self.select(id)
        }
        self.focus(tx)
    }
    pub(super) fn add(&mut self, copy: bool, tx: &mut Tx) {
        let before = self.cycle.clone();
        let id = self.next;
        let mut issue = if copy {
            let Some(mut i) = self.selected().cloned() else {
                return;
            };
            i.title.push_str(" (copy)");
            i
        } else {
            let title = self.draft.text.trim();
            if title.is_empty() {
                return;
            }
            Issue {
                id,
                title: title.into(),
                lane: self.cycle.lane,
                priority: 2,
                points: 1,
                owner: "TR",
                labels: vec![],
                notes: "No technical notes yet.",
            }
        };
        issue.id = id;
        self.next += 1;
        self.cycle.issues.push(issue);
        if !self.visible().any(|i| i.id == id) {
            self.clear()
        }
        self.select(Some(id));
        self.record(before, "Create issue", tx);
        self.overlay = Overlay::None;
        self.focus(tx)
    }
}
