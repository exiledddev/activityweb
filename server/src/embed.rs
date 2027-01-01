//! Embeddable cards for third-party sites: SVG images (leaderboard and
//! single build) and a self-contained HTML document for an `<iframe>`.
//!
//! Styling follows NCF Mesh & Grain: flat panel, 1px line border, no
//! shadows or gradients, sentence case, colours only from the token palette.
//! SVGs shown via `<img>` can't be clicked; the caller wraps them in `<a>`.
//! No JS anywhere.

use std::fmt::Write as _;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Theme {
    Dark,
    Light,
}

impl Theme {
    /// `"light"` (any case) gives `Light`; anything else, or nothing, gives `Dark`.
    pub fn parse(s: Option<&str>) -> Theme {
        match s {
            Some(v) if v.trim().eq_ignore_ascii_case("light") => Theme::Light,
            _ => Theme::Dark,
        }
    }
}

pub struct CardRow {
    pub id: String,
    pub rank: Option<i64>,
    pub name: String,
    pub author: String,
    /// 0-100, `None` = "Not scored".
    pub score: Option<i64>,
    /// e.g. "Playable", "In-Game", "Boots".
    pub status: Option<String>,
    pub verified: bool,
    /// "high" | "medium" | "low".
    pub confidence: Option<String>,
}

/// Colours for one theme. Values mirror `web/src/lib/ncf-mesh/ncf-tokens.css`
/// (`:root` / `[data-theme="dark"]` and `[data-theme="light"]` blocks):
/// `--panel`, `--line`, `--text`, `--text-2`, `--text-3`, and `--accent`
/// (which is `var(--signal)`). Keep in step if the tokens change.
struct Palette {
    panel: &'static str,
    line: &'static str,
    text: &'static str,
    text2: &'static str,
    text3: &'static str,
    accent: &'static str,
}

const DARK: Palette = Palette {
    panel: "#111113",
    line: "#232327",
    text: "#fafafa",
    text2: "#a1a1aa",
    text3: "#8b8b94",
    accent: "#fafafa",
};

const LIGHT: Palette = Palette {
    panel: "#ffffff",
    line: "#e4e4e7",
    text: "#09090b",
    text2: "#52525b",
    text3: "#62626a",
    accent: "#09090b",
};

impl Theme {
    fn palette(self) -> &'static Palette {
        match self {
            Theme::Dark => &DARK,
            Theme::Light => &LIGHT,
        }
    }
}

const FONT_STACK: &str =
    "system-ui, -apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, Inter, sans-serif";
const MONO_STACK: &str = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";

const WIDTH: i64 = 420;
const MAX_ROWS: usize = 10;
const TITLE: &str = "Top GTA VI PC builds";
const FOOTER: &str = "Scores from actiVIty · updated live";
const EMPTY: &str = "No builds yet";

/// Escape for XML/HTML text and attribute values.
fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            // Control chars are invalid in XML 1.0; drop them.
            c if (c as u32) < 0x20 && c != '\t' && c != '\n' && c != '\r' => {}
            c => out.push(c),
        }
    }
    out
}

/// Truncate to at most `max` chars, ending with an ellipsis when cut.
fn trunc(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= max {
        return s.to_string();
    }
    let keep: String = s.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", keep.trim_end())
}

fn score_text(score: Option<i64>) -> String {
    match score {
        Some(v) => v.clamp(0, 100).to_string(),
        None => "Not scored".to_string(),
    }
}

fn rank_text(rank: Option<i64>) -> String {
    match rank {
        Some(r) => format!("#{r}"),
        None => "–".to_string(),
    }
}

fn verified_text(v: bool) -> &'static str {
    if v {
        "Verified"
    } else {
        "Estimated"
    }
}

fn confidence_text(c: Option<&str>) -> Option<&'static str> {
    match c.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("high") => Some("High confidence"),
        Some("medium") => Some("Medium confidence"),
        Some("low") => Some("Low confidence"),
        _ => None,
    }
}

