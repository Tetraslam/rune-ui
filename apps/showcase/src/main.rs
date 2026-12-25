#![forbid(unsafe_code)]

fn main() {
    // `--directions` lists every direction id and exits, for scripts that render them all.
    if std::env::args().any(|arg| arg == "--directions") {
        for theme in rune_ui::DirectionTheme::ALL {
            println!("{}", theme.id());
        }
        return;
    }
    rune_ui_showcase::app().run();
}
