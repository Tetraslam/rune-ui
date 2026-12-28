use rune::ElementInfo;
use rune_ui::DirectionTheme;
fn raw(token: &str) -> bool {
    let token = token.trim_end_matches(['%', '°']).trim_start_matches('+');
    if token.trim_start_matches('-').eq_ignore_ascii_case("nan")
        || token.trim_start_matches('-').eq_ignore_ascii_case("inf")
    {
        return true;
    }
    let number = token.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '°');
    matches!(number, "-0" | "-0.0")
        || (number.parse::<f64>().is_ok()
            && number
                .split_once('.')
                .is_some_and(|(_, part)| part.bytes().take_while(u8::is_ascii_digit).count() >= 4))
}
fn duplicate(s: &str) -> bool {
    let mut words = s.split_whitespace();
    let Some(a) = words.next().and_then(|w| w.parse::<f64>().ok()) else {
        return false;
    };
    let Some(b) = words.next_back().and_then(|w| w.parse::<f64>().ok()) else {
        return false;
    };
    (a - b).abs() < 1e-3
        && words.clone().next().is_some()
        && words.all(|w| {
            w.chars().count() <= 5
                && w.chars()
                    .any(|c| c.is_alphabetic() || matches!(c, '%' | '°' | '‰' | '$' | '€' | '£'))
        })
}
fn inspect(s: &str, allow_float: bool, status: bool, mut report: impl FnMut(&str)) {
    if !allow_float
        && s.split(|c: char| c.is_whitespace() || "()[]{},;:".contains(c))
            .any(raw)
    {
        report("RAW_FLOAT_LEAK");
    }
    if duplicate(s) {
        report("DUPLICATE_GUIDE_LABEL");
    }
    if status && s.starts_with("# ") {
        report("MARKDOWN_STATUS_LEAK");
    }
}
fn diverged_run(path: &str, value: &str) -> bool {
    value == "NaN"
        && path.starts_with("kit-root/window/panel/body/runs-split/")
        && (path.ends_with("/runs-scroll/viewport/content/rows/tues-resume/rmse/#0")
            || path.ends_with("/report-scroll/figures/f-state/#0/#0"))
}
pub fn check(nodes: &[ElementInfo], theme: DirectionTheme, out: &mut Vec<String>) {
    for e in nodes.iter().filter(|e| crate::audit_layout::active(e)) {
        let key = e.key.as_deref().unwrap_or_default();
        let status = theme == DirectionTheme::Computah
            && (e.role == "status"
                || [
                    "nominal",
                    "cluster-state",
                    "write-latency",
                    "throughput",
                    "seven-seg",
                ]
                .iter()
                .any(|k| key.contains(k) || e.path.contains(k)));
        for s in e
            .text
            .iter()
            .chain(e.label.iter().filter(|s| Some(*s) != e.text.as_ref()))
        {
            // The telemetry hero is unkeyed in the current demo.
            let hero = theme == DirectionTheme::Computah
                && matches!(s.as_str(), "# Nominal" | "# Degraded" | "# Halted");
            inspect(
                s,
                key.starts_with("raw-float-") || diverged_run(&e.path, s),
                status || hero,
                |code| out.push(format!("[{code}] {}: {s:?}", e.path)),
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths_labels_and_explicit_float_keys() {
        let mut rt = rune::Runtime::new(
            (),
            |_, _| {
                rune::col()
                    .child(rune::text("1.23456").key("raw-float-debug"))
                    .child(rune::text("chart").label("5 k/s 5"))
                    .child(rune::text("103.574585ms"))
                    .child(
                        rune::col()
                            .key("cluster-state")
                            .child(rune::text("# Ready")),
                    )
            },
            (200., 200.),
            rune::Env::new(false, 1.),
        );
        rt.frame(0.);
        let mut out = vec![];
        check(&rt.elements(), DirectionTheme::Computah, &mut out);
        assert_eq!(out.len(), 3, "{out:?}");
        for id in [
            "RAW_FLOAT_LEAK",
            "DUPLICATE_GUIDE_LABEL",
            "MARKDOWN_STATUS_LEAK",
        ] {
            assert!(out.iter().any(|s| s.contains(id)), "{out:?}");
        }
    }
    #[test]
    fn only_the_divergence_marker_is_intentional() {
        let path = "kit-root/window/panel/body/runs-split/split-detail/report/report-scroll/figures/f-state/#0/#0";
        assert!(diverged_run(path, "NaN"));
        for s in ["Inf", "-0.0", "1.2345", "NaN Inf"] {
            assert!(!diverged_run(path, s));
        }
        assert!(!diverged_run(&path.replace("f-state", "f-loss"), "NaN"));
    }
    #[test]
    fn readouts() {
        for s in [
            "NaN",
            "+INF",
            "-inf",
            "-0",
            "-0.0",
            "(103.574585ms)",
            "37.76379%",
            "21.9816°",
            "4.7588797",
        ] {
            assert!(s.split(['(', ')']).any(raw), "{s}");
        }
        for s in ["info", "1.234ms", "1.2.3456", "-0.01"] {
            assert!(!raw(s));
        }
        for s in ["100 ms 100", "5 k/s 5", "2 % 2.0001"] {
            assert!(duplicate(s));
        }
        assert!(!duplicate("5 k/s 6"));
        assert!(!duplicate("12 / 12")); // complete service replica count, no unit
        let mut out = vec![];
        inspect("# Nominal", false, true, |id| out.push(id.to_owned()));
        inspect("# Heading", false, false, |id| out.push(id.to_owned()));
        inspect("103.574585", true, false, |id| out.push(id.to_owned()));
        assert_eq!(out, ["MARKDOWN_STATUS_LEAK"]);
    }
}