/// "by author · status" for a row's second line.
fn meta_line(row: &CardRow, max: usize) -> String {
    let mut parts = Vec::new();
    let author = row.author.trim();
    if !author.is_empty() {
        parts.push(format!("by {author}"));
    }
    if let Some(s) = row.status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(s.to_string());
    }
    trunc(&parts.join(" · "), max)
}

/// The wordmark as live text: "acti" + "VI" (bold) + "ty".
fn svg_wordmark(x: i64, y: i64, p: &Palette) -> String {
    format!(
        r#"<text x="{x}" y="{y}" font-size="15" font-weight="600" fill="{text}">acti<tspan font-weight="800" fill="{accent}">VI</tspan>ty</text>"#,
        text = p.text,
        accent = p.accent,
    )
}

fn svg_open(w: i64, h: i64, title: &str, p: &Palette) -> String {
    format!(
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" aria-labelledby="t" font-family="{font}">"#,
            r#"<title id="t">{title}</title>"#,
            r#"<rect x="0.5" y="0.5" width="{rw}" height="{rh}" rx="8" fill="{panel}" stroke="{line}" stroke-width="1"/>"#
        ),
        w = w,
        h = h,
        rw = w - 1,
        rh = h - 1,
        font = esc(FONT_STACK),
        title = esc(title),
        panel = p.panel,
        line = p.line,
    )
}

fn svg_hline(y: i64, p: &Palette) -> String {
    format!(
        r#"<line x1="1" y1="{y}.5" x2="{x2}" y2="{y}.5" stroke="{line}" stroke-width="1"/>"#,
        x2 = WIDTH - 1,
        line = p.line,
    )
}

fn svg_footer(y: i64, p: &Palette) -> String {
    format!(
        r#"<text x="16" y="{y}" font-size="11" fill="{c}">{t}</text>"#,
        c = p.text3,
        t = esc(FOOTER),
    )
}

/// Leaderboard card: header with the live-text wordmark and "Top GTA VI PC
/// builds", up to 10 rows (rank, name, author, status, score). Width 420;
/// height grows with rows.
pub fn top_svg(rows: &[CardRow], theme: Theme) -> String {
    let p = theme.palette();
    let rows = &rows[..rows.len().min(MAX_ROWS)];
    const HEADER: i64 = 48;
    const ROW: i64 = 48;
    const FOOT: i64 = 34;
    let body = if rows.is_empty() { ROW } else { ROW * rows.len() as i64 };
    let h = HEADER + body + FOOT;

    let mut s = svg_open(WIDTH, h, &format!("actiVIty: {TITLE}"), p);
    s.push_str(&svg_wordmark(16, 29, p));
    let _ = write!(
        s,
        r#"<text x="{x}" y="29" font-size="12" text-anchor="end" fill="{c}">{t}</text>"#,
        x = WIDTH - 16,
        c = p.text2,
        t = esc(TITLE),
    );
    s.push_str(&svg_hline(HEADER, p));

    if rows.is_empty() {
        let _ = write!(
            s,
            r#"<text x="16" y="{y}" font-size="13" fill="{c}">{t}</text>"#,
            y = HEADER + ROW / 2 + 4,
            c = p.text2,
            t = EMPTY,
        );
    }
    for (i, r) in rows.iter().enumerate() {
        let top = HEADER + ROW * i as i64;
        if i > 0 {
            s.push_str(&svg_hline(top, p));
        }
        let score_big = r.score.is_some();
        let _ = write!(
            s,
            concat!(
                r#"<text x="16" y="{ry}" font-size="12" font-family="{mono}" fill="{t3}">{rank}</text>"#,
                r#"<text x="52" y="{ny}" font-size="14" font-weight="600" fill="{t1}">{name}</text>"#,
                r#"<text x="52" y="{my}" font-size="11" fill="{t2}">{meta}</text>"#,
                r#"<text x="{sx}" y="{sy}" font-size="{ss}" font-weight="{sw}" text-anchor="end" fill="{sc}">{score}</text>"#
            ),
            ry = top + 28,
            ny = top + 21,
            my = top + 37,
            sx = WIDTH - 16,
            sy = top + if score_big { 31 } else { 28 },
            ss = if score_big { 20 } else { 11 },
            sw = if score_big { 700 } else { 400 },
            sc = if score_big { p.accent } else { p.text3 },
            mono = esc(MONO_STACK),
            t1 = p.text,
            t2 = p.text2,
            t3 = p.text3,
            rank = esc(&rank_text(r.rank)),
            name = esc(&trunc(&r.name, 30)),
            meta = esc(&meta_line(r, 40)),
            score = esc(&score_text(r.score)),
        );
    }

    let fy = HEADER + body;
    s.push_str(&svg_hline(fy, p));
    s.push_str(&svg_footer(fy + 21, p));
    s.push_str("</svg>");
    s
}

