use super::*;
use rune::{ScrollSpec, el};
use rune_ui::{Composer, HoverCard, LineChart, Prose, Series};

fn citation(s: &Folio, p: Paint, depth: usize, layers: &mut Vec<El>) -> El {
    let (key, link, heading, copy) = if depth == 0 {
        (
            "shannon",
            "Shannon, 1951",
            "Prediction and Entropy of Printed English",
            "Claude E. Shannon asked readers to guess the next letter of a passage. Their successive guesses put bounds on the information in written English. Bell System Technical Journal, 30, pp. 50–64.",
        )
    } else {
        (
            "entropy",
            "Conditional entropy",
            "The price of uncertainty",
            "H(X | Y) averages the surprise of X after Y is known. If the prefix determines the next letter, the conditional entropy is zero. A model can still pay extra for a bad guess.",
        )
    };
    let trigger = text(link).font(p.strong()).color(p.accent()).inert();
    HoverCard {
        key,
        depth,
        path: &s.path,
        now: s.now,
    }
    .nested(
        p,
        trigger,
        |s: &mut Folio| &mut s.path,
        layers,
        |children| {
            let card = col()
                .w(286.)
                .px(14.)
                .py(12.)
                .gap(10.)
                .child(label(
                    p,
                    if depth == 0 {
                        "01   /   Source"
                    } else {
                        "02   /   Definition"
                    },
                ))
                .child(title(p, heading, 22.))
                .child(text(copy).font(p.row_title()).color(p.text()).wrap());
            if depth == 0 {
                card.child(p.divider()).child(citation(s, p, 1, children))
            } else {
                card
            }
        },
    )
    .role("link")
    .label(link)
    .shrink()
    .min_w(0.)
}
fn paired(wide: bool, main: El, note: El) -> El {
    if wide {
        row()
            .gap(36.)
            .w_full()
            .child(main.grow(1.).shrink().min_w(0.))
            .child(note.w(212.))
    } else {
        col()
            .gap(16.)
            .w_full()
            .child(main.w_full())
            .child(note.w_full())
    }
}
const LOSS: [f32; 9] = [4.76, 4.13, 3.61, 3.09, 2.75, 2.49, 2.34, 2.25, 2.19];
fn figure(s: &Folio, p: Paint, width: f32) -> El {
    let chart = LineChart::new("context-loss", width, 178.)
        .series(Series::new("Bits per letter", LOSS.to_vec(), p.accent()).lead())
        .range(2., 5.)
        .y_ticks(&[2., 3., 4., 5.])
        .x_labels(&["1", "4", "16", "64", "256"])
        .inspect(s.sample, |s: &mut Folio, v| s.sample = v)
        .build(p);
    let mut table = col().gap(7.).child(p.divider());
    for (i, loss) in LOSS.iter().enumerate().step_by(2) {
        table = table.child(
            row()
                .child(
                    text(if i == 0 {
                        "1 letter".into()
                    } else {
                        format!("{} letters", 1 << i)
                    })
                    .font(p.meta())
                    .color(p.muted())
                    .grow(1.),
                )
                .child(text(format!("{loss:.2}")).font(p.mono()).color(p.text())),
        );
    }
    paired(
        width > 440.,
        col()
            .gap(8.)
            .child(label(p, "Fig. 1    /    Bits per letter"))
            .child(chart),
        table.child(p.divider().key("table-end")).child(
            text("Illustrative data. Each step doubles the visible context.")
                .font(p.description())
                .color(p.muted())
                .wrap(),
        ),
    )
}
pub(super) fn view(s: &Folio, p: Paint, room: f32, layers: &mut Vec<El>) -> El {
    let pad = if room > 820. {
        ((room - 936.) / 2.).max(56.)
    } else {
        24.
    };
    let available = (room - 2. * pad - 42.).clamp(200., 936.);
    let wide = available > 700.;
    let width = if wide {
        available - 248.
    } else {
        available.min(440.)
    };
    let mut page = col()
        .key(format!("read-{}", s.page))
        .scroll(ScrollSpec::default())
        .w_full()
        .h_full()
        .px(pad)
        .py(38.)
        .gap(24.);
    if s.page == "essay" {
        let mast = col()
            .gap(12.)
            .child(
                row()
                    .center_y()
                    .child(label(p, "Essays    /    Information theory"))
                    .child(el().grow(1.))
                    .child(
                        text("No.  01      ·      Dec 2026")
                            .font(p.meta())
                            .color(p.muted()),
                    ),
            )
            .child(el().w_full().h(1.).fill(p.text()));
        let intro = col()
            .gap(12.)
            .child(title(
                p,
                "The price of a bit",
                (available * 0.092).clamp(38., 82.),
            ))
            .child(
                text("What a shorter message tells us about a better guess.")
                    .font(p.serif_italic(24., 32.))
                    .color(p.muted())
                    .wrap(),
            );
        let lead = Prose::new("lead", LEAD).lead(true).build(p);
        let source = col()
            .gap(8.)
            .child(p.divider())
            .child(
                row()
                    .gap(8.)
                    .child(label(p, "01"))
                    .child(citation(s, p, 0, layers)),
            )
            .child(text(NOTE).font(p.description()).color(p.muted()).wrap());
        let body = col()
            .gap(13.)
            .child(title(p, "A wager on the next letter", 30.))
            .child(Prose::new("wager", WAGER).build(p));
        let math = col()
            .gap(8.)
            .child(p.divider())
            .child(label(p, "02    /    Surprisal"))
            .child(
                text("I(x) = −log₂ p(x)")
                    .font(p.serif_italic(22., 30.))
                    .color(p.text()),
            )
            .child(
                text("An ideal cost. Real codes often spread fractional bits across many letters.")
                    .font(p.description())
                    .color(p.muted())
                    .wrap(),
            );
        page = page
            .child(mast)
            .child(intro)
            .child(paired(wide, lead, source))
            .child(paired(wide, body, math));
    }
    if s.page != "notes" {
        page = page.child(figure(s, p, width));
    }
    if s.page == "essay" {
        for (i, (heading, copy)) in SECTIONS.iter().enumerate() {
            page = page.child(
                col()
                    .w_full()
                    .max_w(650.)
                    .gap(12.)
                    .child(title(p, heading, 30.))
                    .child(Prose::new(format!("section-{i}"), *copy).build(p)),
            );
        }
    }
    page.child(p.divider())
        .child(label(p, "Field notes   /   Reading journal"))
        .child(
            Composer::new("journal", &s.journal, |s: &mut Folio| &mut s.journal)
                .placeholder("Record a question for the next experiment…")
                .footer(false)
                .build(p),
        )
}

