//! All 43 named design-direction themes covering every direction in `tetrastack/directions/`,
//! each with crafted Light and Dark appearances.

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
    // --- Editorial & Print (11) ---
    WarmPaper = 0,
    IllustratedSerif = 1,
    EditorialGrandeur = 2,
    EditorialMagazine = 3,
    TufteDataInk = 4,
    MuseumArchive = 5,
    IlluminatedManuscript = 6,
    UkiyoeWoodblock = 7,
    RisographZine = 8,
    Scrapbook = 9,
    HandDrawnSketch = 10,

    // --- Technical & Modernist (12) ---
    HardwareSpecimen = 11,
    #[default]
    BraunFunctionalism = 12,
    RawText = 13,
    NativeMaterial = 14,
    Blueprint = 15,
    Schematic = 16,
    Fui = 17,
    EvangelionNerv = 18,
    ReceiptThermal = 19,
    SwissTypographic = 20,
    TransitSignage = 21,
    BentoGrid = 22,

    // --- Expressive, Atmospheric & Retro (20) ---
    TitleCard = 23,
    KineticMenu = 24,
    Neobrutalism = 25,
    Bauhaus = 26,
    Constructivism = 27,
    Memphis = 28,
    AcidGraphics = 29,
    LiveDither = 30,
    Lens = 31,
    Painterly = 32,
    GrecoFuturism = 33,
    ArtDeco = 34,
    Solarpunk = 35,
    Skeuomorphism = 36,
    RetroClassicMac = 37,
    RetroWin95 = 38,
    FrutigerAero = 39,
    Y2kChrome = 40,
    GameBoyDmg = 41,
    Pico8 = 42,
}

pub const THEME_COUNT: usize = 43;

