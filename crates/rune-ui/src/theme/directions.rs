//! The six trial directions, and the palettes [`DirectionTheme::Specimen`] can be set in.

use std::sync::OnceLock;

use crate::settings::ShellStyle;
use crate::theme::Density;
use crate::theme::spec::{DirectionCategory, ThemeSpec};

#[path = "recipes.rs"]
mod recipes;

/// Every design direction in the kit. Each provides Light and Dark [`ThemeSpec`]s governing
/// surfaces, inks, borders, elevation, radii, typography and motion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum DirectionTheme {
    #[default]
    Studio,
    Editorial,
    Specimen,
    Drafting,
    Computah,
    Dither,
}

pub const THEME_COUNT: usize = 6;

impl DirectionTheme {
    /// Every direction, in picker order.
    pub const ALL: [Self; THEME_COUNT] =
        [Self::Studio, Self::Editorial, Self::Specimen, Self::Drafting, Self::Computah, Self::Dither];
    /// The shipping set, which is all of them.
    pub const VANGUARD: &'static [Self] = &Self::ALL;

    pub const fn all() -> &'static [Self] {
        &Self::ALL
    }

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::Studio => "studio",
            Self::Editorial => "editorial",
            Self::Specimen => "specimen",
            Self::Drafting => "drafting",
            Self::Computah => "computah",
            Self::Dither => "dither",
        }
    }

    /// The direction called `id`. Preferences saved by v1 land on the nearest survivor; a v1
    /// direction with no successor is `None`, so the caller falls back to its default.
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "braun-functionalism" => Some(Self::Studio),
            "warm-paper" | "tufte-data-ink" | "editorial-grandeur" | "museum-archive" => Some(Self::Editorial),
            "hardware-specimen" => Some(Self::Specimen),
            "blueprint" => Some(Self::Drafting),
            "raw-text" | "receipt-thermal" | "retro-classic-mac" => Some(Self::Computah),
            "live-dither" => Some(Self::Dither),
            _ => Self::ALL.into_iter().find(|t| t.id() == id),
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Studio => "Studio",
            Self::Editorial => "Editorial",
            Self::Specimen => "Specimen",
            Self::Drafting => "Drafting",
            Self::Computah => "Computah",
            Self::Dither => "Dither",
        }
    }

    pub const fn category(self) -> DirectionCategory {
        match self {
            Self::Studio => DirectionCategory::Modernist,
            Self::Editorial => DirectionCategory::Editorial,
            Self::Specimen | Self::Drafting => DirectionCategory::Technical,
            Self::Computah => DirectionCategory::Retro,
            Self::Dither => DirectionCategory::Atmospheric,
        }
    }

    pub const fn summary(self) -> &'static str {
        match self {
            Self::Studio => "Crisp sheets on warm stock, four ink tiers, contact and ambient shadow.",
            Self::Editorial => "Source Serif for reading, Inter for the chrome, claret on archival paper.",
            Self::Specimen => "A documented machine: mono field names, flat panels, twenty palettes.",
            Self::Drafting => "Graphite on cotton vellum, chalk on charcoal, redlines in vermilion and ochre.",
            Self::Computah => "Framed cards on desk stone by day, a thermal receipt by night.",
            Self::Dither => "An ordered dither that wakes under focus, with clean text everywhere else.",
        }
    }

    /// The font files this direction sets type in: the core faces plus its own.
    /// Pass it to `AppSpec::fonts` in place of [`fonts::FONTS`](crate::fonts::FONTS) to bundle
    /// only what one direction needs.
    pub fn fonts(self) -> &'static [&'static [u8]] {
        if self == Self::Editorial { crate::fonts::FONTS } else { crate::fonts::CORE }
    }

    /// Cached resolved [`ThemeSpec`] for this direction and appearance. Specimen resolves to its
    /// default palette; use [`ThemeSpec::for_specimen_palette`] for the others.
    pub fn spec(self, dark: bool) -> &'static ThemeSpec {
        static CACHE: [[OnceLock<ThemeSpec>; 2]; THEME_COUNT] =
            [const { [const { OnceLock::new() }; 2] }; THEME_COUNT];
        if self == Self::Specimen {
            return ThemeSpec::for_specimen_palette(SpecimenPalette::default().for_dark(dark));
        }
        CACHE[self.index()][usize::from(dark)].get_or_init(|| match self {
            Self::Editorial => recipes::editorial(dark),
            Self::Drafting => recipes::drafting(dark),
            Self::Computah => recipes::computah(dark, ComputahAccent::default().rgb(dark)),
            Self::Dither => recipes::dither(dark),
            Self::Studio | Self::Specimen => recipes::studio(dark),
        })
    }

    pub fn recommended_shell(self) -> ShellStyle {
        self.spec(false).recommended_shell
    }

    pub fn recommended_density(self) -> Density {
        self.spec(false).recommended_density
    }
}

