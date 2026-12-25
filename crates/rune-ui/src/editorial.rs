//! Responsive document furniture. Pass the column's measure, not the window width.
use crate::{
    DirectionTheme, Headline, Paint, Popover, ornament, surface,
    theme::{ChartStyle, HeaderStyle},
};
use rune::{Color, El, col, el, row, text};

pub struct TitlePlate {
    key: String,
    title: String,
    kicker: Option<String>,
    meta: Option<String>,
    subtitle: Option<String>,
    width: f32,
}
impl TitlePlate {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            kicker: None,
            meta: None,
            subtitle: None,
            width: 480.,
        }
    }
    pub fn kicker(mut self, k: impl Into<String>) -> Self {
        self.kicker = Some(k.into());
        self
    }
    pub fn meta(mut self, m: impl Into<String>) -> Self {
        self.meta = Some(m.into());
        self
    }
    pub fn subtitle(mut self, s: impl Into<String>) -> Self {
        self.subtitle = Some(s.into());
        self
    }
    pub fn measure(mut self, w: f32) -> Self {
        if w.is_finite() {
            self.width = w.max(1.)
        }
        self
    }
    pub fn build(self, p: Paint) -> El {
        let idiom = p.spec.idiom;
        let mut plate = col().key(self.key).w_full().gap(10.);
        let overline =
            idiom.header == HeaderStyle::Overline || p.theme == DirectionTheme::SwissTypographic;
        if self.kicker.is_some() || self.meta.is_some() {
            let header = if self.width < 360. {
                col().gap(4.)
            } else {
                row().center_y().gap(12.)
            };
            plate = plate.child(
                header
                    .w_full()
                    .child(
                        col().grow(1.).min_w(0.).children(
                            self.kicker
                                .map(|k| ornament::section_label(p, "kicker", &k, 2)),
                        ),
                    )
                    .children(self.meta.map(|m| {
                        text(m)
                            .key("metadata")
                            .font(p.tabular(p.meta()))
                            .color(p.muted())
                            .wrap()
                            .shrink()
                    })),
            );
            if !overline && idiom.header != HeaderStyle::Masthead {
                plate = plate.child(ornament::divider(p, "rule"))
            }
        }
        if overline {
            plate = plate.child(el().w_full().h(5.).fill(p.text()).a11y_hidden())
        }
        let title = if idiom.stacked_titles || idiom.band_titles || idiom.slanted_titles {
            Headline::new("headline", self.title)
                .measure(self.width)
                .build(p)
        } else {
            let copy = p.format_title(&self.title);
            let mut face = p.headline();
            let room = if idiom.header == HeaderStyle::Cartouche {
                self.width - 24.
            } else {
                self.width
            };
            let natural = rune::text::measure(&copy, &[], face, None).0.max(1.);
            face.size = (face.size * room / natural)
                .min(self.width * 0.115)
                .clamp(22., 82.)
                .floor();
            face.line_height = (face.size * 1.12).ceil();
            let heading = text(copy)
                .key("headline")
                .font(face)
                .role("heading")
                .level(1)
                .w_full()
                .wrap()
                .color(p.text())
                .selectable(true);
            match idiom.header {
                HeaderStyle::Masthead => col()
                    .w_full()
                    .gap(8.)
                    .child(heading.align(rune::Align::Center))
                    .child(ornament::divider_in(
                        p,
                        "masthead-rule",
                        p.spec.border_strong,
                    )),
                HeaderStyle::Cartouche => row()
                    .key("cartouche")
                    .px(12.)
                    .py(6.)
                    .fill(p.spec.header_fill)
                    .child(heading.color(p.spec.header_ink)),
                _ if p.theme == DirectionTheme::EvangelionNerv => col()
                    .w_full()
                    .gap(3.)
                    .child(heading)
                    .child(el().h(3.).w_full().fill(p.accent()).a11y_hidden()),
                _ => heading,
            }
        };
        plate.child(title).children(self.subtitle.map(|s| {
            text(s)
                .key("subtitle")
                .font(p.reading())
                .color(p.muted())
                .w_full()
                .wrap()
                .selectable(true)
        }))
    }
}

