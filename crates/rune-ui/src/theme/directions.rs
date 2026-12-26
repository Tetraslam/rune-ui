//! Named design directions, ordered by release tier.
use crate::surface::ThemeTier;
use std::sync::OnceLock;

use crate::settings::ShellStyle;
use crate::theme::Density;
use crate::theme::spec::{DirectionCategory, ThemeSpec};

#[path = "directions_editorial.rs"]
mod editorial;
#[path = "directions_expressive.rs"]
mod expressive;
#[path = "directions_technical.rs"]
mod technical;

/// Every design direction in the kit. Each variant provides distinct Light and Dark [`ThemeSpec`]s
/// governing surfaces, inks, accents, border geometry, elevation physics, radii, typography, and motion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum DirectionTheme {
    #[default]
    BraunFunctionalism,
    WarmPaper,
    HardwareSpecimen,
    EvangelionNerv,
    TufteDataInk,
    SwissTypographic,
    RawText,
    LiveDither,
    Lens,
    Painterly,
    UkiyoeWoodblock,
    FrutigerAero,
    RisographZine,
    Blueprint,
    IlluminatedManuscript,
    ArtDeco,
    MuseumArchive,
    KineticMenu,
    RetroClassicMac,
    RetroWin95,
    GameBoyDmg,
    TransitSignage,
    ReceiptThermal,
    EditorialGrandeur,
    HandDrawnSketch,
    Neobrutalism,
    Pico8,
}
pub const THEME_COUNT: usize = 27;

