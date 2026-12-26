use super::*;
use rune::{Color, Pixels, Span, TextStyle, rich, text_input};
use rune_ui::color::{mix_srgb, srgb};
use std::sync::OnceLock;
const LINE_HEIGHT: f32 = 21.;

// Same grain hash as the attached shader, sampled at two scales on the right.
pub(super) fn plate() -> El {
    static IMAGE: OnceLock<Pixels> = OnceLock::new();
    let pixels = IMAGE.get_or_init(|| {
        let hash = |x: u32, y: u32| {
            let mut h = x.wrapping_mul(1597334677) ^ y.wrapping_mul(3812015801) ^ 71;
            h = (h ^ (h >> 16)).wrapping_mul(2246822519);
            h = (h ^ (h >> 13)).wrapping_mul(3266489917);
            (h >> 8) as f32 / 16777216.
        };
        let mut bytes = Vec::with_capacity(1200 * 680 * 4);
        for y in 0..680 {
            for x in 0..1200 {
                let a = if x < 600 {
                    hash(0, y / 4)
                } else {
                    let u = x - 600;
                    let v = y as f32 / 48.;
                    let t = u as f32 / 48.;
                    let i = u / 48;
                    let j = y / 48;
                    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t * t * (3. - 2. * t);
                    let pool = |j| lerp(hash(i, j), hash(i + 1, j), t.fract());
                    0.55 * lerp(pool(j), pool(j + 1), v.fract())
                        + 0.3 * hash(u / 3, y)
                        + 0.15 * hash(u, y)
                };
                bytes.extend([
                    (238. - a * 102.) as u8,
                    (234. - a * 70.) as u8,
                    (218. - a * 26.) as u8,
                    255,
                ]);
            }
        }
        Pixels::from_rgba(1200, 680, bytes)
    });
    el().pixels(pixels)
        .w_full()
        .h_full()
        .label("CPU bands on the left, blue pigment granulation on the right")
}
// Keep the hue where possible, including over the double wash of a changed token.
pub(super) fn ink(c: Color, bg: Color) -> Color {
    rune_kit::legible_on_all(c, &[bg], 4.55)
}
fn code(p: Paint, src: &str, peer: Option<&str>, tint: Color, bg: Color, split: bool) -> El {
    let highlight = mix_srgb(bg, tint, 0.18);
    let mut spans = vec![];
    let mut at = 0;
    let syntax = |dark, light| mix_srgb(p.text(), srgb(if p.dark() { dark } else { light }), 0.8);
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    while at < src.len() {
        let token = &src[at..];
        let first = token.as_bytes()[0];
        let len = if token.starts_with("//") {
            token.len()
        } else if first == b'"' {
            token[1..].find('"').map_or(token.len(), |i| i + 2)
        } else if word(first) {
            token.bytes().take_while(|&b| word(b)).count()
        } else {
            1
        };
        let name = &token[..len];
        let color = if name.starts_with("//") {
            p.muted()
        } else if matches!(
            name,
            "fn" | "pub"
                | "let"
                | "var"
                | "use"
                | "const"
                | "impl"
                | "return"
                | "struct"
                | "if"
                | "else"
                | "for"
                | "in"
                | "mut"
        ) {
            syntax(0xd2a4ff, 0x8037a1)
        } else if first.is_ascii_digit() || first == b'"' {
            syntax(0xeac18a, 0x945008)
        } else if first.is_ascii_uppercase() {
            syntax(0x8adbc7, 0x006e64)
        } else if word(first) && token[len..].starts_with('(') {
            syntax(0x8fcaff, 0x12559c)
        } else {
            p.text()
        };
        let mut span = Span::new(at, at + len);
        if word(first)
            && peer.is_some_and(|other| {
                src.trim_start()
                    .bytes()
                    .zip(other.trim_start().bytes())
                    .take_while(|(a, b)| a == b)
                    .count()
                    >= 5
                    && !other
                        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                        .any(|t| t == name)
            })
        {
            span = span.bg(highlight, 2.5);
        }
        if color != p.text() || span.bg.is_some() {
            let ground = if span.bg.is_some() { highlight } else { bg };
            spans.push(span.color(ink(color, ground)));
        }
        at += len;
    }
    rich(src, spans)
        .font(TextStyle {
            size: if split { 12. } else { 13.5 },
            line_height: LINE_HEIGHT,
            tracking: 0.,
            ..p.mono()
        })
        .color(ink(p.text(), bg))
        .grow(1.)
        .min_w(0.)
        .wrap()
}
#[derive(Clone, Copy)]
struct Line<'a> {
    old: usize,
    new: usize,
    src: &'a str,
    peer: Option<&'a str>,
}
fn paper(p: Paint) -> Color {
    p.spec.bg_well.unwrap_or(p.spec.bg_panel)
}
fn wash(p: Paint, deletion: bool) -> Color {
    let tint = if deletion { p.danger() } else { p.success() };
    let strength = match (p.dark(), p.theme, deletion) {
        (_, DirectionTheme::GameBoyDmg, true) => 0.23,
        (true, DirectionTheme::Blueprint, true) => 0.17,
        (true, _, _) => 0.11,
        _ => 0.08,
    };
    mix_srgb(paper(p), tint, strength)
}
fn line(p: Paint, l: Line<'_>, split: bool) -> El {
    let (mark, tint) = match (l.old, l.new) {
        (0, 0) => (" ", p.muted()),
        (0, _) => ("+", p.success()),
        (_, 0) => ("−", p.danger()),
        _ => (" ", p.muted()),
    };
    let bg = if mark == " " {
        paper(p)
    } else {
        wash(p, l.new == 0)
    };
    let number = |n| {
        row()
            .w(if split { 29. } else { 40. })
            .h(LINE_HEIGHT)
            .center_y()
            .justify_end()
            .child(
                text(if n == 0 {
                    String::new()
                } else {
                    format!("{n}")
                })
                .font(TextStyle {
                    size: 11.5,
                    line_height: 18.,
                    ..p.mono()
                })
                .color(ink(mix_srgb(p.muted(), p.text(), 0.32), bg)),
            )
    };
    let mut r = row()
        .min_w(0.)
        .min_h(LINE_HEIGHT)
        .pr(if split { 5. } else { 10. });
    if mark != " " {
        r = r.fill(bg);
        if p.theme == DirectionTheme::GameBoyDmg && l.new == 0 {
            r = r.border_sides([0., 0., 0., 3.], ink(tint, bg));
        }
    }
    if !split {
        r = r.child(number(l.old));
    }
    r.child(number(if split { l.old.max(l.new) } else { l.new }))
        .child(
            row()
                .w(if split { 18. } else { 30. })
                .h(LINE_HEIGHT)
                .center()
                .child(text(mark).font(p.mono()).color(ink(tint, bg))),
        )
        .child(el().w(p.hair).mr(6.).fill(p.muted().alpha(0.26)))
        .child(code(p, l.src, l.peer, tint, bg, split))
}
fn pair(p: Paint, left: Line<'_>, right: Line<'_>) -> El {
    // Stretch the pane, not its wash, when the opposite line wraps.
    let pane = |l| {
        col()
            .w(0.)
            .grow(1.)
            .min_w(0.)
            .child(line(p, l, true).w_full())
    };
    row()
        .w_full()
        .child(pane(left))
        .child(el().w(p.hair).fill(p.spec.border))
        .child(pane(right))
}
fn post(s: &mut Meridian, h: usize, tx: &mut Tx) {
    let t = &mut s.files[s.file].threads[h];
    if let Some(draft) = &t.draft
        && !draft.text.trim().is_empty()
    {
        t.replies.push(draft.text.trim().to_owned());
        t.draft = None;
        t.resolved = false;
        tx.focus_when_shown(format!("respond-{h}"), true);
    }
}
fn thread(s: &Meridian, p: Paint, h: usize, n: usize) -> El {
    let t = &s.files[s.file].threads[h];
    let seeded = s.file == 0 && h == 0;
    if !seeded && t.replies.is_empty() && t.draft.is_none() {
        return el();
    }
    let mut body = col()
        .key(format!("thread-{h}"))
        .w_full()
        .px(16.)
        .py(10.)
        .radius(p.round(p.m.radii.md))
        .border(p.hair, p.spec.border)
        .child(
            el().pin(Some(0.), Some(8.), None, Some(8.))
                .w(2.)
                .radius(1.)
                .fill(if t.resolved { p.muted() } else { p.accent() })
                .a11y_hidden(),
        )
        .gap(6.)
        .fill(p.spec.bg_card);
    if p.theme == DirectionTheme::RetroWin95 {
        body = surface::bevel(body, p, true);
    }
    let mut head = row()
        .w_full()
        .gap(8.)
        .center_y()
        .child(
            row()
                .size(22., 22.)
                .center()
                .radius(11.)
                .fill(p.spec.bg_control)
                .border(p.hair, p.spec.border)
                .child(
                    text(if seeded { "M" } else { "Y" })
                        .font(p.meta())
                        .color(p.text())
                        .a11y_hidden(),
                ),
        )
        .child(
            text(if seeded { "mira" } else { "You" })
                .font(p.strong())
                .color(p.text()),
        )
        .child(meta(
            p,
            format!(
                "L{n}   ·   {}",
                if t.resolved {
                    "Resolved"
                } else if seeded {
                    "18 min ago"
                } else {
                    "Local review"
                }
            ),
        ))
        .child(space());
    if t.draft.is_none() {
        head = head.child(
            action(&format!("respond-{h}"), "Reply")
                .on_press_tx(move |s: &mut Meridian, tx| s.compose(h, tx))
                .build(p),
        );
    }
    if seeded || !t.replies.is_empty() {
        head = head.child(
            action(
                &format!("resolve-{h}"),
                if t.resolved {
                    "Reopen thread"
                } else {
                    "Resolve thread"
                },
            )
            .on_press(move |s: &mut Meridian| {
                let t = &mut s.files[s.file].threads[h];
                t.resolved = !t.resolved;
            })
            .build(p),
        );
    }
    body = body.child(head);
    let msg = |v: &str| text(v).font(p.row_title()).color(p.text()).wrap();
    if !t.resolved || t.draft.is_some() {
        if seeded {
            body=body.child(msg("Does world_origin() include the scroll offset? At 1.25× the grain used to jump at tile edges."));
        }
        for (i, v) in t.replies.iter().enumerate() {
            if seeded || i > 0 {
                body = body.child(meta(p, "You   ·   just now"));
            }
            body = body.child(msg(v).key(format!("message-{h}-{i}")));
        }
    }
    if let Some(draft) = &t.draft {
        let file = s.file;
        let empty = draft.text.trim().is_empty();
        let input = text_input(
            draft,
            TextStyle {
                line_height: 24.,
                ..p.row_title()
            },
        )
        .key(format!("reply-{h}"))
        .label("Reply to review")
        .h(24.)
        .placeholder("Write a reply…", p.muted())
        .single_line()
        .color(p.text())
        .grow(1.)
        .min_w(0.)
        .on_edit(move |s: &mut Meridian| {
            s.files[file].threads[h]
                .draft
                .as_mut()
                .unwrap_or_else(|| unreachable!())
        })
        .on_input_key(move |s: &mut Meridian, e, tx| match e.key {
            Key::Enter => {
                post(s, h, tx);
                true
            }
            Key::Escape => {
                s.files[file].threads[h].draft = None;
                true
            }
            _ => false,
        });
        body = body.child(
            row()
                .w_full()
                .center_y()
                .gap(10.)
                .child(
                    row()
                        .grow(1.)
                        .min_w(0.)
                        .h(34.)
                        .center_y()
                        .px(8.)
                        .fill(p.spec.bg_control)
                        .border(p.hair, p.spec.border_strong)
                        .child(input),
                )
                .child(
                    Button::new("Post reply")
                        .key(format!("post-{h}"))
                        .tone(if empty {
                            ButtonTone::Ghost
                        } else {
                            ButtonTone::Primary
                        })
                        .on_press_tx(move |s: &mut Meridian, tx| post(s, h, tx))
                        .build(p)
                        .disabled(empty)
                        .layer_opacity(if empty { 0.72 } else { 1. }),
                ),
        );
    }
    col().w_full().px(16.).py(8.).child(body)
}
pub(super) fn view(s: &Meridian, p: Paint, cx: &Cx<Meridian>) -> El {
    let file = &s.files[s.file];
    let split = s.tab == "split";
    let mut old = file.start;
    let mut new = old;
    // Unified and paired lines have different gutters. Never morph one into the other.
    let mut list = col().key(s.tab).w_full().pb(18.);
    if p.reduced_motion {
        list = list.instant_changes().transition(rune::Transition::none());
    }
    let mut h = 0;
    let mut anchor = true;
    let lines = &file.lines;
    let mut i = 0;
    while i < lines.len() {
        if let Some(fold) = file.folds.get(h)
            && i == fold.start
        {
            let n = fold.end - fold.start;
            let label = if fold.expanded {
                format!("Collapse {n} unchanged lines")
            } else {
                format!("··· {n} unchanged lines ···")
            };
            list = list.child(
                action(&format!("fold-{h}"), &label)
                    .on_press(move |s: &mut Meridian| {
                        let fold = &mut s.files[s.file].folds[h];
                        fold.expanded = !fold.expanded;
                    })
                    .build(p)
                    .w_full()
                    .fill(p.spec.bg_control),
            );
            if !fold.expanded {
                i += n;
                old += n;
                new += n;
            }
        }
        if file.folds.get(h).is_some_and(|fold| i == fold.end) {
            h += 1;
            anchor = true;
        }
        if i == 0 || h > 0 && file.folds[h - 1].end == i {
            let end = file.folds.get(h).map_or(lines.len(), |f| f.start);
            let count = |excluded| {
                lines[i..end]
                    .iter()
                    .filter(|l| !l.starts_with(excluded))
                    .count()
            };
            let (before, after) = (count('+'), count('-'));
            let first_old = if before == 0 { 0 } else { old };
            let first_new = if after == 0 { 0 } else { new };
            let active = s.hunk == h;
            let bg = mix_srgb(paper(p), p.spec.bg_control, if active { 1. } else { 0.55 });
            list = list.child(
                row()
                    .w_full()
                    .h(32.)
                    .center_y()
                    .key(format!("hunk-{h}"))
                    .fill(bg)
                    .border_sides([0., 0., p.hair, 0.], p.spec.border)
                    .child(
                        el().h_full()
                            .w(3.)
                            .fill(p.muted().alpha(if active { 0.8 } else { 0. })),
                    )
                    .child(
                        text(format!("@@ -{first_old},{before} +{first_new},{after} @@"))
                            .font(p.mono())
                            .color(ink(p.muted(), bg))
                            .ml(20.),
                    )
                    .child(space())
                    .child(
                        action(&format!("comment-{h}"), "Comment")
                            .on_press_tx(move |s: &mut Meridian, tx| s.compose(h, tx))
                            .build(p),
                    )
                    .pr(12.),
            );
        }
        let raw = lines[i];
        if !raw.starts_with(['+', '-']) {
            let context = Line {
                old,
                new,
                src: raw.strip_prefix(' ').unwrap_or(raw),
                peer: None,
            };
            list = list.child(if split {
                pair(
                    p,
                    Line {
                        new: old,
                        ..context
                    },
                    Line {
                        old: new,
                        ..context
                    },
                )
            } else {
                line(p, context, false).w_full()
            });
            old += 1;
            new += 1;
            i += 1;
            continue;
        }
        let start = i;
        while i < lines.len() && lines[i].starts_with('-') {
            i += 1;
        }
        let mid = i;
        while i < lines.len() && lines[i].starts_with('+') {
            i += 1;
        }
        let minus = &lines[start..mid];
        let plus = &lines[mid..i];
        let side = |a: &[&'static str], b: &[&'static str], j: usize, add: bool| {
            let exists = j < a.len();
            Line {
                old: if exists && !add { old + j } else { 0 },
                new: if exists && add { new + j } else { 0 },
                src: a.get(j).map_or("", |v| &v[1..]),
                peer: b.get(j).map(|v| &v[1..]),
            }
        };
        let left = |j| side(minus, plus, j, false);
        let right = |j| side(plus, minus, j, true);
        if split {
            for j in 0..minus.len().max(plus.len()) {
                list = list.child(pair(p, left(j), right(j)));
            }
        } else {
            for l in (0..minus.len()).map(left).chain((0..plus.len()).map(right)) {
                list = list.child(line(p, l, false).w_full());
            }
        }
        old += minus.len();
        new += plus.len();
        if anchor {
            list = list.child(thread(
                s,
                p,
                h,
                if plus.is_empty() { old - 1 } else { new - 1 },
            ));
            anchor = false;
        }
    }
    // Trim the viewport, not the content, to the line grid below the last visible hunk.
    let trim = cx
        .layout("patch-slot")
        .and_then(|[_, y, _, height]| {
            (0..=h)
                .rev()
                .filter_map(|n| cx.layout(&format!("hunk-{n}")))
                .map(|r| y + height - r[1] - r[3])
                .find(|&room| room >= LINE_HEIGHT)
                .map(|room| room % LINE_HEIGHT)
        })
        .unwrap_or_default();
    col()
        .w_full()
        .grow(1.)
        .min_h(0.)
        .child(
            row()
                .w_full()
                .px(20.)
                .h(42.)
                .center_y()
                .gap(14.)
                .child(
                    text(file.path)
                        .key(format!("path-{}", file.path))
                        .font(p.strong())
                        .color(p.text()),
                )
                .child(stats(p, file.plus, file.minus, false))
                .child(space())
                .child(meta(
                    p,
                    format!("Hunk {} / {}", s.hunk + 1, file.threads.len()),
                )),
        )
        .child(surface::well(
            col()
                .key("patch-slot")
                .grow(1.)
                .min_h(0.)
                .w_full()
                .pb(trim)
                .child(
                    col()
                        .key("patch")
                        .w_full()
                        .grow(1.)
                        .min_h(0.)
                        .scroll(ScrollSpec::default())
                        .scroll_fade(surface::edge_fade(p))
                        .child(list),
                ),
            p,
        ))
}

#[test]
fn syntax_and_changes_have_contrast_on_their_own_washes() {
    use rune_ui::color::wcag;
    for &theme in DirectionTheme::VANGUARD {
        for dark in [false, true] {
            let p = Paint::themed(theme, dark, theme.recommended_density(), 2.);
            for (deletion, tint) in [(false, p.success()), (true, p.danger())] {
                let bg = wash(p, deletion);
                let row = code(
                    p,
                    "    let grain = WashParams::new(origin, 7); // tile",
                    Some("    let grain = old(origin);"),
                    tint,
                    bg,
                    false,
                );
                let spec = row.text.as_ref().unwrap();
                assert!(wcag(spec.color, bg) >= 4.5);
                assert!(spec.spans.iter().any(|s| s.bg.is_some()));
                for span in spec.spans.iter() {
                    let ratio = wcag(span.color.unwrap_or(spec.color), span.bg.unwrap_or(bg));
                    assert!(ratio >= 4.5, "{theme:?} dark={dark} {span:?}: {ratio}");
                }
            }
        }
    }
}
