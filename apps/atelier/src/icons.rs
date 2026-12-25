//! All toolbar and outliner glyphs share a 24-unit drafting grid.
macro_rules! glyph { ($name:ident,$path:literal) => {pub static $name:rune::Icon=rune::Icon{name:concat!("atelier-",stringify!($name)),view:24.,body:concat!(r#"<path fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" stroke-linecap="round" d=""#,$path,r#""/>"#)};};}
glyph!(SOLID, "M3 7l9-5 9 5v10l-9 5-9-5z M3 7l9 5 9-5 M12 12v10");
glyph!(
    SKETCH,
    "M3 21l2-6L17 3l4 4L9 19z M5 15l4 4 M14 6l4 4 M13 21h8"
);
glyph!(DATUM, "M2 13l10-6 10 6-10 6z M12 3v18");
glyph!(MODIFIER, "M12 2l10 10-10 10L2 12z M8 12h8 M12 8v8");
glyph!(SELECT, "M4 3l16 9-7 1 4 7-3 1-4-7-5 5z");
glyph!(FILLET, "M4 20v-5A11 11 0 0 1 15 4h5 M4 8V4h4");
glyph!(CHAMFER, "M4 20v-6L14 4h6 M4 8V4h4");
glyph!(
    ARRAY,
    "M9 2h6v6H9z M2 15h6v6H2z M16 15h6v6h-6z M3 11l2-4 M21 11l-2-4 M11 19h2"
);
glyph!(
    MEASURE,
    "M3 16L16 3l5 5L8 21z M7 12l3 3 M10 9l2 2 M13 6l3 3"
);
glyph!(
    EYE,
    "M2 12Q12 -2 22 12Q12 26 2 12Z M9 12a3 3 0 1 0 6 0a3 3 0 1 0 -6 0"
);
glyph!(EYE_OFF, "M3 3l18 18 M6 8l-4 4q6 8 13 6 M10 6q6-2 12 6l-3 3");
glyph!(LOCK, "M5 10h14v11H5z M8 10V7a4 4 0 0 1 8 0v3 M12 14v3");
glyph!(UNLOCK, "M5 10h14v11H5z M8 10V7a4 4 0 0 1 8 0 M12 14v3");
glyph!(BLUEPRINT, "M2 4h20v16H2z M14 4v16 M14 14h8 M5 14l3-6 3 6z");
glyph!(UNDO, "M4 10h10q6 0 6 6v2 M9 5l-5 5 5 5");
glyph!(REDO, "M20 10H10q-6 0-6 6v2 M15 5l5 5-5 5");