impl DirectionTheme {
    /// Stable default picker order. Experimental directions require explicit opt-in.
    pub const VANGUARD: &'static [Self] = Self::ALL.split_at(Self::HandDrawnSketch as usize).0;
    pub const EXPERIMENTAL: &'static [Self] = Self::ALL.split_at(Self::HandDrawnSketch as usize).1;
    pub const ALL: [Self; THEME_COUNT] = [
        Self::BraunFunctionalism,
        Self::WarmPaper,
        Self::HardwareSpecimen,
        Self::EvangelionNerv,
        Self::TufteDataInk,
        Self::SwissTypographic,
        Self::RawText,
        Self::LiveDither,
        Self::Lens,
        Self::Painterly,
        Self::UkiyoeWoodblock,
        Self::FrutigerAero,
        Self::RisographZine,
        Self::Blueprint,
        Self::IlluminatedManuscript,
        Self::ArtDeco,
        Self::MuseumArchive,
        Self::KineticMenu,
        Self::RetroClassicMac,
        Self::RetroWin95,
        Self::GameBoyDmg,
        Self::TransitSignage,
        Self::ReceiptThermal,
        Self::EditorialGrandeur,
        Self::HandDrawnSketch,
        Self::Neobrutalism,
        Self::Pico8,
    ];
    pub const fn all() -> &'static [Self] {
        &Self::ALL
    }
    pub const fn tier(self) -> ThemeTier {
        if self.index() < Self::VANGUARD.len() {
            ThemeTier::Vanguard
        } else {
            ThemeTier::Experimental
        }
    }
    // Legacy studio-motion fixtures outside the catalogue.
    #[cfg(test)]
    #[allow(non_upper_case_globals)]
    pub const BentoGrid: Self = Self::LiveDither;

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::WarmPaper => "warm-paper",
            Self::EditorialGrandeur => "editorial-grandeur",
            Self::TufteDataInk => "tufte-data-ink",
            Self::MuseumArchive => "museum-archive",
            Self::IlluminatedManuscript => "illuminated-manuscript",
            Self::UkiyoeWoodblock => "ukiyo-e-woodblock",
            Self::RisographZine => "risograph-zine",
            Self::HandDrawnSketch => "hand-drawn-sketch",
            Self::HardwareSpecimen => "hardware-specimen",
            Self::BraunFunctionalism => "braun-functionalism",
            Self::RawText => "raw-text",
            Self::Blueprint => "blueprint",
            Self::EvangelionNerv => "evangelion-nerv",
            Self::ReceiptThermal => "receipt-thermal",
            Self::SwissTypographic => "swiss-typographic",
            Self::TransitSignage => "transit-signage",
            Self::KineticMenu => "kinetic-menu",
            Self::Neobrutalism => "neobrutalism",
            Self::LiveDither => "live-dither",
            Self::Lens => "lens",
            Self::Painterly => "painterly",
            Self::ArtDeco => "art-deco",
            Self::RetroClassicMac => "retro-classic-mac",
            Self::RetroWin95 => "retro-win95",
            Self::FrutigerAero => "frutiger-aero",
            Self::GameBoyDmg => "game-boy-dmg",
            Self::Pico8 => "pico-8",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "illustrated-serif" => Some(Self::WarmPaper),
            "editorial-magazine" => Some(Self::EditorialGrandeur),
            "scrapbook" => Some(Self::HandDrawnSketch),
            "native-material" => Some(Self::RawText),
            "schematic" => Some(Self::Blueprint),
            "fui" => Some(Self::HardwareSpecimen),
            "bento-grid" => Some(Self::LiveDither),
            "title-card" => Some(Self::EvangelionNerv),
            "bauhaus" => Some(Self::SwissTypographic),
            "constructivism" => Some(Self::KineticMenu),
            "memphis" => Some(Self::Neobrutalism),
            "acid-graphics" => Some(Self::LiveDither),
            "greco-futurism" => Some(Self::ArtDeco),
            "solarpunk" => Some(Self::WarmPaper),
            "skeuomorphism" => Some(Self::FrutigerAero),
            "y2k-chrome" => Some(Self::FrutigerAero),
            _ => Self::ALL.into_iter().find(|t| t.id() == id),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::WarmPaper => "Warm Paper",
            Self::EditorialGrandeur => "Editorial Grandeur",
            Self::TufteDataInk => "Tufte Data-Ink",
            Self::MuseumArchive => "Museum Archive",
            Self::IlluminatedManuscript => "Illuminated Manuscript",
            Self::UkiyoeWoodblock => "Ukiyo-e Woodblock",
            Self::RisographZine => "Risograph Zine",
            Self::HandDrawnSketch => "Hand-Drawn Sketch",
            Self::HardwareSpecimen => "Hardware Specimen",
            Self::BraunFunctionalism => "Braun Functionalism",
            Self::RawText => "Raw Text",
            Self::Blueprint => "Blueprint",
            Self::EvangelionNerv => "Evangelion / NERV",
            Self::ReceiptThermal => "Thermal Receipt",
            Self::SwissTypographic => "Swiss Typographic",
            Self::TransitSignage => "Transit Signage",
            Self::KineticMenu => "Kinetic Menu",
            Self::Neobrutalism => "Neobrutalism",
            Self::LiveDither => "Live Dither",
            Self::Lens => "Lens (KyoAni)",
            Self::Painterly => "Painterly",
            Self::ArtDeco => "Art Deco",
            Self::RetroClassicMac => "Retro OS · Classic Mac",
            Self::RetroWin95 => "Retro OS · Win95",
            Self::FrutigerAero => "Frutiger Aero",
            Self::GameBoyDmg => "Game Boy · DMG",
            Self::Pico8 => "8-Bit · PICO-8",
        }
    }

    pub const fn category(self) -> DirectionCategory {
        match self {
            Self::WarmPaper
            | Self::EditorialGrandeur
            | Self::TufteDataInk
            | Self::MuseumArchive
            | Self::IlluminatedManuscript
            | Self::UkiyoeWoodblock
            | Self::RisographZine
            | Self::HandDrawnSketch => DirectionCategory::Editorial,

            Self::HardwareSpecimen | Self::RawText | Self::Blueprint | Self::EvangelionNerv | Self::ReceiptThermal => {
                DirectionCategory::Technical
            }

            Self::BraunFunctionalism | Self::SwissTypographic | Self::TransitSignage | Self::ArtDeco => DirectionCategory::Modernist,

            Self::LiveDither | Self::Lens | Self::Painterly => DirectionCategory::Atmospheric,

            Self::KineticMenu | Self::Neobrutalism => DirectionCategory::Expressive,

            Self::RetroClassicMac | Self::RetroWin95 | Self::FrutigerAero | Self::GameBoyDmg | Self::Pico8 => DirectionCategory::Retro,
        }
    }

    pub const fn summary(self) -> &'static str {
        match self {
            Self::WarmPaper => "Stepped warm paper, ink-overlay states, viridian for what is yours, clear fields where you write.",
            Self::EditorialGrandeur => "A Didone masthead on cotton stock, with claret small capitals and double rules.",
            Self::TufteDataInk => "ET Book on its own near-white. Rules instead of boxes, nothing that is not data.",
            Self::MuseumArchive => "A linen mount, serif object titles and monospaced accession labels under glass.",
            Self::IlluminatedManuscript => "Vellum and iron-gall ink, rubrication for what begins, gold for the frame.",
            Self::UkiyoeWoodblock => "Flat pigment planes, a sumi key line, a bokashi sky, the title in a cartouche.",
            Self::RisographZine => "Two spot inks on uncoated stock, the second printed a point out of register.",
            Self::HandDrawnSketch => "Archival paper by day, a drafting board by night: pen rules and hatched fields.",
            Self::HardwareSpecimen => "A documented machine: light type, mono field names, a cell grid, green for live.",
            Self::BraunFunctionalism => "Off-white and grey, black keys, one signal: orange by day, the ET55's yellow by night.",
            Self::RawText => "The page is a plain-text document. Markdown is the chrome; links are blue.",
            Self::Blueprint => "White line on Prussian blue, a drafting grid, field names in ruled cells.",
            Self::EvangelionNerv => "Condensed instrument labels, amber structure and an inverted red plate for intervention.",
            Self::ReceiptThermal => "A till roll on the counter: one mono measure, perforated rules, inverse print.",
            Self::SwissTypographic => "A flat white field, one grotesque in two weights, shared axes, red used once.",
            Self::TransitSignage => "Enamel signs by day, amber light boxes at night. Route discs mark each destination.",
            Self::KineticMenu => "Vermilion selection slabs, condensed headlines and upright rows on poster stock.",
            Self::Neobrutalism => "Flat colour, a two-point black line, a hard shadow that closes when you press.",
            Self::LiveDither => "Ordered grain in the margins, with a warp that responds to focus and hover.",
            Self::Lens => "Window light on a pale ground: one sharp reading surface in front of soft atmosphere.",
            Self::Painterly => "Pigment pooling in the ground, a crisp hairlined sheet lying on it.",
            Self::ArtDeco => "A San Francisco lobby: cream stone, old bronze lettering, a double rule for the cornice.",
            Self::RetroClassicMac => "System 7: white windows on a one-point line, a pinstriped title, Chicago.",
            Self::RetroWin95 => "Grey control surfaces, raised to press and sunken to fill, a solid navy caption.",
            Self::FrutigerAero => "Sky and water behind glass. Gloss is kept for what you can press.",
            Self::GameBoyDmg => "Olive LCD by day, backlit phosphor by night. Selection reverses the cells.",
            Self::Pico8 => "Sixteen console colours, pixel lettering and a red or plum caption bar.",
        }
    }

    /// The font files this direction sets type in: the core trio plus its own display faces.
    /// Pass it to `AppSpec::fonts` in place of [`fonts::FONTS`](crate::fonts::FONTS) to bundle
    /// only what one direction needs.
    pub fn fonts(self) -> &'static [&'static [u8]] {
        static CACHE: [OnceLock<Vec<&'static [u8]>>; THEME_COUNT] = [const { OnceLock::new() }; THEME_COUNT];
        CACHE[self.index()].get_or_init(|| {
            let voice = self.spec(false).type_voice;
            let mut files: Vec<&'static [u8]> = crate::fonts::CORE.to_vec();
            let families = [
                voice.display_family,
                voice.body_family,
                voice.mono_family,
                voice.label_family,
                voice.meta_family,
                voice.reading_family,
            ];
            for family in families {
                for &file in crate::fonts::files(family) {
                    if !files.contains(&file) {
                        files.push(file);
                    }
                }
            }
            files
        })
    }

    /// Cached resolved [`ThemeSpec`] for this direction and appearance.
    pub fn spec(self, dark: bool) -> &'static ThemeSpec {
        static CACHE: [[OnceLock<ThemeSpec>; 2]; THEME_COUNT] =
            [const { [const { OnceLock::new() }; 2] }; THEME_COUNT];
        CACHE[self.index()][usize::from(dark)].get_or_init(|| self.build_spec(dark))
    }

    pub fn recommended_shell(self) -> ShellStyle {
        self.spec(false).recommended_shell
    }

    pub fn recommended_density(self) -> Density {
        self.spec(false).recommended_density
    }

    fn build_spec(self, dark: bool) -> ThemeSpec {
        match self {
            Self::WarmPaper
            | Self::EditorialGrandeur
            | Self::TufteDataInk
            | Self::MuseumArchive
            | Self::IlluminatedManuscript
            | Self::UkiyoeWoodblock
            | Self::RisographZine
            | Self::HandDrawnSketch => editorial::build(self, dark),

            Self::HardwareSpecimen
            | Self::BraunFunctionalism
            | Self::RawText
            | Self::Blueprint
            | Self::EvangelionNerv
            | Self::ReceiptThermal
            | Self::SwissTypographic
            | Self::TransitSignage => technical::build(self, dark),

            _ => expressive::build(self, dark),
        }
    }
}
