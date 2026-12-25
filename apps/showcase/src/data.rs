//! What the specimen app holds: a week of a small forecasting lab's correspondence, and the
//! training runs they are writing to each other about. The two tell one story, so a direction
//! is judged on prose, figures and a chart that belong together.

/// Which list a thread lives in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mailbox {
    Inbox,
    Drafts,
    Sent,
    Archive,
}

impl Mailbox {
    pub const ALL: [Mailbox; 4] = [Self::Inbox, Self::Drafts, Self::Sent, Self::Archive];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Inbox => "inbox",
            Self::Drafts => "drafts",
            Self::Sent => "sent",
            Self::Archive => "archive",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Inbox => "Inbox",
            Self::Drafts => "Drafts",
            Self::Sent => "Sent",
            Self::Archive => "Archive",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct File {
    pub name: &'static str,
    pub size: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Message {
    pub from: &'static str,
    pub when: &'static str,
    pub body: &'static str,
    pub files: &'static [File],
    pub unread: bool,
}

#[derive(Clone, Debug)]
pub struct Thread {
    pub id: &'static str,
    pub mailbox: Mailbox,
    pub day: &'static str,
    pub sender: &'static str,
    pub subject: &'static str,
    pub snippet: &'static str,
    pub time: &'static str,
    /// Sent by a system, not a person.
    pub notice: bool,
    pub unread: bool,
    pub messages: Vec<Message>,
}

impl Thread {
    pub fn has_files(&self) -> bool {
        self.messages.iter().any(|m| !m.files.is_empty())
    }

    /// Everyone who wrote, first names, in the order they first spoke.
    pub fn people(&self) -> Vec<&'static str> {
        let mut seen: Vec<&'static str> = Vec::new();
        for m in &self.messages {
            let first = m.from.split(' ').next().unwrap_or(m.from);
            if !seen.contains(&first) {
                seen.push(first);
            }
        }
        seen
    }
}

const fn msg(from: &'static str, when: &'static str, body: &'static str) -> Message {
    Message { from, when, body, files: &[], unread: false }
}

/// A thread of one message, which is most of them.
#[allow(clippy::too_many_arguments)]
fn one(
    id: &'static str,
    mailbox: Mailbox,
    day: &'static str,
    sender: &'static str,
    subject: &'static str,
    snippet: &'static str,
    time: &'static str,
    body: &'static str,
) -> Thread {
    Thread {
        id,
        mailbox,
        day,
        sender,
        subject,
        snippet,
        time,
        notice: false,
        unread: false,
        messages: vec![msg(sender, time, body)],
    }
}

pub fn threads() -> Vec<Thread> {
    use Mailbox::{Archive, Drafts, Inbox, Sent};
    let mut all = vec![
        Thread {
            id: "skill",
            mailbox: Inbox,
            day: "Today",
            sender: "Maya Okafor",
            subject: "72-hour skill dropped after the bathymetry update",
            snippet: "Do that. I'll hold the tag until it's in.",
            time: "14:22",
            notice: false,
            unread: true,
            messages: vec![
                Message {
                    from: "Maya Okafor",
                    when: "13:48",
                    body: "The 72-hour skill on v0.9.3 is worse than v0.9.2 by 1.4 cm RMSE, averaged over the 41 gauges. I reran both from the same checkpoints to be sure, and the gap holds.\n\nIt is not spread evenly. The twelve estuary gauges account for nearly all of it. Open-coast stations moved by less than a millimetre either way.\n\nThe only thing that changed between the two is the bathymetry. The new grid is better offshore, but it smooths the channels, and I think the model is now sending the tide up a river that is three metres too shallow.",
                    files: &[File { name: "skill-by-station.csv", size: "18 KB" }],
                    unread: false,
                },
                msg(
                    "Tomás Herrera",
                    "14:03",
                    "That fits what I saw when I regridded. The 30 arc-second product averages straight across the channel at Delaware Bay and again at the Hudson.\n\nWe could keep the new grid offshore and burn the old channel depths back in below the 10 m contour. It is about a day of work, plus a rebuild of the shards.",
                ),
                Message {
                    from: "Maya Okafor",
                    when: "14:22",
                    body: "Do that. I'll hold the v0.9.3 tag until it's in, and I'll rerun the estuary subset first so we know within the hour rather than tomorrow.",
                    files: &[],
                    unread: true,
                },
            ],
        },
        Thread {
            unread: true,
            ..one(
                "rack",
                Inbox,
                "Today",
                "Jonas Lindqvist",
                "Rack 3 can take two more nodes, not four",
                "Facilities can give us 18 kW on the B feed. Four nodes would need 24.",
                "13:05",
                "Facilities can give us 18 kW on the B feed. Four nodes would need 24, and they will not go over the breaker rating even for a week.\n\nTwo nodes fit today. The other two wait for the panel upgrade in February, or go in rack 5 if someone is willing to move the storage shelf.",
            )
        },
        Thread {
            id: "ablations",
            mailbox: Inbox,
            day: "Today",
            sender: "Priya Raman",
            subject: "Section 4 draft, ablations",
            snippet: "I cut the table to the three rows that carry the argument.",
            time: "11:40",
            notice: false,
            unread: false,
            messages: vec![
                msg("Priya Raman", "Mon 16:10", "First pass at section 4 is in the shared folder. The ablation table has nine rows and I think that is six too many."),
                msg("Wen Li", "Mon 17:32", "Keep river discharge, tidal constituents and the ensemble head. Everything else moves the number by less than its own noise."),
                msg("Maya Okafor", "Tue 09:05", "Agree with Wen. Put the other six in the appendix so reviewer 2 can find them."),
                msg("Priya Raman", "Tue 18:44", "Done, and the paragraph under the table is half as long for it."),
                Message {
                    from: "Priya Raman",
                    when: "11:40",
                    body: "I cut the table to the three rows that carry the argument. New draft attached. The figure caption still says nine.",
                    files: &[File { name: "section-4-v3.pdf", size: "412 KB" }],
                    unread: false,
                },
            ],
        },
        Thread {
            unread: true,
            ..one(
                "shards",
                Inbox,
                "Today",
                "Tomás Herrera",
                "Regridding changes the cached shards",
                "Anything cached before Monday has the old land mask. I'd rebuild rather than patch.",
                "10:12",
                "Anything cached before Monday has the old land mask. I'd rebuild rather than patch: it is four hours on the big node and then nobody has to remember which shards are which.",
            )
        },
        one(
            "reading",
            Inbox,
            "Today",
            "Wen Li",
            "Reading group on Thursday",
            "Chapter 6, on ensemble spread. I'll bring the two figures worth arguing about.",
            "09:31",
            "Chapter 6, on ensemble spread. I'll bring the two figures worth arguing about. Room 2, four o'clock, and there will be the good biscuits.",
        ),
        one(
            "ines",
            Inbox,
            "Yesterday",
            "Sam Adeyemi",
            "Ines said yes",
            "She starts on the 11th. I've asked for the desk by the window.",
            "17:48",
            "She starts on the 11th. I've asked for the desk by the window and a laptop that is not the one with the sticky trackpad.",
        ),
        Thread {
            messages: vec![Message {
                from: "Hana Sato",
                when: "15:20",
                body: "Same rate as last quarter. Due on the 15th. The reservation covers eight nodes through March; anything above that is billed on demand.",
                files: &[File { name: "invoice-2217.pdf", size: "96 KB" }],
                unread: false,
            }],
            ..one(
                "invoice",
                Inbox,
                "Yesterday",
                "Hana Sato",
                "Invoice 2217, compute reservation for Q1",
                "Same rate as last quarter. Due on the 15th.",
                "15:20",
                "",
            )
        },
        Thread {
            notice: true,
            ..one(
                "gauge",
                Inbox,
                "Yesterday",
                "Port Authority data desk",
                "Gauge 8443970 is reporting again",
                "Back as of 06:00 UTC. Readings from the outage are flagged, not filled.",
                "11:02",
                "The Boston gauge (8443970) is reporting again as of 06:00 UTC. Readings from the outage, 19 December 22:00 to 22 December 06:00, are flagged and have not been filled.",
            )
        },
        one(
            "loader",
            Inbox,
            "Yesterday",
            "Maya Okafor",
            "Who owns the data loader now?",
            "I can take it until Ines is settled, if Tomás hands over the tests.",
            "10:15",
            "I can take it until Ines is settled, if Tomás hands over the tests. After that it should be hers; it is the fastest way to learn where everything is.",
        ),
        one(
            "cooling",
            Inbox,
            "Yesterday",
            "Jonas Lindqvist",
            "Cooling loop maintenance, Saturday 07:00",
            "Two hours. Anything still running at 06:45 is checkpointed and paused.",
            "08:40",
            "Two hours. Anything still running at 06:45 is checkpointed and paused, and resumed when the loop is back at pressure.",
        ),
        one(
            "camera",
            Inbox,
            "Earlier this week",
            "Priya Raman",
            "Camera-ready checklist",
            "The limit is nine pages plus references. We are at nine and a third.",
            "Mon",
            "The limit is nine pages plus references. We are at nine and a third. Figure 5 can lose its right-hand panel without losing the point.",
        ),
        one(
            "visit",
            Inbox,
            "Earlier this week",
            "Elif Demir",
            "Visiting on the 9th",
            "I can give the surge talk at two if the room is free.",
            "Mon",
            "I can give the surge talk at two if the room is free. I would also like half an hour with whoever maintains the gauge quality control.",
        ),
        one(
            "tuesday",
            Inbox,
            "Earlier this week",
            "Tomás Herrera",
            "What happened to Tuesday's run",
            "Preempted at step 31,200, and the resume picked up the wrong optimizer state.",
            "Mon",
            "The scheduler preempted it at step 31,200, and the resume picked up the optimizer state from the checkpoint before. Two hundred steps later the loss was not a number.\n\nThe fix is one line. The lesson is that the resume path had no test.",
        ),
        Thread {
            messages: vec![Message {
                from: "Wen Li",
                when: "Sun",
                body: "Photos attached, in order. The third one is the dependency graph we argued about.",
                files: &[
                    File { name: "board-1.jpg", size: "2.1 MB" },
                    File { name: "board-2.jpg", size: "1.9 MB" },
                    File { name: "board-3.jpg", size: "2.4 MB" },
                ],
                unread: false,
            }],
            ..one(
                "boards",
                Inbox,
                "Earlier this week",
                "Wen Li",
                "Whiteboards from planning day",
                "Photos attached, in order. The third is the dependency graph we argued about.",
                "Sun",
                "",
            )
        },
        Thread {
            notice: true,
            ..one(
                "nightly",
                Inbox,
                "Earlier this week",
                "Nightly evaluation",
                "3 of 41 stations moved by more than a centimetre",
                "Estuary gauges again. The full table is inside.",
                "Sun",
                "Three stations moved by more than a centimetre against last night: Philadelphia (+2.3), Albany (+1.8), Wilmington (+1.2). The other 38 are within half a centimetre.",
            )
        },
        one(
            "travel",
            Inbox,
            "Earlier this week",
            "Sam Adeyemi",
            "Travel for the workshop",
            "Flights are booked for four. Wen, yours is the early one.",
            "Sat",
            "Flights are booked for four. Wen, yours is the early one, because you said you wanted the morning session.",
        ),
        one(
            "dock",
            Inbox,
            "Last week",
            "Dana Whitfield",
            "Loading dock access on Friday",
            "The nodes arrive between ten and noon. Someone needs to sign.",
            "18 Dec",
            "The nodes arrive between ten and noon. Someone from the lab needs to be at the dock to sign, and the pallet jack is booked until eleven.",
        ),
        one(
            "expenses",
            Inbox,
            "Last week",
            "Hana Sato",
            "Expense reports close on the 20th",
            "Anything after that waits for January.",
            "17 Dec",
            "Anything after that waits for January. Receipts as photos are fine.",
        ),
        Thread {
            messages: vec![Message {
                from: "Elif Demir",
                when: "16 Dec",
                body: "My notes on the gauge quality control, as promised. The spike filter is too eager during storms, which is exactly when you want the spikes.",
                files: &[File { name: "gauge-qc-notes.pdf", size: "240 KB" }],
                unread: false,
            }],
            ..one(
                "qc",
                Inbox,
                "Last week",
                "Elif Demir",
                "Tide-gauge quality control notes",
                "The spike filter is too eager during storms, which is when you want the spikes.",
                "16 Dec",
                "",
            )
        },
        one(
            "reviewer",
            Inbox,
            "Last week",
            "Priya Raman",
            "Reviewer 2 has a point",
            "The comparison to the persistence baseline should come first.",
            "15 Dec",
            "The comparison to the persistence baseline should come first. If we cannot beat yesterday's water level at six hours, nothing after that paragraph matters.",
        ),
        Thread {
            notice: true,
            ..one(
                "reservation",
                Inbox,
                "Last week",
                "Compute scheduler",
                "Reservation renewed through 31 March",
                "Eight nodes. The preemption policy is unchanged.",
                "15 Dec",
                "Eight nodes, renewed through 31 March. The preemption policy is unchanged: jobs above the reservation can be paused with five minutes of notice.",
            )
        },
        one(
            "psu",
            Inbox,
            "Last week",
            "Jonas Lindqvist",
            "The spare power supply arrived",
            "It is on the shelf above rack 1, labelled.",
            "14 Dec",
            "It is on the shelf above rack 1, labelled, with the receipt taped to the box.",
        ),
        one("tides", Inbox, "Last week", "Maya Okafor", "Spring tide observations", "Station 4 is back online.", "14 Dec", "Station 4 is back online. We have a week of overlapping observations from both gauges."),
        one("pier", Inbox, "Last week", "Tomás Vega", "Access to the south pier", "The gate opens at six.", "13 Dec", "The gate opens at six. Ask for Jo at the harbour office and bring your visitor pass."),
        one("floats", Inbox, "Last week", "Elif Demir", "Drifter locations", "All six floats reported overnight.", "13 Dec", "All six floats reported overnight. Two are already well outside the estuary."),
        one("room", Inbox, "Last week", "Priya Raman", "Friday reading group", "We have the library until noon.", "12 Dec", "We have the library until noon. I left the papers by the door."),
        // Other mailboxes, enough to be worth opening.
        one(
            "draft-elif",
            Drafts,
            "Today",
            "Elif Demir",
            "Re: Visiting on the 9th",
            "Two o'clock works. Room 2 holds twelve, so",
            "12:10",
            "Two o'clock works. Room 2 holds twelve, so",
        ),
        one(
            "sent-jonas",
            Sent,
            "Today",
            "Jonas Lindqvist",
            "Re: Rack 3 can take two more nodes, not four",
            "Two now, then. I'd rather not move the storage shelf.",
            "13:20",
            "Two now, then. I'd rather not move the storage shelf while the reservation is this tight.",
        ),
        one(
            "sent-hana",
            Sent,
            "Yesterday",
            "Hana Sato",
            "Re: Invoice 2217, compute reservation for Q1",
            "Approved. Thank you for chasing the rate.",
            "15:41",
            "Approved. Thank you for chasing the rate.",
        ),
        one(
            "sent-priya",
            Sent,
            "Earlier this week",
            "Priya Raman",
            "Re: Camera-ready checklist",
            "Lose the right-hand panel. The left one makes the case alone.",
            "Mon",
            "Lose the right-hand panel. The left one makes the case alone.",
        ),
        one(
            "arch-lease",
            Archive,
            "Last week",
            "Dana Whitfield",
            "Lease renewal, signed copy",
            "Countersigned and attached for your records.",
            "12 Dec",
            "Countersigned and attached for your records.",
        ),
        one(
            "arch-workshop",
            Archive,
            "Last week",
            "Workshop committee",
            "Your submission was accepted",
            "Camera-ready copy is due on 8 January.",
            "11 Dec",
            "Your submission was accepted for a talk. Camera-ready copy is due on 8 January.",
        ),
    ];
    for t in &mut all {
        if let (true, Some(last)) = (t.unread, t.messages.last_mut()) {
            last.unread = true;
        }
    }
    all
}

/// How a run ended, or that it has not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    /// Still training: the step it is on.
    Running { step: u32 },
    Finished,
    /// Stopped by a fault at this step.
    Diverged { step: u32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub id: &'static str,
    pub change: &'static str,
    pub outcome: Outcome,
    pub steps: u32,
    /// 72-hour RMSE in centimetres over all gauges; absent until a run finishes.
    pub rmse: Option<f32>,
    pub wall: &'static str,
    pub started: &'static str,
    /// Seeds the shape of the run's loss curve.
    pub seed: u32,
    /// Where the curve settles, relative to the baseline's 1.0.
    pub floor: f32,
}

pub const BASELINE: &str = "v0.9.2";
pub const BASELINE_RMSE: f32 = 8.4;

pub const RUNS: [Run; 19] = [
    Run { id: "channel-burn-a", change: "Old depths below 10 m", outcome: Outcome::Running { step: 18_400 }, steps: 30_000, rmse: None, wall: "5 h 12 m", started: "Today 09:40", seed: 11, floor: 0.97 },
    Run { id: "v0.9.3-bathy30", change: "30 arc-second bathymetry", outcome: Outcome::Finished, steps: 30_000, rmse: Some(9.8), wall: "8 h 31 m", started: "Mon 21:15", seed: 3, floor: 1.16 },
    Run { id: "tues-resume", change: "Resumed after preemption", outcome: Outcome::Diverged { step: 31_412 }, steps: 40_000, rmse: None, wall: "9 h 02 m", started: "Tue 08:05", seed: 29, floor: 1.0 },
    Run { id: "tide-harm-37", change: "37 tidal constituents as input", outcome: Outcome::Finished, steps: 30_000, rmse: Some(7.9), wall: "8 h 44 m", started: "19 Dec", seed: 7, floor: 0.94 },
    Run { id: "ens-16", change: "16-member ensemble head", outcome: Outcome::Finished, steps: 30_000, rmse: Some(8.1), wall: "11 h 20 m", started: "18 Dec", seed: 13, floor: 0.96 },
    Run { id: "no-river", change: "Removed river discharge", outcome: Outcome::Finished, steps: 30_000, rmse: Some(9.1), wall: "8 h 19 m", started: "17 Dec", seed: 17, floor: 1.08 },
    Run { id: "wind-stress-cd", change: "Drag cap: 2.5e-3", outcome: Outcome::Finished, steps: 30_000, rmse: Some(8.3), wall: "8 h 25 m", started: "16 Dec", seed: 19, floor: 0.99 },
    Run { id: "mask-v2", change: "New land mask", outcome: Outcome::Finished, steps: 30_000, rmse: Some(8.4), wall: "8 h 30 m", started: "15 Dec", seed: 23, floor: 1.0 },
    Run { id: BASELINE, change: "Baseline", outcome: Outcome::Finished, steps: 30_000, rmse: Some(BASELINE_RMSE), wall: "8 h 27 m", started: "14 Dec", seed: 1, floor: 1.0 },
    Run { id: "lr-warmup-4k", change: "Warmup: 1k → 4k steps", outcome: Outcome::Finished, steps: 30_000, rmse: Some(8.5), wall: "8 h 28 m", started: "12 Dec", seed: 31, floor: 1.01 },
    Run { id: "batch-96", change: "Batch 96, same schedule", outcome: Outcome::Finished, steps: 30_000, rmse: Some(8.6), wall: "6 h 51 m", started: "11 Dec", seed: 37, floor: 1.02 },
    Run { id: "lead-120", change: "120 h training, 72 h score", outcome: Outcome::Finished, steps: 36_000, rmse: Some(8.8), wall: "12 h 06 m", started: "10 Dec", seed: 41, floor: 1.05 },
    Run { id: "surge-loss-w2", change: "2× surge residual weight", outcome: Outcome::Finished, steps: 30_000, rmse: Some(8.2), wall: "8 h 33 m", started: "9 Dec", seed: 43, floor: 0.98 },
    Run { id: "sst-input", change: "Added sea surface temperature", outcome: Outcome::Finished, steps: 30_000, rmse: Some(8.4), wall: "8 h 52 m", started: "8 Dec", seed: 53, floor: 1.0 },
    Run { id: "gauge-dropout", change: "10% random gauge dropout", outcome: Outcome::Finished, steps: 30_000, rmse: Some(8.0), wall: "8 h 29 m", started: "7 Dec", seed: 59, floor: 0.95 },
    Run { id: "depth-48", change: "48 layers instead of 32", outcome: Outcome::Finished, steps: 30_000, rmse: Some(8.3), wall: "13 h 14 m", started: "5 Dec", seed: 61, floor: 0.99 },
    Run { id: "no-pressure", change: "Removed sea-level pressure", outcome: Outcome::Finished, steps: 30_000, rmse: Some(11.2), wall: "8 h 16 m", started: "4 Dec", seed: 67, floor: 1.33 },
    Run { id: "obs-6h", change: "Observations: 1 h → 6 h", outcome: Outcome::Finished, steps: 30_000, rmse: Some(9.4), wall: "5 h 03 m", started: "3 Dec", seed: 71, floor: 1.12 },
    Run { id: "v0.9.1", change: "Previous release", outcome: Outcome::Finished, steps: 24_000, rmse: Some(8.9), wall: "6 h 40 m", started: "2 Dec", seed: 47, floor: 1.06 },
];

impl Run {
    /// Difference from the baseline in centimetres; the baseline itself has none.
    pub fn delta(&self) -> Option<f32> {
        if self.id == BASELINE { None } else { self.rmse.map(|r| r - BASELINE_RMSE) }
    }