/// A palette for [`DirectionTheme::Specimen`]. Each is drawn for one appearance: thirteen on
/// dark grounds and seven on light ones, with mid-tones on both sides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum SpecimenPalette {
    #[default]
    OxidePhosphor,
    TungstenAmber,
    AerospaceCobalt,
    BraunPutty,
    OscilloscopeMono,
    TektronixCyan,
    CopperLab,
    CeramicIvory,
    AnodizedSlate,
    SwissRed,
    SaffronCarbon,
    TitaniumOlive,
    LabAlabaster,
    SignalCrimson,
    GraphiteMint,
    ParchmentUmber,
    CobaltNight,
    SandstoneTeal,
    VolcanicOchre,
    SilverAnode,
}

impl SpecimenPalette {
    /// Every palette, in picker order.
    pub const ALL: [Self; 20] = [
        Self::OxidePhosphor,
        Self::TungstenAmber,
        Self::AerospaceCobalt,
        Self::BraunPutty,
        Self::OscilloscopeMono,
        Self::TektronixCyan,
        Self::CopperLab,
        Self::CeramicIvory,
        Self::AnodizedSlate,
        Self::SwissRed,
        Self::SaffronCarbon,
        Self::TitaniumOlive,
        Self::LabAlabaster,
        Self::SignalCrimson,
        Self::GraphiteMint,
        Self::ParchmentUmber,
        Self::CobaltNight,
        Self::SandstoneTeal,
        Self::VolcanicOchre,
        Self::SilverAnode,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::OxidePhosphor => "oxide-phosphor",
            Self::TungstenAmber => "tungsten-amber",
            Self::AerospaceCobalt => "aerospace-cobalt",
            Self::BraunPutty => "braun-putty",
            Self::OscilloscopeMono => "oscilloscope-mono",
            Self::TektronixCyan => "tektronix-cyan",
            Self::CopperLab => "copper-lab",
            Self::CeramicIvory => "ceramic-ivory",
            Self::AnodizedSlate => "anodized-slate",
            Self::SwissRed => "swiss-red",
            Self::SaffronCarbon => "saffron-carbon",
            Self::TitaniumOlive => "titanium-olive",
            Self::LabAlabaster => "lab-alabaster",
            Self::SignalCrimson => "signal-crimson",
            Self::GraphiteMint => "graphite-mint",
            Self::ParchmentUmber => "parchment-umber",
            Self::CobaltNight => "cobalt-night",
            Self::SandstoneTeal => "sandstone-teal",
            Self::VolcanicOchre => "volcanic-ochre",
            Self::SilverAnode => "silver-anode",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::OxidePhosphor => "Oxide Phosphor",
            Self::TungstenAmber => "Tungsten Amber",
            Self::AerospaceCobalt => "Aerospace Cobalt",
            Self::BraunPutty => "Braun Putty",
            Self::OscilloscopeMono => "Oscilloscope Mono",
            Self::TektronixCyan => "Tektronix Cyan",
            Self::CopperLab => "Copper Lab",
            Self::CeramicIvory => "Ceramic Ivory",
            Self::AnodizedSlate => "Anodized Slate",
            Self::SwissRed => "Swiss Red",
            Self::SaffronCarbon => "Saffron Carbon",
            Self::TitaniumOlive => "Titanium Olive",
            Self::LabAlabaster => "Lab Alabaster",
            Self::SignalCrimson => "Signal Crimson",
            Self::GraphiteMint => "Graphite Mint",
            Self::ParchmentUmber => "Parchment Umber",
            Self::CobaltNight => "Cobalt Night",
            Self::SandstoneTeal => "Sandstone Teal",
            Self::VolcanicOchre => "Volcanic Ochre",
            Self::SilverAnode => "Silver Anode",
        }
    }

    /// The palette named `name`, written as its id, its label or its variant: case, spaces,
    /// hyphens and underscores do not matter.
    pub fn parse(name: &str) -> Option<Self> {
        fn letters(s: &str) -> impl Iterator<Item = char> + '_ {
            s.trim().chars().filter(|c| !matches!(c, ' ' | '-' | '_')).map(|c| c.to_ascii_lowercase())
        }
        Self::ALL.into_iter().find(|p| letters(p.id()).eq(letters(name)))
    }

    /// Whether this palette sets light ink on a dark ground.
    pub const fn dark(self) -> bool {
        !matches!(
            self,
            Self::BraunPutty
                | Self::CeramicIvory
                | Self::SwissRed
                | Self::LabAlabaster
                | Self::ParchmentUmber
                | Self::SandstoneTeal
                | Self::SilverAnode
        )
    }

    /// This palette if it already suits the appearance, otherwise its nearest relative that does.
    /// Several dark palettes share a light one, so keep the chosen palette and call this when
    /// painting: storing the result loses the choice.
    pub const fn for_dark(self, dark: bool) -> Self {
        if self.dark() == dark {
            return self;
        }
        match self {
            Self::OxidePhosphor => Self::BraunPutty,
            Self::GraphiteMint => Self::LabAlabaster,
            Self::TungstenAmber | Self::TitaniumOlive | Self::VolcanicOchre => Self::ParchmentUmber,
            Self::AerospaceCobalt | Self::OscilloscopeMono | Self::AnodizedSlate => Self::SilverAnode,
            Self::TektronixCyan => Self::SandstoneTeal,
            Self::CopperLab | Self::SaffronCarbon => Self::BraunPutty,
            Self::SignalCrimson => Self::SwissRed,
            Self::CobaltNight => Self::CeramicIvory,
            Self::BraunPutty => Self::OxidePhosphor,
            Self::CeramicIvory => Self::CobaltNight,
            Self::SwissRed => Self::SignalCrimson,
            Self::LabAlabaster => Self::OxidePhosphor,
            Self::ParchmentUmber => Self::TungstenAmber,
            Self::SandstoneTeal => Self::TektronixCyan,
            Self::SilverAnode => Self::AnodizedSlate,
        }
    }
}

