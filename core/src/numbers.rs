//! Parsing numbers the way the game prints them (47,245 / 1.5M / x9.77 / 0,16) and compact formatting.

const SUFFIXES: &[(&str, f64)] = &[
    ("dc", 1e33), ("no", 1e30), ("oc", 1e27), ("sp", 1e24), ("sx", 1e21), ("qi", 1e18),
    ("qa", 1e15), ("qd", 1e15), ("t", 1e12), ("b", 1e9), ("m", 1e6), ("k", 1e3),
];

/// Returns (value, confidence 0..1), or None when the text isn't a number.
pub fn parse_game_number(text: &str) -> Option<(f64, f64)> {
    let mut s: String = text.trim().replace('×', "").replace('−', "-");
    for p in ["x", "X", "+"] {
        if let Some(r) = s.strip_prefix(p) { s = r.to_string(); }
    }
    let lower = s.to_lowercase();
    for suf in ["/min", "/s", "seconds", "second", "seconde", "secondes", "sec", "%", "s"] {
        if lower.trim_end().ends_with(suf) && !(suf == "s" && lower.trim_end().ends_with("ms")) {
            let cut = s.trim_end().len() - suf.len();
            s = s[..cut].to_string();
            break;
        }
    }
    let s: String = s.chars().filter(|c| !c.is_whitespace() && *c != '\u{a0}' && *c != '\u{202f}' && *c != '\'').collect();
    if s.is_empty() { return None; }
    let mut num = s.as_str();
    let mut mult = 1.0;
    let mut has_suffix = false;
    let low = s.to_lowercase();
    for (suf, m) in SUFFIXES {
        if low.ends_with(suf) && low.len() > suf.len() {
            let head = &low[..low.len() - suf.len()];
            if head.chars().last().map(|c| c.is_ascii_digit() || c == '.' || c == ',').unwrap_or(false) {
                num = &s[..s.len() - suf.len()];
                mult = *m;
                has_suffix = true;
                break;
            }
        }
    }
    if !num.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',' || c == '-') { return None; }
    let (v, ambiguous) = parse_separators(num, has_suffix)?;
    Some((v * mult, if ambiguous { 0.6 } else { 1.0 }))
}

fn parse_separators(num: &str, has_suffix: bool) -> Option<(f64, bool)> {
    let (neg, body) = match num.strip_prefix('-') { Some(r) => (true, r), None => (false, num) };
    if body.is_empty() || body.contains('-') { return None; }
    let commas = body.matches(',').count();
    let dots = body.matches('.').count();
    let mut ambiguous = false;
    let normalized: String = if commas > 0 && dots > 0 {
        if body.rfind('.') > body.rfind(',') { body.replace(',', "") } else { body.replace('.', "").replace(',', ".") }
    } else if commas > 0 {
        let parts: Vec<&str> = body.split(',').collect();
        if commas > 1 {
            if parts[1..].iter().all(|p| p.len() == 3) { body.replace(',', "") } else { return None; }
        } else {
            let (l, r) = (parts[0], parts[1]);
            if r.len() == 3 && !matches!(l, "" | "0") && !has_suffix { format!("{l}{r}") }
            else if r.len() == 3 { ambiguous = !matches!(l, "" | "0"); format!("{l}.{r}") }
            else { format!("{l}.{r}") }
        }
    } else if dots > 1 {
        let parts: Vec<&str> = body.split('.').collect();
        if parts[1..].iter().all(|p| p.len() == 3) { body.replace('.', "") } else { return None; }
    } else { body.to_string() };
    let v: f64 = normalized.parse().ok()?;
    Some((if neg { -v } else { v }, ambiguous))
}

/// `notation` is "game" (K, M, B, T, Qa...) or "fr" (k, M, Md, Bn...).
pub fn format_big(v: f64, notation: &str, decimal_comma: bool) -> String {
    if !v.is_finite() { return if v > 0.0 { "∞".into() } else { "—".into() }; }
    let units: &[(&str, f64)] = if notation == "fr" {
        &[("Qd", 1e24), ("Td", 1e21), ("Tn", 1e18), ("Bd", 1e15), ("Bn", 1e12), ("Md", 1e9), ("M", 1e6), ("k", 1e3)]
    } else {
        &[("Dc", 1e33), ("No", 1e30), ("Oc", 1e27), ("Sp", 1e24), ("Sx", 1e21), ("Qi", 1e18), ("Qa", 1e15),
          ("T", 1e12), ("B", 1e9), ("M", 1e6), ("K", 1e3)]
    };
    let a = v.abs();
    let out = if a >= 1e36 {
        format!("{:.2e}", v)
    } else if let Some((u, f)) = units.iter().find(|(_, f)| a >= *f) {
        format!("{:.2} {}", v / f, u)
    } else if a >= 100.0 || v.fract() == 0.0 {
        format!("{:.0}", v)
    } else {
        format!("{:.2}", v)
    };
    if decimal_comma { out.replace('.', ",") } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(s: &str) -> Option<f64> { parse_game_number(s).map(|x| x.0) }
    #[test]
    fn parses_game_formats() {
        assert_eq!(p("47,245"), Some(47245.0));
        assert_eq!(p("2,169,398"), Some(2169398.0));
        assert_eq!(p("3 398/min"), Some(3398.0));
        assert_eq!(p("0,16"), Some(0.16));
        assert_eq!(p("0.16s"), Some(0.16));
        assert_eq!(p("×9,77"), Some(9.77));
        assert_eq!(p("+534%"), Some(534.0));
        assert_eq!(p("1.5M"), Some(1.5e6));
        assert!((p("8433.3M").unwrap() / 8433.3e6 - 1.0).abs() < 1e-12);
        assert_eq!(p("4Qa"), Some(4e15));
        assert_eq!(p("1,234.56"), Some(1234.56));
        assert_eq!(p("abc"), None);
        assert_eq!(p(""), None);
    }
    #[test]
    fn formats() {
        assert_eq!(format_big(2_243_936_853.0, "game", false), "2.24 B");
        assert_eq!(format_big(2_243_936_853.0, "fr", true), "2,24 Md");
        assert_eq!(format_big(1.5e40, "game", false), "1.50e40");
        assert_eq!(format_big(87.0, "game", false), "87");
    }
}