pub struct Metric {
    key: String,
    value: String,
    caption: String,
    unit: String,
    ink: Option<Color>,
}
impl Metric {
    pub fn new(key: impl Into<String>, value: impl ToString, caption: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.to_string(),
            caption: caption.into(),
            unit: String::new(),
            ink: None,
        }
    }
    pub fn unit(mut self, u: impl Into<String>) -> Self {
        self.unit = u.into();
        self
    }
    pub fn ink(mut self, c: Color) -> Self {
        self.ink = Some(c);
        self
    }
    fn cell(self, p: Paint, lead: bool) -> El {
        let face = if lead { p.headline() } else { p.display() };
        col()
            .key(self.key)
            .min_w(0.)
            .gap(4.)
            .child(
                row()
                    .items_baseline()
                    .gap(4.)
                    .child(
                        text(self.value)
                            .font(p.tabular(face))
                            .color(self.ink.unwrap_or(p.text()))
                            .truncate()
                            .shrink(),
                    )
                    .children(
                        (!self.unit.is_empty())
                            .then(|| text(self.unit).font(p.meta()).color(p.muted())),
                    ),
            )
            .child(
                text(p.format_label(&self.caption))
                    .font(p.meta())
                    .color(p.muted())
                    .wrap(),
            )
    }
}
pub struct BentoGrid {
    key: String,
    lead: Option<Metric>,
    items: Vec<Metric>,
}
pub type MetricStrip = BentoGrid;
impl BentoGrid {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            lead: None,
            items: vec![],
        }
    }
    pub fn lead(mut self, m: Metric) -> Self {
        self.lead = Some(m);
        self
    }
    pub fn item(mut self, m: Metric) -> Self {
        self.items.push(m);
        self
    }
    pub fn build(self, p: Paint) -> El {
        let mut cells = self
            .lead
            .into_iter()
            .chain(self.items)
            .enumerate()
            .map(|(i, m)| m.cell(p, i == 0));
        let strip = row().key(self.key).items_stretch().w_full();
        if p.spec.idiom.chart == ChartStyle::Cells || p.theme == DirectionTheme::EvangelionNerv {
            return strip
                .border(1., p.spec.border_strong)
                .children(cells.enumerate().map(|(i, c)| {
                    c.w(0.)
                        .grow(1.)
                        .px(10.)
                        .py(12.)
                        .fill(p.spec.bg_card)
                        .border_sides(
                            [0., 0., 0., if i == 0 { 0. } else { 1. }],
                            p.spec.border_strong,
                        )
                }));
        }
        if (surface::blocks(p) || p.spec.tiled_panes)
            && let Some(first) = cells.next()
        {
            let tile = |cell: El, seed| {
                if surface::blocks(p) {
                    surface::block(cell, p, seed)
                } else {
                    surface::apply(
                        cell.padding(14.),
                        p,
                        crate::SurfaceLevel::Card,
                        p.m.radii.lg,
                    )
                }
            };
            let lead = tile(first, 0);
            if cells.size_hint().0 == 0 {
                return strip.child(lead.w_full());
            }
            let mut tiles = strip
                .grid_columns(&[rune::GridTrack::new(0., 1.7), rune::GridTrack::new(0., 1.)])
                .gap(10.)
                .child(lead);
            tiles = tiles.child(
                col()
                    .min_w(0.)
                    .gap(10.)
                    .children(cells.enumerate().map(|(i, c)| tile(c, i + 1))),
            );
            return tiles;
        }
        strip
            .gap(16.)
            .py(14.)
            .border_sides([p.hair, 0., p.hair, 0.], p.spec.border)
            .children(cells.map(|c| c.w(0.).grow(1.)))
    }
}

