//! Third-angle drawing set. The same model and camera drive all four projections.
use super::*;
use geometry::{Projection, Pt};
use rune::{Shape, canvas};
use rune_ui::QuickLook;
use std::f32::consts::{FRAC_PI_2, TAU};
fn note(p: Paint, x: f32, y: f32, label: impl Into<String>) -> El {
    text(label.into())
        .font(p.tabular(p.meta()))
        .color(p.text())
        .absolute(x, y)
}
fn paper(shape: Shape) -> El {
    canvas(shape.view_box(960., 580.))
        .a11y_hidden()
        .size(960., 580.)
        .absolute(0., 0.)
}
pub fn mount(s: &Atelier, p: Paint, layers: &mut Vec<El>) {
    if !s.blueprint_open {
        return;
    }
    let i = s.blueprint_sheet;
    let q = s.params();
    let line = p.spec.border_strong;
    let rules = Shape::new()
        .stroke(
            [[8., 8.], [952., 8.], [952., 572.], [8., 572.], [8., 8.]],
            1.25,
            line,
        )
        .stroke([[8., 488.], [952., 488.]], 1., line)
        .stroke([[330., 488.], [330., 572.]], 1., line)
        .stroke([[330., 516.], [952., 516.]], 1., line)
        .stroke([[330., 544.], [952., 544.]], 1., line)
        .stroke([[784., 488.], [784., 572.]], 1., line)
        .stroke([[482., 516.], [482., 572.]], 1., line)
        .stroke([[628., 516.], [628., 544.]], 1., line);
    let title = el()
        .key("blueprint-title-block")
        .size(960., 580.)
        .absolute(0., 0.)
        .child(paper(rules))
        .child(
            text("ATELIER")
                .absolute(24., 502.)
                .font(p.strong())
                .color(p.text()),
        )
        .child(note(p, 24., 528., "THIRD-ANGLE PROJECTION"))
        .child(note(p, 24., 550., "ALL DIMENSIONS IN mm"))
        .child(note(p, 342., 494., "PART: BRKT-04 OPTICAL MOUNT"))
        .child(note(p, 796., 494., "REV C"))
        .child(note(p, 342., 523., format!("FILLET: R{:.1}", q.fillet)))
        .child(note(p, 494., 523., format!("BEVEL: {:.1}°", q.bevel)))
        .child(note(p, 640., 523., format!("DEPTH: {:.1} mm", q.extrude)))
        .child(note(p, 796., 523., format!("ARRAY: {:.0}×", q.instances)))
        .child(note(
            p,
            342.,
            551.,
            if i == 1 { "SCALE 4:1" } else { "SCALE 1:1" },
        ))
        .child(note(
            p,
            494.,
            551.,
            if q.g2 { "G2 Curvature" } else { "G1 Arc" },
        ))
        .child(note(p, 796., 551., format!("SHEET {} / 3", i + 1)));
    let art = match i {
        0 => assembly(s, p),
        1 => detail(q, p),
        _ => polar(s, p),
    };
    let sheet = el()
        .key(format!("blueprint-sheet-{i}"))
        .size(960., 580.)
        .fill(p.spec.bg_panel)
        .child(art)
        .child(title);
    QuickLook::new(
        "blueprint-look",
        sheet,
        [
            "General Assembly",
            "Fillet & Chamfer Detail",
            "Polar Array Tolerance Schedule",
        ][i],
        |s: &mut Atelier| s.blueprint_open = false,
    )
    .gallery(i, 3, |s, i| s.blueprint_sheet = i)
    .focus_return("open-blueprint")
    .mount(p, layers);
}
fn assembly(s: &Atelier, p: Paint) -> El {
    let q = s.params();
    let mut sheet = el().size(960., 580.).child(paper(
        Shape::new()
            .stroke([[480., 8.], [480., 488.]], 1., p.spec.border)
            .stroke([[8., 268.], [952., 268.]], 1., p.spec.border),
    ));
    for (proj, label, x, y, height, zoom) in [
        (Projection::Top, "TOP VIEW", 8., 8., 260., 2.15),
        (Projection::Iso, "ISOMETRIC PICTORIAL", 480., 8., 260., 1.45),
        (Projection::Front, "FRONT ELEVATION", 8., 268., 220., 2.15),
        (Projection::Right, "RIGHT PROFILE", 480., 268., 220., 2.15),
    ] {
        sheet = sheet
            .child(
                viewport::drawing(
                    s,
                    p,
                    Camera {
                        pan: [0.; 2],
                        zoom,
                        proj,
                    },
                    [464., height - 32.],
                )
                .absolute(x + 4., y + 26.),
            )
            .child(note(p, x + 14., y + 9., label));
    }
    sheet
        .child(note(p, 340., 17., format!("{:.0}× Ø6.0", q.instances)))
        .child(note(p, 812., 17., "96.0 × 96.0 mm"))
        .child(note(p, 348., 277., format!("{:.1} mm", q.extrude)))
        .child(note(p, 842., 277., format!("{:.1}°", q.bevel)))
}
fn detail(q: Params, p: Paint) -> El {
    let mut shape = Shape::new()
        .stroke([[480., 8.], [480., 362.]], 1., p.spec.border)
        .stroke([[8., 362.], [952., 362.]], 1., p.spec.border);
    for (x, g2) in [(248., false), (720., true)] {
        let ink = if q.g2 == g2 { p.accent() } else { p.text() };
        let r = q.fillet as f32 * 8.6;
        let cx = x + 52. - r;
        let cy = 122. + r;
        shape = shape
            .stroke([[x - 154., 122.], [cx, 122.]], 2., ink)
            .stroke([[x + 52., cy], [x + 52., 312.]], 2., ink);
        if r == 0. {
            continue;
        }
        let at = |t: f32| -> Pt {
            let k = if g2 { 2. / 2.6 } else { 1. };
            [
                cx + r * t.sin().max(0.).powf(k),
                cy - r * t.cos().max(0.).powf(k),
            ]
        };
        shape = shape.stroke(
            (0..=64)
                .map(|i| at(FRAC_PI_2 * i as f32 / 64.))
                .collect::<Vec<_>>(),
            2.,
            ink,
        );
        // Inverse circumradius of successive samples, scaled by nominal radius.
        let mut tips = vec![];
        let dt = FRAC_PI_2 / 24.;
        for j in 1..24 {
            let t = j as f32 * dt;
            let a = at(t - dt);
            let b = at(t);
            let c = at(t + dt);
            let (u, v) = (b[0] - a[0], b[1] - a[1]);
            let (w, z) = (c[0] - b[0], c[1] - b[1]);
            let (dx, dy) = (u + w, v + z);
            let span = dx.hypot(dy);
            let den = u.hypot(v) * w.hypot(z) * span;
            if den <= f32::EPSILON {
                continue;
            }
            let len = (2. * (u * z - v * w).abs() / den * r * 30.).min(60.);
            let tip = [b[0] + dy / span * len, b[1] - dx / span * len];
            shape = shape.stroke([b, tip], 0.75, ink);
            tips.push(tip)
        }
        shape = shape.stroke(tips, 1., ink);
    }
    let drop = (q.extrude as f32 * 0.16).min(4.);
    let inset = drop / (q.bevel as f32).to_radians().tan();
    let start = 410. - inset * 8.6;
    let end = 387. + drop * 8.6;
    shape = shape
        .stroke(
            [[76., 387.], [start, 387.], [410., end], [410., 465.]],
            2.,
            p.text(),
        )
        .stroke([[start, 387.], [410., end]], 2.25, p.accent());
    for i in 0..14 {
        let x = 112. + i as f32 * 12.;
        shape = shape.stroke([[x, 390.], [x - 36., 426.]], 0.75, p.muted())
    }
    el().size(960., 580.)
        .child(paper(shape))
        .child(note(p, 24., 24., "G1  /  CIRCULAR ARC"))
        .child(note(p, 496., 24., "G2  /  CURVATURE CONTINUOUS"))
        .child(note(p, 24., 54., "CONSTANT CURVATURE"))
        .child(note(p, 496., 54., "TANGENT CURVATURE COMB"))
        .child(note(p, 24., 330., format!("R{:.1} mm", q.fillet)))
        .child(note(p, 496., 330., format!("R{:.1} mm", q.fillet)))
        .child(note(p, 496., 380., "SECTION A-A  /  4×"))
        .child(note(p, 496., 408., format!("BEVEL {:.1}°", q.bevel)))
        .child(note(p, 496., 430., format!("SETBACK {inset:.1} mm")))
}
fn polar(s: &Atelier, p: Paint) -> El {
    let n = s.params().instances as usize;
    let step = 360. / n as f32;
    let chord = 70. * (std::f32::consts::PI / n as f32).sin();
    let mut rules = Shape::new()
        .stroke([[510., 8.], [510., 488.]], 1., p.spec.border_strong)
        .stroke([[528., 108.], [934., 108.]], 1., p.text());
    let mut table = el().size(960., 580.).child(
        viewport::drawing(
            s,
            p,
            Camera {
                proj: Projection::Top,
                zoom: 3.8,
                pan: [0.; 2],
            },
            [480., 400.],
        )
        .absolute(19., 42.),
    );
    let pt = |a: f32| [259. + 133. * a.cos(), 242. - 133. * a.sin()];
    for i in 0..72 {
        let t = TAU * i as f32 / 72.;
        rules = rules.stroke([pt(t), pt(t + TAU / 120.)], 0.85, p.muted())
    }
    for i in 0..n {
        let angle = i as f32 * step;
        let theta = angle.to_radians();
        let y = 114. + i as f32 * 24.;
        let clean = |v: f32| if v.abs() < 0.05 { 0. } else { v };
        table = table
            .child(note(p, 536., y, format!("{:02}", i + 1)))
            .child(note(p, 614., y, format!("{angle:.1}°")))
            .child(note(
                p,
                724.,
                y,
                format!("{:+.1}", clean(35. * theta.cos())),
            ))
            .child(note(
                p,
                836.,
                y,
                format!("{:+.1}", clean(35. * theta.sin())),
            ));
        rules = rules
            .stroke([[528., y + 18.], [934., y + 18.]], 0.75, p.spec.border)
            .stroke([[259., 242.], pt(theta)], 0.75, p.muted());
    }
    if n > 1 {
        rules = rules.stroke([pt(0.), pt(TAU / n as f32)], 1.75, p.accent())
    }
    rules = rules
        .stroke(
            [
                [528., 436.],
                [728., 436.],
                [728., 470.],
                [528., 470.],
                [528., 436.],
            ],
            1.25,
            p.text(),
        )
        .stroke(geometry::circle([548., 453.], 7.), 1.25, p.text())
        .stroke([[537., 453.], [559., 453.]], 1., p.text())
        .stroke([[548., 442.], [548., 464.]], 1., p.text());
    for x in [568., 648., 688.] {
        rules = rules.stroke([[x, 436.], [x, 470.]], 1., p.text())
    }
    table
        .child(paper(rules))
        .child(note(p, 24., 20., "BOLT CIRCLE  /  Ø70.0"))
        .child(note(p, 24., 454., format!("{n}× Ø6.0 THRU")))
        .child(note(
            p,
            254.,
            454.,
            if n == 1 {
                "CHORD PITCH: N/A".into()
            } else {
                format!("CHORD PITCH: {chord:.1} mm")
            },
        ))
        .child(note(p, 528., 20., "POLAR ARRAY"))
        .child(note(p, 528., 51., format!("360° / {n} = {step:.1}°")))
        .child(note(p, 536., 88., "ID"))
        .child(note(p, 614., 88., "ANGLE"))
        .child(note(p, 724., 88., "X / mm"))
        .child(note(p, 836., 88., "Y / mm"))
        .child(note(p, 582., 445., "Ø0.05"))
        .child(note(p, 663., 445., "A"))
        .child(note(p, 703., 445., "B"))
        .child(note(p, 746., 445., "TRUE POSITION"))
}
