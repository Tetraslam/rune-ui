//! Immutable edition records. The index is a stable library ID, never a display rank.
pub const GENRES: [&str; 7] = [
    "All genres",
    "Drama",
    "Sci-fi",
    "Mystery",
    "Adventure",
    "Music",
    "Nature",
];
pub const YEARS: [&str; 5] = ["All years", "2020s", "2010s", "2000s", "1990s"];
pub const SORT: [&str; 4] = [
    "Library order",
    "Title A–Z",
    "Newest first",
    "Shortest first",
];
pub const AUDIO: [&str; 3] = ["Original · 5.1", "English · Stereo", "Commentary"];
pub const SUBS: [&str; 4] = ["Off", "English CC", "French", "Japanese"];
pub const FILTERS: [&[&str]; 5] = [&GENRES, &YEARS, &SORT, &AUDIO, &SUBS];
pub const SECTIONS: [&str; 5] = [
    "Movies",
    "Series",
    "Continue Watching",
    "Collections",
    "Queue",
];
pub const TABS: [&str; 4] = ["All", "Unwatched", "4K HDR", "Favorites"];
pub const CHAPTERS: [(&str, f32); 6] = [
    ("Prologue", 0.),
    ("Departure", 0.092),
    ("The crossing", 0.284),
    ("Interlude", 0.48),
    ("Return", 0.713),
    ("Credits", 0.953),
];
pub const SERIES: usize = 36;
pub const COUNT: usize = 48;
pub struct Film {
    pub title: &'static str,
    pub year: usize,
    pub minutes: usize,
    pub genre: usize,
    pub story: &'static str,
}
macro_rules! library {($(($title:literal,$year:literal,$min:literal,$genre:literal,$story:literal)),*)=>{[$(Film{title:$title,year:$year,minutes:$min,genre:$genre,story:$story}),*]}}
pub static FILMS: [Film; COUNT] = library![
    (
        "Sunward",
        2025,
        117,
        4,
        "Two sisters take the old mail route across the Andes, following a trail of letters their father never delivered."
    ),
    (
        "Low Tide",
        2021,
        98,
        1,
        "A retired ferry captain takes one last passenger to an island about to vanish beneath the tide."
    ),
    (
        "Red Room",
        1998,
        106,
        3,
        "Every Tuesday at noon the hotel receives a call from a room that has been bricked up for years."
    ),
    (
        "Umbra",
        2024,
        142,
        2,
        "A lunar cartographer spots an extra shadow moving across the surface of the moon."
    ),
    (
        "Silva",
        2017,
        89,
        6,
        "Four seasons in the last stretch of primary forest above the fjord, recorded entirely at dawn."
    ),
    (
        "Reverb",
        2022,
        104,
        5,
        "A sound engineer reconstructs the last set of a jazz trio from the bleed on a single microphone."
    ),
    (
        "After Hours",
        2008,
        113,
        1,
        "On the last night of service a tram driver teaches his daughter the route home."
    ),
    (
        "Riptide",
        2019,
        95,
        4,
        "Freedivers race the monsoon to recover a lost archive off the coast of Kerala."
    ),
    (
        "Passage",
        2014,
        126,
        3,
        "A projectionist finds a missing frame in every print sent from the capital."
    ),
    (
        "Still Water",
        2020,
        101,
        1,
        "Three generations return to the family boatyard for the launch of a wooden sloop."
    ),
    (
        "Whiteout",
        2006,
        122,
        4,
        "One radio connects six climbers stranded on opposite sides of the ridge."
    ),
    (
        "Perihelion",
        2026,
        158,
        2,
        "A cargo crew must choose which half of their ship will survive its closest approach to the sun."
    ),
    (
        "Highland",
        2015,
        87,
        6,
        "Following the winter migration of a herd of mountain caribou."
    ),
    (
        "Windward",
        2011,
        128,
        4,
        "An apprentice navigator crosses the Pacific without instruments."
    ),
    (
        "Vault",
        2002,
        111,
        3,
        "A bank clerk discovers an extra floor between the lobby and the basement."
    ),
    (
        "Far Side",
        2023,
        129,
        2,
        "Two observatories receive the same signal decades apart."
    ),
    (
        "Juniper",
        1996,
        96,
        1,
        "An orchard changes hands during the hottest summer on record."
    ),
    (
        "B Side",
        2024,
        81,
        5,
        "The quiet life of an itinerant piano tuner in Osaka."
    ),
    (
        "Night Bus",
        2009,
        112,
        3,
        "A stranger boards the overnight bus carrying a photograph of every passenger."
    ),
    (
        "Estuary",
        2025,
        86,
        6,
        "A year among the herons of a tidal marsh."
    ),
    (
        "Kiln",
        2018,
        107,
        1,
        "A potter starts over after a fire destroys the family studio."
    ),
    (
        "Azimuth",
        2007,
        108,
        4,
        "A pilot returns to the desert to find a forgotten airstrip."
    ),
    (
        "Moss",
        2023,
        78,
        6,
        "The secret gardens growing on the roofs of London."
    ),
    (
        "Binary",
        2020,
        134,
        2,
        "An archivist is hired to edit her future memories."
    ),
    (
        "Atlas",
        2001,
        125,
        4,
        "A mapmaker sets out to erase an imaginary continent."
    ),
    (
        "Solstice",
        2016,
        96,
        1,
        "A family reunion unfolds in a single day of unbroken sunlight."
    ),
    (
        "Encore",
        2021,
        92,
        5,
        "Two rivals rehearse a duet after thirty years apart."
    ),
    (
        "The Guest",
        1994,
        117,
        3,
        "A wedding photographer recognises a face from an old case."
    ),
    (
        "Flare",
        2026,
        128,
        2,
        "A rescue beacon from Earth reaches the last colony."
    ),
    (
        "Canopy",
        2013,
        82,
        6,
        "Orchids and their pollinators in the cloud forests of Peru."
    ),
    (
        "Arcade",
        2019,
        109,
        1,
        "A closing arcade hosts one last pinball tournament."
    ),
    (
        "Meridian",
        2025,
        131,
        4,
        "A cyclist follows the prime meridian from coast to coast."
    ),
    (
        "Nocturne",
        2018,
        90,
        5,
        "An orchestra prepares its first silent concert."
    ),
    (
        "Halogen",
        1999,
        121,
        3,
        "A detective retraces the path of a power outage."
    ),
    (
        "Dawn Loop",
        2020,
        106,
        2,
        "A shift worker lives the same sunrise in a different city each morning."
    ),
    ("Tundra", 2012, 88, 6, "Spring arrives on the Arctic plain."),
    (
        "Relay",
        2025,
        46,
        2,
        "A chain of abandoned weather stations begins broadcasting again."
    ),
    (
        "Soundings",
        2024,
        51,
        3,
        "A survey crew charts a drowned village."
    ),
    (
        "Lanterns",
        2023,
        32,
        1,
        "A family of lantern makers prepares for the autumn festival."
    ),
    (
        "Parallax",
        2022,
        55,
        2,
        "Two astronauts report contradictory versions of the same flight."
    ),
    (
        "Wildwood",
        2021,
        40,
        6,
        "A camera trap network records the return of wolves."
    ),
    (
        "Duet",
        2020,
        42,
        5,
        "Two pianists trade scores across a divided city."
    ),
    (
        "The Line",
        2018,
        49,
        3,
        "An inspector reopens cases along a disused railway."
    ),
    (
        "Drifters",
        2016,
        26,
        4,
        "Three friends rebuild a wrecked catamaran."
    ),
    (
        "Ember",
        2015,
        48,
        1,
        "A glassblower trains an unexpected successor."
    ),
    (
        "Islands",
        2011,
        52,
        6,
        "The night life of isolated seabird colonies."
    ),
    ("Summit", 2007, 44, 4, "A rescue team trains at altitude."),
    (
        "Transit",
        1999,
        41,
        2,
        "The morning train skips a decade between stops."
    )
];
pub const CREDITS: [(&str, &str); 12] = [
    ("Inés Vidal", "Alma Reyes, Luz Costa"),
    ("Nao Sato", "Aya Mori, Tom Bell"),
    ("Jean Morel", "Lila Roux, Jules Rey"),
    ("Tess Reid", "Eli Park, Zora Bell"),
    ("Kim Ko", "Narrated by Sam Yu"),
    ("Joe Flores", "Ana Mora, Lee Ford"),
    ("Sam Lau", "Kit Lin, Joe Shi"),
    ("Mira Das", "Ram Sen, Isha Rai"),
    ("Kurt Bauer", "Lena Graf, Leon Wolf"),
    ("Ida Klein", "Sam Cole, Rita Moss"),
    ("Luca Rossi", "Nino Bassi, Luca Riva"),
    ("Ian Blake", "Rob Lane, Maja Moon"),
];
pub fn duration(id: usize) -> f32 {
    (FILMS[id].minutes * 60) as f32
}
pub fn hdr(id: usize) -> bool {
    FILMS[id].year >= 2020 && id % 3 != 1
}
pub fn stamp(t: f32) -> String {
    let n = t as u32;
    format!("{}:{:02}:{:02}", n / 3600, n / 60 % 60, n % 60)
}