    /// How far through its schedule the run is, `0.0..=1.0`.
    pub fn progress(&self) -> f32 {
        match self.outcome {
            Outcome::Running { step } | Outcome::Diverged { step } => (step as f32 / self.steps as f32).min(1.0),
            Outcome::Finished => 1.0,
        }
    }

    /// Validation RMSE at `n` evenly spaced points of the schedule, in centimetres. A smooth
    /// decay to the run's floor with a little seeded wander; a diverged run climbs at the end.
    pub fn curve(&self, n: usize) -> Vec<f32> {
        let shown = ((n as f32) * self.progress()).round().max(2.0) as usize;
        let mut state = self.seed.wrapping_mul(2_654_435_761).max(1);
        let mut noise = move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state % 1000) as f32 / 1000.0 - 0.5
        };
        let floor = BASELINE_RMSE * self.floor;
        (0..shown.min(n))
            .map(|i| {
                let t = i as f32 / (n - 1).max(1) as f32;
                let decay = floor + (31.0 - floor) * (-5.2 * t).exp();
                let wander = noise() * 0.5 * (1.0 - 0.6 * t);
                let fault = match self.outcome {
                    Outcome::Diverged { .. } if i + 3 >= shown => 4.0 * (i + 4 - shown) as f32 * (i + 4 - shown) as f32,
                    _ => 0.0,
                };
                decay + wander + fault
            })
            .enumerate()
            // A finished run ends on the figure the table gives for it, exactly.
            .map(|(i, v)| match (self.outcome, self.rmse) {
                (Outcome::Finished, Some(rmse)) if i + 1 == n => rmse,
                (Outcome::Finished, Some(rmse)) if i + 4 >= n => rmse + (v - floor) * 0.5,
                _ => v,
            })
            .collect()
    }
}