pub struct Marginalia {
    main: El,
    note: El,
    rail: f32,
    breakpoint: f32,
    width: f32,
    gutter: f32,
}
impl Marginalia {
    pub fn new(main: El, note: El) -> Self {
        Self {
            main,
            note,
            rail: 212.,
            breakpoint: 700.,
            width: 0.,
            gutter: 28.,
        }
    }
    pub fn rail(mut self, w: f32) -> Self {
        self.rail = w.max(1.);
        self
    }
    pub fn breakpoint(mut self, w: f32) -> Self {
        self.breakpoint = w.max(0.);
        self
    }
    pub fn measure(mut self, w: f32) -> Self {
        self.width = w.max(0.);
        self
    }
    /// Measure the containing column. A later popover may widen the clearance lane.
    pub fn measured<S>(mut self, cx: &rune::Cx<S>, column: &str) -> Self {
        self.width = cx
            .layout_with(column, |r| r[2].floor())
            .unwrap_or(self.width);
        self
    }
    fn threshold(&self) -> f32 {
        self.breakpoint.max(self.gutter + self.rail + 220.)
    }
    /// Reserve space for adjacent open cards. Below the fit threshold notes stack.
    pub fn clearance(mut self, card_widths: &[f32]) -> Self {
        self.gutter = card_widths.iter().fold(28., |sum, w| sum + w.max(0.) + 8.);
        self
    }
    pub fn wide(&self) -> bool {
        self.width >= self.threshold()
    }
    /// Width available after applying rail, clearance and stacking rules.
    pub fn main_width(&self) -> f32 {
        if self.wide() {
            self.width - self.gutter - self.rail
        } else {
            self.width
        }
    }
    /// Place a rail-triggered card and each deeper card towards the reserved lane.
    pub fn popover(&self, popover: Popover) -> Popover {
        popover
            .placement(if self.wide() {
                rune_kit::Placement::Left
            } else {
                rune_kit::Placement::Bottom
            })
            .gutter(8.)
    }
    /// Use the entire sidenote as the trigger so a right-aligned link cannot pull
    /// the card over the rail. `clearance` can reserve additional nested widths.
    pub fn note_popover(
        mut self,
        p: Paint,
        card: Popover,
        width: f32,
        layer: &mut Vec<El>,
    ) -> Self {
        let width = width.max(1.);
        self.gutter = self.gutter.max(width + 36.);
        self.note = self
            .popover(card.width(width))
            .trigger(self.note.w_full())
            .build(p.k, layer);
        self
    }
    pub fn build(self) -> El {
        if self.wide() {
            row()
                .w_full()
                .gap(self.gutter)
                .items_start()
                .child(col().grow(1.).min_w(0.).child(self.main))
                .child(col().w(self.rail).child(self.note))
        } else {
            col().w_full().gap(12.).child(self.main).child(self.note)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rail_collapses_and_reserves_cards() {
        for (w, wide) in [(699., false), (700., true)] {
            let mut rt = rune::Runtime::new(
                w,
                |w, _| {
                    Marginalia::new(
                        el().key("main").w_full().h(60.),
                        el().key("note").w_full().h(40.),
                    )
                    .measure(*w)
                    .build()
                },
                (w, 200.),
                rune::Env::new(false, 1.),
            );
            rt.frame(0.);
            let [x, y, width, _] = rt.presented("note").unwrap().0;
            let layout = Marginalia::new(el(), el()).measure(w);
            assert_eq!(layout.main_width(), rt.presented("main").unwrap().0[2]);
            assert_eq!(x > 0., wide);
            assert_eq!(y > 0., !wide);
            assert_eq!(width, if wide { 212. } else { w });
        }
        assert!(
            !Marginalia::new(el(), el())
                .measure(700.)
                .clearance(&[180., 180.])
                .wide()
        );
    }
    #[test]
    fn note_card_stays_inside_lane() {
        let mut rt = rune::Runtime::new(
            (),
            |_, cx| {
                let p = Paint::new(false, crate::Density::Standard, 1.).with_reduced_motion(true);
                let mut layer = Vec::new();
                let pair = Marginalia::new(
                    el().key("body-text").w_full().h(100.),
                    el().h(60.).child(text("Source")),
                )
                .clearance(&[180.])
                .measured(cx, "column")
                .note_popover(
                    p,
                    Popover::new("cite").open(true).child(text("Reference")),
                    180.,
                    &mut layer,
                )
                .build();
                col()
                    .key("column")
                    .w_full()
                    .h_full()
                    .pt(100.)
                    .child(pair)
                    .children(layer)
            },
            (960., 480.),
            rune::Env::new(false, 1.),
        );
        rt.frame(0.);
        rt.frame(0.02);
        rt.settle_all();
        rt.frame(0.02);
        let [x, _, w, _] = rt.presented("cite-content").unwrap().0;
        let prose = rt.presented("body-text").unwrap().0;
        assert!(
            x >= prose[0] + prose[2] && x + w <= 960. - 212.,
            "{prose:?} card {x} {w}"
        );
    }
    #[test]
    fn mastheads_and_strips() {
        for theme in [
            DirectionTheme::SwissTypographic,
            DirectionTheme::RawText,
            DirectionTheme::RetroWin95,
            DirectionTheme::EvangelionNerv,
            DirectionTheme::LiveDither,
            DirectionTheme::HardwareSpecimen,
            DirectionTheme::TufteDataInk,
        ] {
            let mut rt = rune::Runtime::new(
                theme,
                |t, _| {
                    let p = Paint::themed(*t, false, crate::Density::Standard, 1.);
                    col()
                        .w_full()
                        .child(
                            TitlePlate::new("title", "The price of a bit")
                                .kicker("Essay")
                                .meta("01")
                                .subtitle("Information theory")
                                .measure(720.)
                                .build(p),
                        )
                        .child(
                            BentoGrid::new("metrics")
                                .lead(Metric::new("lead", 12, "Rate"))
                                .item(Metric::new("second", 42, "Count"))
                                .item(Metric::new("third", 13, "Time").unit("s"))
                                .build(p),
                        )
                },
                (720., 600.),
                rune::Env::new(false, 1.),
            );
            rt.frame(0.);
            let p = Paint::themed(theme, false, crate::Density::Standard, 1.);
            assert!((rt.presented("subtitle").unwrap().0[3] - p.reading().line_height).abs() <= 1.);
            let lead = rt.presented("lead").unwrap().0;
            let second = rt.presented("second").unwrap().0;
            assert!(second[0] > lead[0]);
            if theme == DirectionTheme::LiveDither {
                assert!(lead[2] > second[2] * 1.5, "{lead:?} {second:?}")
            }
        }
    }
}
