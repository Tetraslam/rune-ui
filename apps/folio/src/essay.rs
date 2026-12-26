use super::*;
use rune::{ScrollSpec, el};
use rune_ui::{
    Composer, HoverCard, LineChart, Marginalia, Prose, Series, SurfaceLevel, TitlePlate, surface,
};

fn citation(s: &Folio, p: Paint, depth: usize, layers: &mut Vec<El>) -> El {
    let (key, link, heading, copy) = if depth == 0 {
        (
            "shannon",
            "Shannon, 1951",
            "Prediction and Entropy of Printed English",
            "C. E. Shannon, Bell Syst. Tech. J. 30 (1951), 50–64.",
        )
    } else {
        (
            "entropy",
            "Conditional entropy",
            "H(X | Y)",
            "Mean surprise of X once Y is known.",
        )
    };
    let trigger = row()
        .h(26.)
        .center_y()
        .child(text(link).font(p.strong()).color(p.accent()))
        .inert();
    let start = layers.len();
    let link_el = HoverCard {
        key,
        depth,
        path: &s.path,
        now: s.ws.now,
    }
    .nested(
        p,
        trigger,
        |s: &mut Folio| &mut s.path,
        layers,
        |children| {
            let card = col()
                .w(220.)
                .px(12.)
                .py(10.)
                .gap(6.)
                .child(title(p, heading, 17.))
                .child(text(copy).font(p.description()).color(p.text()).wrap());
            if depth == 0 {
                card.child(p.divider()).child(citation(s, p, 1, children))
            } else {
                card
            }
        },
    )
    .role("link")
    .label(link)
    .min_h(26.);
    if let Some(card) = layers.get_mut(start) {
        // Keep the entire reference chain in the notes column.
        *card = std::mem::replace(card, el()).anchored_fit(
            if depth == 0 { "source" } else { "shannon-card" },
            rune::Side::Bottom,
            rune::Align::Start,
            4.,
        );
    }
    link_el
}
const LOSS: [f32; 9] = [4.76, 4.13, 3.61, 3.09, 2.75, 2.49, 2.34, 2.25, 2.19];
fn figure(s: &Folio, p: Paint, available: f32, width: f32) -> El {
    let series = if p.theme == DirectionTheme::EvangelionNerv {
        "\u{2002}Bits per letter"
    } else {
        "Bits per letter"
    };
    let chart = LineChart::new("context-loss", width, 178.)
        .series(Series::new(series, LOSS.to_vec(), p.accent()).lead())
        .range(2., 5.)
        .y_ticks(&[2., 3., 4., 5.])
        .x_labels(&["1", "4", "16", "64", "256"])
        .inspect(s.sample, |s: &mut Folio, v| s.sample = v)
        .build(p)
        .label("Bits per letter by context length");
    let mut table = col().pt(30.).gap(7.).child(p.divider().key("table-start"));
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
    Marginalia::new(
        col()
            .gap(8.)
            .child(label(p, "Fig. 1    /    Bits per letter, simulated"))
            .child(chart),
        table.child(p.divider().key("table-end")),
    )
    .measure(available)
    .build()
}
pub(super) fn view(s: &Folio, p: Paint, room: f32, cx: &Cx<Folio>, layers: &mut Vec<El>) -> El {
    const SHEET_INSET: f32 = 10.;
    let room = room
        - if p.spec.bg_well.is_some() {
            2. * (surface::WELL_INSET + 2.)
        } else if p.spec.detail_sheet {
            2. * SHEET_INSET
        } else {
            0.
        };
    let pad = ((room - 856.) / 2.).max(24.);
    let available = room - 2. * pad - 42.;
    let layout = Marginalia::new(el(), el()).measure(available);
    let wide = layout.wide();
    let mut page = col()
        .key(format!("read-{}", s.page))
        .scroll(ScrollSpec::default())
        .w_full()
        .h_full()
        .px(pad)
        .py(if p.theme == DirectionTheme::UkiyoeWoodblock {
            if s.ws.sidebar.open { 30. } else { 52. }
        } else if s.ws.sidebar.open {
            38.
        } else {
            60.
        })
        .gap(24.);
    if s.page == "essay" {
        let mut mast = TitlePlate::new("masthead", "The price of a bit")
            .kicker("Essays    /    Information theory")
            .meta("No. 01  ·  Dec 2026")
            .subtitle("What a shorter message tells us about a better guess.")
            .measure(available)
            .build(p);
        if let Some(title) = mast
            .children
            .iter_mut()
            .find(|el| el.key_ref() == Some("cartouche"))
        {
            *title = std::mem::replace(title, el()).pl(18.).pb(20.);
        }
        let lead = Prose::new("lead", LEAD).lead(true).build(p);
        let citing = s.path.visible(0, "shannon", s.ws.now);
        let source = col()
            .min_h(if wide {
                100.
            } else if citing {
                340.
            } else {
                0.
            })
            .gap(8.)
            .child(p.divider())
            .child(
                row()
                    .key("source")
                    .center_y()
                    .gap(8.)
                    .child(label(p, "01"))
                    .child(citation(s, p, 0, layers)),
            )
            .child(
                text(NOTE)
                    .font(p.description())
                    .color(p.muted())
                    .wrap()
                    .opacity(if citing { 0. } else { 1. }),
            );
        let body = col()
            .min_h(if wide { 148. } else { 0. })
            .gap(13.)
            .child(title(p, "A wager on the next letter", 30.))
            .child(Prose::new("wager", WAGER).build(p));
        let math = col()
            .opacity(if wide && citing { 0. } else { 1. })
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
            .child(Marginalia::new(lead, source).measure(available).build())
            .child(Marginalia::new(body, math).measure(available).build());
    }
    if s.page != "notes" {
        page = page.child(figure(s, p, available, layout.main_width()).key("figure"));
    }
    if s.page == "essay" {
        // Move the first heading past the fold if there isn't room for its first line.
        let inset =
            cx.layout("read-essay")
                .zip(cx.layout("figure"))
                .map_or(0., |(page, figure)| {
                    let room = page[1] + page[3] - figure[1] - figure[3] - 24.;
                    if (0.0..30. * 1.12).contains(&room) {
                        room
                    } else {
                        0.
                    }
                });
        for (i, (heading, copy)) in SECTIONS.iter().enumerate() {
            page = page.child(
                col()
                    .w_full()
                    .mt(if i == 0 { inset } else { 0. })
                    .max_w(650.)
                    .gap(12.)
                    .child(title(p, heading, 30.))
                    .child(Prose::new(format!("section-{i}"), *copy).build(p)),
            );
        }
    }
    let page = page
        .child(p.divider())
        .child(label(p, "Field notes   /   Reading journal"))
        .child(
            Composer::new("journal", &s.journal, |s: &mut Folio| &mut s.journal)
                .placeholder("Record a question for the next experiment…")
                .footer(false)
                .build(p),
        )
        .child(
            row()
                .center_y()
                .gap(12.)
                .child(text("Tags").font(p.meta()).color(p.muted()))
                .child(
                    s.tags
                        .build(p, "tags", "Journal tags", |s: &mut Folio| &mut s.tags)
                        .grow(1.)
                        .min_w(0.)
                        .shrink(),
                ),
        );
    if p.spec.bg_well.is_some() {
        surface::well(page, p).grow(1.).min_h(0.)
    } else if p.spec.detail_sheet {
        let radius = p.round(p.m.radii.md);
        let sheet = col()
            .key("reading-sheet")
            .grow(1.)
            .min_h(0.)
            .mx(SHEET_INSET)
            .my(SHEET_INSET);
        let panel = SurfaceLevel::Panel;
        let sheet = if p.theme == DirectionTheme::Lens {
            // Lens normally uses opaque panels. Let the window light through
            // here without bringing the wallpaper into focus behind the type.
            surface::apply_fill(sheet, p, panel, radius, panel.fill(p).alpha(0.9))
                .backdrop_blur(10.)
        } else {
            surface::apply(sheet, p, panel, radius)
        };
        sheet.clip_rounded(radius).child(page)
    } else {
        page
    }
}

const LEAD: &str = "Ask a friend to finish the word ‘tele’. A phone, a scope, a gram? Now tell them the sentence began with an astronomer. You have changed the price of the next letter without changing the word.¹";
const NOTE: &str = "Shannon counted the guesses readers needed to identify each successive letter.";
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