/// How far `run`'s validation error stands from the baseline's at each point of the schedule,
/// in centimetres: above zero is worse. The gap opens as the two runs settle to their own
/// floors. A diverged run leaves the scale and is held at its top.
pub fn against_baseline(run: &Run, n: usize) -> Vec<f32> {
    let shown = ((n as f32) * run.progress()).round().max(2.0) as usize;
    let settled = BASELINE_RMSE * (run.floor - 1.0);
    let mut state = run.seed.wrapping_mul(747_796_405).max(1);
    let mut wander = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        ((state % 1000) as f32 / 1000.0 - 0.5) * 0.12
    };
    (0..shown.min(n))
        .map(|i| {
            let t = i as f32 / (n - 1).max(1) as f32;
            let gap = settled * (1.0 - (-4.0 * t).exp()) + if run.id == BASELINE { 0.0 } else { wander() };
            let fault = match run.outcome {
                Outcome::Diverged { .. } if i + 3 >= shown => GAP_RANGE.1,
                _ => 0.0,
            };
            (gap + fault).clamp(GAP_RANGE.0, GAP_RANGE.1)
        })
        .collect()
}

/// The scale the gap to the baseline is drawn on, in centimetres.
pub const GAP_RANGE: (f32, f32) = (-1.0, 1.6);