/// Single-build card, 420x140: name, author, rank, big score, status,
/// verified/estimated, confidence.
pub fn build_svg(row: &CardRow, theme: Theme) -> String {
    let p = theme.palette();
    const H: i64 = 140;
    let title = format!("actiVIty: {}, score {}", row.name.trim(), score_text(row.score));
    let mut s = svg_open(WIDTH, H, &title, p);

    let rank = match row.rank {
        Some(r) => format!("Rank #{r}"),
        None => "Unranked".to_string(),
    };
    let author = row.author.trim();
    let author = if author.is_empty() {
        String::new()
    } else {
        format!("by {}", trunc(author, 30))
    };
    let mut tags = vec![verified_text(row.verified).to_string()];
    if let Some(st) = row.status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        tags.insert(0, st.to_string());
    }
    if let Some(c) = confidence_text(row.confidence.as_deref()) {
        tags.push(c.to_string());
    }
    let tags = trunc(&tags.join(" · "), 46);

    let _ = write!(
        s,
        concat!(
            r#"<text x="16" y="26" font-size="11" font-family="{mono}" fill="{t3}">{rank}</text>"#,
            r#"<text x="16" y="52" font-size="17" font-weight="600" fill="{t1}">{name}</text>"#,
            r#"<text x="16" y="72" font-size="12" fill="{t2}">{author}</text>"#,
            r#"<text x="16" y="96" font-size="12" fill="{t2}">{tags}</text>"#
        ),
        mono = esc(MONO_STACK),
        t1 = p.text,
        t2 = p.text2,
        t3 = p.text3,
        rank = esc(&rank),
        name = esc(&trunc(&row.name, 26)),
        author = esc(&author),
        tags = esc(&tags),
    );

    match row.score {
        Some(v) => {
            let _ = write!(
                s,
                concat!(
                    r#"<text x="{x}" y="64" font-size="40" font-weight="700" text-anchor="end" fill="{a}">{v}</text>"#,
                    r#"<text x="{x}" y="82" font-size="11" text-anchor="end" fill="{t3}">Score / 100</text>"#
                ),
                x = WIDTH - 16,
                a = p.accent,
                t3 = p.text3,
                v = v.clamp(0, 100),
            );
        }
        None => {
            let _ = write!(
                s,
                r#"<text x="{x}" y="58" font-size="13" text-anchor="end" fill="{t3}">Not scored</text>"#,
                x = WIDTH - 16,
                t3 = p.text3,
            );
        }
    }

    s.push_str(&svg_hline(110, p));
    s.push_str(&svg_wordmark(16, 130, p).replace("font-size=\"15\"", "font-size=\"12\""));
    let _ = write!(
        s,
        r#"<text x="{x}" y="130" font-size="11" text-anchor="end" fill="{c}">Scores updated live</text>"#,
        x = WIDTH - 16,
        c = p.text3,
    );
    s.push_str("</svg>");
    s
}