impl DirectionTheme {
    pub const ALL: [DirectionTheme; THEME_COUNT] = [
        Self::WarmPaper,
        Self::IllustratedSerif,
        Self::EditorialGrandeur,
        Self::EditorialMagazine,
        Self::TufteDataInk,
        Self::MuseumArchive,
        Self::IlluminatedManuscript,
        Self::UkiyoeWoodblock,
        Self::RisographZine,
        Self::Scrapbook,
        Self::HandDrawnSketch,
        Self::HardwareSpecimen,
        Self::BraunFunctionalism,
        Self::RawText,
        Self::NativeMaterial,
        Self::Blueprint,
        Self::Schematic,
        Self::Fui,
        Self::EvangelionNerv,
        Self::ReceiptThermal,
        Self::SwissTypographic,
        Self::TransitSignage,
        Self::BentoGrid,
        Self::TitleCard,
        Self::KineticMenu,
        Self::Neobrutalism,
        Self::Bauhaus,
        Self::Constructivism,
        Self::Memphis,
        Self::AcidGraphics,
        Self::LiveDither,
        Self::Lens,
        Self::Painterly,
        Self::GrecoFuturism,
        Self::ArtDeco,
        Self::Solarpunk,
        Self::Skeuomorphism,
        Self::RetroClassicMac,
        Self::RetroWin95,
        Self::FrutigerAero,
        Self::Y2kChrome,
        Self::GameBoyDmg,
        Self::Pico8,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::WarmPaper => "warm-paper",
            Self::IllustratedSerif => "illustrated-serif",
            Self::EditorialGrandeur => "editorial-grandeur",
            Self::EditorialMagazine => "editorial-magazine",
            Self::TufteDataInk => "tufte-data-ink",
            Self::MuseumArchive => "museum-archive",
            Self::IlluminatedManuscript => "illuminated-manuscript",
            Self::UkiyoeWoodblock => "ukiyo-e-woodblock",
            Self::RisographZine => "risograph-zine",
            Self::Scrapbook => "scrapbook",
            Self::HandDrawnSketch => "hand-drawn-sketch",
            Self::HardwareSpecimen => "hardware-specimen",
            Self::BraunFunctionalism => "braun-functionalism",
            Self::RawText => "raw-text",
            Self::NativeMaterial => "native-material",
            Self::Blueprint => "blueprint",
            Self::Schematic => "schematic",
            Self::Fui => "fui",
            Self::EvangelionNerv => "evangelion-nerv",
            Self::ReceiptThermal => "receipt-thermal",
            Self::SwissTypographic => "swiss-typographic",
            Self::TransitSignage => "transit-signage",
            Self::BentoGrid => "bento-grid",
            Self::TitleCard => "title-card",
            Self::KineticMenu => "kinetic-menu",
            Self::Neobrutalism => "neobrutalism",
            Self::Bauhaus => "bauhaus",
            Self::Constructivism => "constructivism",
            Self::Memphis => "memphis",
            Self::AcidGraphics => "acid-graphics",
            Self::LiveDither => "live-dither",
            Self::Lens => "lens",
            Self::Painterly => "painterly",
            Self::GrecoFuturism => "greco-futurism",
            Self::ArtDeco => "art-deco",
            Self::Solarpunk => "solarpunk",
            Self::Skeuomorphism => "skeuomorphism",
            Self::RetroClassicMac => "retro-classic-mac",
            Self::RetroWin95 => "retro-win95",
            Self::FrutigerAero => "frutiger-aero",
            Self::Y2kChrome => "y2k-chrome",
            Self::GameBoyDmg => "game-boy-dmg",
            Self::Pico8 => "pico-8",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.id() == id)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::WarmPaper => "Warm Paper",
            Self::IllustratedSerif => "Illustrated Serif",
            Self::EditorialGrandeur => "Editorial Grandeur",
            Self::EditorialMagazine => "Editorial Magazine",
            Self::TufteDataInk => "Tufte Data-Ink",
            Self::MuseumArchive => "Museum Archive",
            Self::IlluminatedManuscript => "Illuminated Manuscript",
            Self::UkiyoeWoodblock => "Ukiyo-e Woodblock",
            Self::RisographZine => "Risograph Zine",
            Self::Scrapbook => "Scrapbook",
            Self::HandDrawnSketch => "Hand-Drawn Sketch",
            Self::HardwareSpecimen => "Hardware Specimen",
            Self::BraunFunctionalism => "Braun Functionalism",
            Self::RawText => "Raw Text",
            Self::NativeMaterial => "Native Material",
            Self::Blueprint => "Blueprint",
            Self::Schematic => "Control Schematic",
            Self::Fui => "FUI Telemetry",
            Self::EvangelionNerv => "Evangelion / NERV",
            Self::ReceiptThermal => "Thermal Receipt",
            Self::SwissTypographic => "Swiss Typographic",
            Self::TransitSignage => "Transit Signage",
            Self::BentoGrid => "Bento Grid",
            Self::TitleCard => "Title Card",
            Self::KineticMenu => "Kinetic Menu",
            Self::Neobrutalism => "Neobrutalism",
            Self::Bauhaus => "Bauhaus",
            Self::Constructivism => "Constructivism",
            Self::Memphis => "Memphis",
            Self::AcidGraphics => "Acid Graphics",
            Self::LiveDither => "Live Dither",
            Self::Lens => "Lens (KyoAni)",
            Self::Painterly => "Painterly",
            Self::GrecoFuturism => "Greco-Futurism",
            Self::ArtDeco => "Art Deco",
            Self::Solarpunk => "Solarpunk",
            Self::Skeuomorphism => "Skeuomorphism",
            Self::RetroClassicMac => "Retro OS · Classic Mac",
            Self::RetroWin95 => "Retro OS · Win95",
            Self::FrutigerAero => "Frutiger Aero",
            Self::Y2kChrome => "Y2K Chrome",
            Self::GameBoyDmg => "Game Boy · DMG",
            Self::Pico8 => "8-Bit · PICO-8",
        }
    }

    pub const fn category(self) -> DirectionCategory {
        match self {
            Self::WarmPaper
            | Self::IllustratedSerif
            | Self::EditorialGrandeur
            | Self::EditorialMagazine
            | Self::TufteDataInk
            | Self::MuseumArchive
            | Self::IlluminatedManuscript
            | Self::UkiyoeWoodblock
            | Self::RisographZine
            | Self::Scrapbook
            | Self::HandDrawnSketch => DirectionCategory::Editorial,

            Self::HardwareSpecimen
            | Self::RawText
            | Self::NativeMaterial
            | Self::Blueprint
            | Self::Schematic
            | Self::Fui
            | Self::EvangelionNerv
            | Self::ReceiptThermal => DirectionCategory::Technical,

            Self::BraunFunctionalism
            | Self::SwissTypographic
            | Self::TransitSignage
            | Self::BentoGrid
            | Self::Bauhaus
            | Self::ArtDeco => DirectionCategory::Modernist,

            Self::LiveDither | Self::Lens | Self::Painterly | Self::GrecoFuturism | Self::Solarpunk => {
                DirectionCategory::Atmospheric
            }

            Self::TitleCard
            | Self::KineticMenu
            | Self::Neobrutalism
            | Self::Constructivism
            | Self::Memphis
            | Self::AcidGraphics => DirectionCategory::Expressive,

            Self::Skeuomorphism
            | Self::RetroClassicMac
            | Self::RetroWin95
            | Self::FrutigerAero
            | Self::Y2kChrome
            | Self::GameBoyDmg
            | Self::Pico8 => DirectionCategory::Retro,
        }
    }

    pub const fn summary(self) -> &'static str {
        match self {
            Self::WarmPaper => "Stepped warm paper, ink-overlay states, viridian for what is yours, a dither field where you write.",
            Self::IllustratedSerif => "A serif page with a sense of place: a sunlit terrace by day, lantern light by night.",
            Self::EditorialGrandeur => "A didone masthead over unprinted page. Hairlines, small capitals, no ornament.",
            Self::EditorialMagazine => "A hard grid, heavy serif headlines, condensed kickers in one section colour.",
            Self::TufteDataInk => "ET Book on its own near-white. Rules instead of boxes, nothing that is not data.",
            Self::MuseumArchive => "Laid paper, a serif object title, catalogue facts under ruled field labels.",
            Self::IlluminatedManuscript => "Vellum and iron-gall ink, rubrication for what begins, gold for the frame.",
            Self::UkiyoeWoodblock => "Flat pigment planes, a sumi key line, a bokashi sky, the title in a cartouche.",
            Self::RisographZine => "Two spot inks on uncoated stock, the second printed a point out of register.",
            Self::Scrapbook => "A kraft album page, white clippings, captions in a quick hand, one orange.",
            Self::HandDrawnSketch => "A whiteboard by day, a chalkboard by night: a marker hand and hachure fills.",
            Self::HardwareSpecimen => "A documented machine: light type, mono field names, a cell grid, green for live.",
            Self::BraunFunctionalism => "Off-white and grey, black keys, one signal: orange by day, the ET55's yellow by night.",
            Self::RawText => "The page is a plain-text document. Markdown is the chrome; links are blue.",
            Self::NativeMaterial => "An interface made of terminal cells: an ANSI palette and a block cursor.",
            Self::Blueprint => "White line on Prussian blue, a drafting grid, field names in ruled cells.",
            Self::Schematic => "Fine linework on charcoal, cream fields, cadmium yellow for what you operate.",
            Self::Fui => "One dot grid under everything, cold thin structure, amber only for what is operational.",
            Self::EvangelionNerv => "A restrained ops screen so a warning can take it over: orange structure, heavy mincho.",
            Self::ReceiptThermal => "A till roll on the counter: one mono measure, dotted rules, inverse print.",
            Self::SwissTypographic => "A flat white field, one grotesque in two weights, shared axes, red used once.",
            Self::TransitSignage => "Black sign bands with white lettering; colour only ever identifies a line.",
            Self::BentoGrid => "A pale ground and white tiles on generous corners, each a self-contained idea.",
            Self::TitleCard => "Black, white and a heavy mincho set large. The only accent is inversion.",
            Self::KineticMenu => "A red ground, black shapes, white for what you choose, one family of angles.",
            Self::Neobrutalism => "Flat colour, a two-point black line, a hard shadow that closes when you press.",
            Self::Bauhaus => "Colour assigned to zones: a yellow navigation plane, a blue band, red for the active.",
            Self::Constructivism => "Poster stock, soot black, one red that is the active force, the diagonal kept for titles.",
            Self::Memphis => "Laminate colours on a stable silhouette, the dense pattern confined to the ground.",
            Self::AcidGraphics => "Fluorescent yellow-green against violet: a heavy wide headline, mono for the logistics.",
            Self::LiveDither => "Dark and grainy, with a breathing dither field on the one surface that takes input.",
            Self::Lens => "Window light on a pale ground: one sharp reading surface in front of soft atmosphere.",
            Self::Painterly => "Pigment pooling in the ground, a crisp hairlined sheet lying on it.",
            Self::GrecoFuturism => "Sky and stone: an open ground, pale slabs, inscriptional capitals over a fine rule.",
            Self::ArtDeco => "A San Francisco lobby: cream stone, old bronze lettering, a double rule for the cornice.",
            Self::Solarpunk => "Sage linen and leaf green under one warm sun, in a soft old-style with nouveau curves.",
            Self::Skeuomorphism => "Pinstripes, grouped white cards and a gel bar by day; brushed metal and an amber lamp by night.",
            Self::RetroClassicMac => "System 7: white windows on a one-point line, a pinstriped title, Chicago.",
            Self::RetroWin95 => "Grey control surfaces, raised to press and sunken to fill, a solid navy caption.",
            Self::FrutigerAero => "Sky and water behind glass. Gloss is kept for what you can press.",
            Self::Y2kChrome => "Brushed silver and lozenge gels by day, a gunmetal player with a green readout by night.",
            Self::GameBoyDmg => "The DMG's four shades and its cell grid. Selection is a pointing marker.",
            Self::Pico8 => "Sixteen fixed colours, a red caption bar, flat fills with no rims.",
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
            | Self::IllustratedSerif
            | Self::EditorialGrandeur
            | Self::EditorialMagazine
            | Self::TufteDataInk
            | Self::MuseumArchive
            | Self::IlluminatedManuscript
            | Self::UkiyoeWoodblock
            | Self::RisographZine
            | Self::Scrapbook
            | Self::HandDrawnSketch => editorial::build(self, dark),

            Self::HardwareSpecimen
            | Self::BraunFunctionalism
            | Self::RawText
            | Self::NativeMaterial
            | Self::Blueprint
            | Self::Schematic
            | Self::Fui
            | Self::EvangelionNerv
            | Self::ReceiptThermal
            | Self::SwissTypographic
            | Self::TransitSignage
            | Self::BentoGrid => technical::build(self, dark),

            _ => expressive::build(self, dark),
        }
    }
}