/// `30000` as `30,000`.
pub fn thousands(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// A difference in centimetres with its sign, or a dash for none.
pub fn signed(delta: Option<f32>) -> String {
    match delta {
        None => "–".to_owned(),
        Some(d) if d.abs() < 0.05 => "0.0".to_owned(),
        Some(d) if d > 0.0 => format!("+{d:.1}"),
        Some(d) => format!("\u{2212}{:.1}", d.abs()),
    }
}

/// RMSE by station group for the report, `(group, gauges, baseline, this run)`.
pub fn station_groups(run: &Run) -> Option<[(&'static str, u32, f32, f32); 3]> {
    let total = run.rmse?;
    // The open coast barely moves between runs; the estuaries carry the difference.
    let coast = 6.1 + (total - BASELINE_RMSE) * 0.02;
    let estuary = (total * 41.0 - coast * 29.0) / 12.0;
    Some([("Open coast", 29, 6.1, coast), ("Estuary", 12, 13.9, estuary), ("All gauges", 41, BASELINE_RMSE, total)])
}

/// The configuration keys a run changed from the baseline, `(key, from, to)`.
pub fn config_diff(run: &Run) -> &'static [(&'static str, &'static str, &'static str)] {
    match run.id {
        "v0.9.3-bathy30" => &[
            ("grid.bathymetry", "etopo-60s", "srtm15-30s"),
            ("grid.land_mask", "v1", "v2"),
            ("data.shards", "2026-12-02", "2026-12-21"),
        ],
        "channel-burn-a" => &[
            ("grid.bathymetry", "etopo-60s", "srtm15-30s"),
            ("grid.channel_depths", "none", "etopo-60s below 10 m"),
            ("data.shards", "2026-12-02", "2026-12-23"),
        ],
        "tues-resume" => &[("train.resume_from", "none", "step-31000"), ("train.steps", "30000", "40000")],
        "tide-harm-37" => &[("input.tidal_constituents", "8", "37")],
        "ens-16" => &[("model.head", "deterministic", "ensemble-16")],
        "no-river" => &[("input.river_discharge", "true", "false")],
        "wind-stress-cd" => &[("physics.drag_cap", "none", "2.5e-3")],
        "mask-v2" => &[("grid.land_mask", "v1", "v2")],
        "lr-warmup-4k" => &[("optim.warmup_steps", "1000", "4000")],
        "batch-96" => &[("train.batch_size", "64", "96")],
        "lead-120" => &[("train.lead_hours", "72", "120"), ("train.steps", "30000", "36000")],
        "surge-loss-w2" => &[("loss.surge_weight", "1.0", "2.0")],
        "v0.9.1" => &[("train.steps", "30000", "24000"), ("input.tidal_constituents", "8", "4")],
        "sst-input" => &[("input.sea_surface_temp", "false", "true")],
        "gauge-dropout" => &[("train.gauge_dropout", "0.0", "0.1")],
        "depth-48" => &[("model.layers", "32", "48")],
        "no-pressure" => &[("input.sea_level_pressure", "true", "false")],
        "obs-6h" => &[("data.obs_interval_h", "1", "6")],
        _ => &[],
    }
}