/// Full HTML document for an `<iframe>`: the leaderboard with every row
/// linking to `{origin}/builds/{id}` and header/footer linking to
/// `{origin}/`. Inline CSS only, no JS; works at 100% width down to 300px.
pub fn top_html(rows: &[CardRow], theme: Theme, origin: &str) -> String {
    let p = theme.palette();
    let origin = origin.trim_end_matches('/');
    let home = esc(&format!("{origin}/"));
    let rows = &rows[..rows.len().min(MAX_ROWS)];

    let mut h = String::with_capacity(4096);
    let _ = write!(
        h,
        r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="{scheme}">
<title>actiVIty: {title}</title>
<style>
*{{box-sizing:border-box;margin:0;padding:0}}
html,body{{background:{panel};color:{text};font-family:{font};font-size:14px;line-height:1.35;-webkit-font-smoothing:antialiased}}
a{{color:inherit;text-decoration:none}}
.card{{min-width:300px;width:100%;background:{panel};border:1px solid {line};border-radius:8px;overflow:hidden}}
.hd,.ft{{display:flex;align-items:center;justify-content:space-between;gap:12px;padding:12px 16px}}
.hd{{border-bottom:1px solid {line}}}
.ft{{border-top:1px solid {line};font-size:11px;color:{text3}}}
.wm{{font-size:15px;font-weight:600;color:{text};white-space:nowrap}}
.wm b{{font-weight:800;color:{accent}}}
.sub{{font-size:12px;color:{text2};text-align:right;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
ol{{list-style:none}}
li+li{{border-top:1px solid {line}}}
.row{{display:flex;align-items:center;gap:12px;padding:10px 16px;transition:background-color 150ms ease-out}}
.row:hover,.row:focus-visible{{background:{line};outline:none}}
.rk{{flex:0 0 28px;font-family:{mono};font-size:12px;color:{text3}}}
.mid{{flex:1 1 auto;min-width:0}}
.nm,.mt{{display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
.nm{{font-weight:600}}
.mt{{font-size:11px;color:{text2}}}
.sc{{flex:0 0 auto;font-size:20px;font-weight:700;color:{accent};font-variant-numeric:tabular-nums}}
.sc.ns{{font-size:11px;font-weight:400;color:{text3}}}
.empty{{padding:16px;color:{text2}}}
@media (prefers-reduced-motion:reduce){{.row{{transition:none}}}}
</style></head><body>
<div class="card">
<a class="hd" href="{home}" target="_blank" rel="noopener"><span class="wm">acti<b>VI</b>ty</span><span class="sub">{title}</span></a>
"#,
        scheme = if theme == Theme::Light { "light" } else { "dark" },
        title = esc(TITLE),
        panel = p.panel,
        line = p.line,
        text = p.text,
        text2 = p.text2,
        text3 = p.text3,
        accent = p.accent,
        font = FONT_STACK,
        mono = MONO_STACK,
        home = home,
    );

    if rows.is_empty() {
        let _ = writeln!(h, r#"<p class="empty">{EMPTY}</p>"#);
    } else {
        h.push_str("<ol>\n");
        for r in rows {
            let href = format!("{origin}/builds/{}", crate::public_api::enc(&r.id));
            let (sc_class, score) = match r.score {
                Some(_) => ("sc", score_text(r.score)),
                None => ("sc ns", score_text(None)),
            };
            let _ = writeln!(
                h,
                r#"<li><a class="row" href="{href}" target="_blank" rel="noopener"><span class="rk">{rank}</span><span class="mid"><span class="nm">{name}</span><span class="mt">{meta}</span></span><span class="{sc_class}">{score}</span></a></li>"#,
                href = esc(&href),
                rank = esc(&rank_text(r.rank)),
                name = esc(&trunc(&r.name, 48)),
                meta = esc(&meta_line(r, 64)),
                score = esc(&score),
            );
        }
        h.push_str("</ol>\n");
    }

    let _ = write!(
        h,
        r#"<a class="ft" href="{home}" target="_blank" rel="noopener"><span>{footer}</span></a>
</div>
</body></html>
"#,
        footer = esc(FOOTER),
    );
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, rank: i64, name: &str, score: Option<i64>) -> CardRow {
        CardRow {
            id: id.into(),
            rank: Some(rank),
            name: name.into(),
            author: "someone".into(),
            score,
            status: Some("Playable".into()),
            verified: rank == 1,
            confidence: Some("high".into()),
        }
    }

    #[test]
    fn theme_parse() {
        assert_eq!(Theme::parse(Some("light")), Theme::Light);
        assert_eq!(Theme::parse(Some("LIGHT")), Theme::Light);
        assert_eq!(Theme::parse(Some("dark")), Theme::Dark);
        assert_eq!(Theme::parse(Some("bogus")), Theme::Dark);
        assert_eq!(Theme::parse(None), Theme::Dark);
    }

    #[test]
    fn escapes_everything() {
        let evil = r#"<script>alert("x")</script> & 'y'"#;
        let mut r = row("a", 1, evil, Some(80));
        r.author = evil.into();
        for out in [
            top_svg(std::slice::from_ref(&r), Theme::Dark),
            build_svg(&r, Theme::Light),
            top_html(std::slice::from_ref(&r), Theme::Dark, "https://example.org"),
        ] {
            assert!(!out.contains("<script>"), "{out}");
            assert!(!out.contains(r#""x""#));
            assert!(!out.contains("'y'"));
            assert!(out.contains("&lt;script&gt;"));
            assert!(out.contains("&amp;"));
            assert!(out.contains("&quot;") || out.contains("&#39;"));
        }
        assert_eq!(esc(r#"<a href="x">&'"#), "&lt;a href=&quot;x&quot;&gt;&amp;&#39;");
    }

    #[test]
    fn truncation_is_char_safe() {
        let long = "Ünïcödé build ".repeat(10);
        let t = trunc(&long, 12);
        assert_eq!(t.chars().count(), 12);
        assert!(t.ends_with('…'));
        assert_eq!(trunc("short", 12), "short");
        let _ = top_svg(&[row("u", 1, &"漢字".repeat(50), Some(1))], Theme::Dark);
    }

    #[test]
    fn empty_top_svg() {
        let s = top_svg(&[], Theme::Dark);
        assert!(s.starts_with("<svg"));
        assert!(s.ends_with("</svg>"));
        assert!(s.contains("No builds yet"));
        assert!(s.contains(r#"role="img""#));
        assert!(s.contains("<title"));
        assert!(s.contains("Scores from actiVIty"));
    }

    #[test]
    fn top_svg_grows_and_scores() {
        let one = top_svg(&[row("a", 1, "A", Some(91))], Theme::Dark);
        let two = top_svg(
            &[row("a", 1, "A", Some(91)), row("b", 2, "B", None)],
            Theme::Light,
        );
        assert!(one.contains(r#"height="130""#));
        assert!(two.contains(r#"height="178""#));
        assert!(two.contains(">91<"));
        assert!(two.contains("Not scored"));
        assert!(!two.contains(">0<"));
        assert!(two.contains(LIGHT.panel));
    }

    #[test]
    fn build_svg_fields() {
        let s = build_svg(&row("a", 1, "Alpha", Some(88)), Theme::Dark);
        assert!(s.contains(">88<"));
        assert!(s.contains("Rank #1"));
        assert!(s.contains("Verified"));
        assert!(s.contains("High confidence"));
        let mut r = row("b", 4, "Beta", None);
        r.verified = false;
        let s = build_svg(&r, Theme::Light);
        assert!(s.contains("Not scored"));
        assert!(s.contains("Estimated"));
        assert!(s.contains(r#"width="420" height="140" viewBox="0 0 420 140""#));
    }

    #[test]
    fn top_html_links_rows() {
        let rows = [row("alpha", 1, "Alpha", Some(90)), row("beta", 2, "Beta", None)];
        let h = top_html(&rows, Theme::Light, "https://activity.example/");
        assert!(h.starts_with("<!DOCTYPE html>"));
        assert!(h.contains(r#"href="https://activity.example/builds/alpha" target="_blank" rel="noopener""#));
        assert!(h.contains(r#"href="https://activity.example/builds/beta" target="_blank" rel="noopener""#));
        assert!(h.contains(r#"href="https://activity.example/" target="_blank" rel="noopener""#));
        assert!(!h.contains("<script"));
        assert!(h.contains("Not scored"));
        let empty = top_html(&[], Theme::Dark, "https://activity.example");
        assert!(empty.contains("No builds yet"));
    }
}
