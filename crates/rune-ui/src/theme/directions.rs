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
            Self::WarmPaper => "Stepped warm ivory paper, ink overlays, one ember signal.",
            Self::IllustratedSerif => "Sunlit terrace serif & terracotta-sage, twilight lantern dark.",
            Self::EditorialGrandeur => "Palladium alabaster & obsidian folio, monumental restraint.",
            Self::EditorialMagazine => "Crisp newsprint grid, bold serif headlines, vermilion markers.",
            Self::TufteDataInk => "Maximum data, minimum chrome, ivory ET Book typography.",
            Self::MuseumArchive => "Archival rag paper, specimen tags, botanical slate vitrine.",
            Self::IlluminatedManuscript => "Vellum parchment, iron-gall ink, rubrication & gold leaf.",
            Self::UkiyoeWoodblock => "Washi planes, carved sumi key-blocks, bero-ai & beni.",
            Self::RisographZine => "Two-ink spot overprint: fluorescent rose & riso cobalt.",
            Self::Scrapbook => "Postcard paper layers, postage-stamp orange & indigo ink.",
            Self::HandDrawnSketch => "Whiteboard & chalkboard studio with crisp marker accents.",
            Self::HardwareSpecimen => "Anodized chassis & rack console, phosphor-green clarity.",
            Self::BraunFunctionalism => "Dieter Rams stone-gray & off-white, one signal orange.",
            Self::RawText => "Content as design: crisp monospace document, bare chrome.",
            Self::NativeMaterial => "Terminal-calibrated ANSI palette, medium-native restraint.",
            Self::Blueprint => "Prussian cyanotype drafting blue & orthographic white lines.",
            Self::Schematic => "Industrial control-panel charcoal, cream & cadmium yellow.",
            Self::Fui => "Thin-line telemetry grid, optical ice-cyan & operational amber.",
            Self::EvangelionNerv => "NERV ops console: stark black, emergency amber & crimson.",
            Self::ReceiptThermal => "Narrow mono thermal print, carbon ink & dotted rules.",
            Self::SwissTypographic => "Rigorous flat grid, stark monochrome & Swiss vermilion.",
            Self::TransitSignage => "Vignelli wayfinding bands, bold sans & route-coded color.",
            Self::BentoGrid => "Clean modular ceramic tiles, balanced elevation & cobalt.",
            Self::TitleCard => "Extreme serif/sans contrast, stark black-and-white hard cuts.",
            Self::KineticMenu => "High-contrast scarlet, black & white with angular energy.",
            Self::Neobrutalism => "Flat saturated color, 2pt black borders, hard offset shadows.",
            Self::Bauhaus => "Weimar geometric planes with primary red, blue & yellow.",
            Self::Constructivism => "Bold poster stock, soot black & revolutionary red wedge.",
            Self::Memphis => "Sottsass graphic cream, heavy black rules, teal & coral.",
            Self::AcidGraphics => "Rave-flyer ultraviolet & pitch black with acid lime.",
            Self::LiveDither => "Deep dormant blue-slate waking into emerald active signal.",
            Self::Lens => "Soft pastel sky & twilight cobalt with gentle optical bloom.",
            Self::Painterly => "Watercolor rag backdrop & pigment ochre behind crisp UI.",
            Self::GrecoFuturism => "Travertine stone, Aegean sky & open classical proportion.",
            Self::ArtDeco => "San Francisco cream travertine, stepped rules & old bronze.",
            Self::Solarpunk => "Warm sunlit linen, lush botanical green & sunflower gold.",
            Self::Skeuomorphism => "Tactile brushed aluminum & leather console, sculpted bevels.",
            Self::RetroClassicMac => "System 7 platinum chrome, crisp 1pt rules & desktop clarity.",
            Self::RetroWin95 => "Authentic 95/98 silver bevels, sunken fields & navy active bar.",
            Self::FrutigerAero => "Airy sky & water glass, glossy cerulean & leaf highlights.",
            Self::Y2kChrome => "Brushed liquid silver-chrome, ice translucency & electric blue.",
            Self::GameBoyDmg => "Classic 4-shade olive LCD matrix with crisp 2px pixel borders.",
            Self::Pico8 => "Fantasy console 16-color midnight navy, peach & pixel grit.",
        }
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