/// What the person who launched the run wrote about it afterwards.
pub fn note(run: &Run) -> &'static str {
    match run.id {
        "v0.9.3-bathy30" => "Worse than the baseline, and all of it at the estuary gauges. The finer grid smooths the river channels. Tag held until the channel depths are restored.",
        "channel-burn-a" => "New grid offshore, old channel depths below the 10 m contour. The estuary subset is scored first.",
        "tues-resume" => "Preempted at step 31,200. The resume loaded the optimizer state from the checkpoint before, and the loss left the rails two hundred steps later.",
        "tide-harm-37" => "The best single change this month. Most of the gain is at spring tide.",
        "ens-16" => "A modest gain for a third more wall time. The spread is well calibrated out to 48 hours.",
        "no-river" => "Confirms the river input matters, and mostly where you would expect.",
        "wind-stress-cd" => "Within noise overall. Helps in the two storms in the test set.",
        "mask-v2" => "No change in skill, which is the result we wanted from a mask fix.",
        "v0.9.2" => "The release everything else is measured against.",
        "lr-warmup-4k" => "Within noise.",
        "batch-96" => "Faster, slightly worse. Not worth it at this size.",
        "lead-120" => "Training to a longer lead costs a little at 72 hours.",
        "surge-loss-w2" => "A small gain, concentrated in the storm cases.",
        "sst-input" => "No change. The model does not seem to need it at these leads.",
        "gauge-dropout" => "Better, and steadier when a gauge goes quiet, as Boston did last week.",
        "depth-48" => "Within noise for half again the wall time.",
        "no-pressure" => "The worst run on the board. Pressure carries the surge.",
        "obs-6h" => "Much cheaper and clearly worse. Hourly observations stay.",
        _ => "The release before the baseline.",
    }
}