const LEAD: &str = "Ask a friend to finish the word ‘tele’. A phone, a scope, a gram? Now tell them the sentence began with an astronomer. You have changed the price of the next letter without changing the word.¹";
const NOTE: &str =
    "The guessing game makes a statistical quantity tangible. Try it with the last line of a poem.";
const WAGER: &str = "Imagine a code that charges one bit each time you halve the set of possibilities. If your model gives the next letter a probability of one in eight, its ideal bill is three bits. Raise that probability to one in two and you owe only one.²";
const SECTIONS: &[(&str, &str)] = &[
    (
        "The cost of a shared past",
        "A codebook is a quiet agreement between two people. Give both a copy of a novel and a page number can stand in for several hundred words. Send that number to a stranger and it says almost nothing. The missing expense is the book.\n\nThis is why we must name the boundary of a compression experiment. Does the receiver already have the model? If so, we can compare the lengths of the messages alone. If not, every weight we ship belongs on the bill.",
    ),
    (
        "When memory pays rent",
        "Look at the left edge of the curve. Doubling the window buys a large discount: a nearby adjective rules out half the nouns, a quotation mark makes another more likely. On the right the savings taper off. A distant clue has to be useful often enough to move the average.\n\nA single name can still justify the entire window. In a mystery novel the detective may address a witness last seen two chapters ago. A reader who remembers the name saves a handful of bits at precisely the moment the story depends on it.",
    ),
    (
        "What survives the test",
        "Shuffle the sentences and repeat the wager. Spelling survives. So does most of the grammar. The witness now appears after the verdict as often as before it. If the long window loses its advantage, we have learned something about what those bits were buying.\n\nFor the next experiment, keep the order intact and replace every proper name with a fresh one, consistently. A model that follows the story should recover its discount after the first introduction. A model that simply knows the book may never recover it.",
    ),
];