impl ThemeSpec {
    /// The cached [`DirectionTheme::Specimen`] spec set in `palette`, in that palette's own
    /// appearance.
    pub fn for_specimen_palette(palette: SpecimenPalette) -> &'static ThemeSpec {
        static CACHE: [OnceLock<ThemeSpec>; SpecimenPalette::ALL.len()] =
            [const { OnceLock::new() }; SpecimenPalette::ALL.len()];
        CACHE[palette.index()].get_or_init(|| recipes::specimen(palette))
    }
}

/// Highlight inks for Computah. Status colours remain independent of the chosen ink.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum ComputahAccent {
    #[default]
    Umber,
    SlateIndigo,
    DustySage,
    MutedPlum,
    Terracotta,
    Graphite,
}

impl ComputahAccent {
    pub const ALL: [Self; 6] = [Self::Umber, Self::SlateIndigo, Self::DustySage, Self::MutedPlum, Self::Terracotta, Self::Graphite];

    pub const fn label(self) -> &'static str {
        ["Umber", "Slate Indigo", "Dusty Sage", "Muted Plum", "Terracotta", "Graphite"][self as usize]
    }

    pub const fn id(self) -> &'static str {
        ["umber", "slate-indigo", "dusty-sage", "muted-plum", "terracotta", "graphite"][self as usize]
    }

    pub fn parse(name: &str) -> Option<Self> {
        let key = name.trim().replace(['-', '_', ' '], "");
        Self::ALL.into_iter().find(|a| a.id().replace('-', "").eq_ignore_ascii_case(&key))
    }

    pub(super) const fn rgb(self, dark: bool) -> u32 {
        let pair = match self {
            Self::Umber => [0x6e4b2a, 0xc99b63],
            Self::SlateIndigo => [0x3b4f73, 0x8fa8d6],
            Self::DustySage => [0x3b5e4c, 0x86b59c],
            Self::MutedPlum => [0x65425a, 0xbe92b0],
            Self::Terracotta => [0x8a4736, 0xd48a76],
            Self::Graphite => [0x3a3a36, 0xa6a49c],
        };
        pair[dark as usize]
    }

    pub fn spec(self, dark: bool) -> &'static ThemeSpec {
        static CACHE: [[OnceLock<ThemeSpec>; 2]; ComputahAccent::ALL.len()] =
            [const { [const { OnceLock::new() }; 2] }; ComputahAccent::ALL.len()];
        if self == Self::default() { return DirectionTheme::Computah.spec(dark); }
        CACHE[self as usize][usize::from(dark)].get_or_init(|| recipes::computah(dark, self.rgb(dark)))
    }
}
