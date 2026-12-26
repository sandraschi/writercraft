//! Export of a manuscript as one HTML page in standard manuscript format: Courier-width type,
//! double spacing, wide margins, indented paragraphs, `#` for a scene break. It prints from any
//! browser and opens in Word.

use crate::text::Prose;

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Inline Markdown: `**strong**`, `*emphasis*`, `_emphasis_` and `` `code` ``.
fn inline(s: &str) -> String {
    let s = escape(s);
    let mut out = String::with_capacity(s.len());
    let mut rest = s.as_str();
    let mut before = ' ';
    while let Some(c) = rest.chars().next() {
        let marks: &[(&str, &str)] = &[("**", "strong"), ("*", "em"), ("_", "em"), ("`", "code")];
        let hit = marks.iter().find_map(|(mark, tag)| {
            let body = rest.strip_prefix(mark)?;
            // snake_case and 2 * 3 are not emphasis.
            if (*mark == "_" && before.is_alphanumeric()) || body.starts_with(char::is_whitespace) {
                return None;
            }
            let end = body.find(mark).filter(|e| *e > 0)?;
            Some((body, end, mark.len(), *tag))
        });
        if let Some((body, end, mark, tag)) = hit {
            let inner = if tag == "code" {
                body[..end].to_string()
            } else {
                body[..end].replace("**", "").replace('*', "")
            };
            out.push_str(&format!("<{tag}>{inner}</{tag}>"));
            rest = &body[end + mark..];
            before = 'x';
        } else {
            out.push(c);
            before = c;
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// Word count as agents expect it: to the nearest hundred.
fn rounded(words: usize) -> usize {
    (words + 50) / 100 * 100
}

pub fn to_html(title: &str, author: &str, markdown: &str) -> String {
    let words = Prose::read(markdown).words.len();
    let (t, a) = (escape(title), escape(author));
    let mut body = String::new();
    let mut para: Vec<&str> = Vec::new();
    let mut in_code = false;
    let mut quote = false;
    let flush = |para: &mut Vec<&str>, quote: &mut bool, body: &mut String| {
        if !para.is_empty() {
            let class = if *quote { " class=\"quote\"" } else { "" };
            body.push_str(&format!("<p{class}>{}</p>\n", inline(&para.join(" "))));
            para.clear();
        }
        *quote = false;
    };
    for raw in markdown.lines() {
        let line = raw.trim();
        if line.starts_with("```") {
            flush(&mut para, &mut quote, &mut body);
            body.push_str(if in_code { "</pre>\n" } else { "<pre>" });
            in_code = !in_code;
        } else if in_code {
            body.push_str(&escape(raw));
            body.push('\n');
        } else if line.is_empty() {
            flush(&mut para, &mut quote, &mut body);
        } else if let Some(h) = line.strip_prefix("# ") {
            flush(&mut para, &mut quote, &mut body);
            body.push_str(&format!("<h1>{}</h1>\n", inline(h)));
        } else if line.starts_with("##") {
            flush(&mut para, &mut quote, &mut body);
            let h = line.trim_start_matches('#').trim();
            body.push_str(&format!("<h2>{}</h2>\n", inline(h)));
        } else if line.len() >= 3 && line.chars().all(|c| matches!(c, '-' | '*' | '_' | ' ')) {
            flush(&mut para, &mut quote, &mut body);
            body.push_str("<p class=\"break\">#</p>\n");
        } else {
            let item = line.strip_prefix("- ").or_else(|| line.strip_prefix("* "));
            if let Some(q) = line.strip_prefix('>') {
                quote = true;
                para.push(q.trim());
            } else if let Some(item) = item {
                flush(&mut para, &mut quote, &mut body);
                para.push(item);
            } else {
                para.push(line);
            }
        }
    }
    flush(&mut para, &mut quote, &mut body);
    if in_code {
        body.push_str("</pre>\n");
    }
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>{t}</title>\n<style>\n\
@page {{ size: A4; margin: 2.54cm }}\n\
body {{ font: 12pt/2 \"Courier New\", Courier, monospace; max-width: 16cm; margin: 2.54cm auto; color: #000; background: #fff }}\n\
p {{ margin: 0; text-indent: 1.27cm }}\n\
h1 {{ font-size: 12pt; text-align: center; margin: 6cm 0 1cm; page-break-before: always }}\n\
h2 {{ font-size: 12pt; margin: 1cm 0 0 }}\n\
.break {{ text-align: center; text-indent: 0 }}\n\
.quote {{ margin: 0 1.27cm; text-indent: 0 }}\n\
.front {{ display: flex; justify-content: space-between; line-height: 1.2 }}\n\
.title {{ text-align: center; margin-top: 8cm }}\n\
pre {{ line-height: 1.2; white-space: pre-wrap }}\n\
</style></head><body>\n\
<div class=\"front\"><span>{a}</span><span>about {} words</span></div>\n\
<div class=\"title\">{t}<br>by {a}</div>\n{body}</body></html>\n",
        rounded(words)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapters_scene_breaks_and_emphasis() {
        let h = to_html(
            "A & B",
            "C. D.",
            "# One\n\nShe *ran* to snake_case_town\nand **fell**.\n\n***\n\n> Quoted.\n",
        );
        assert!(h.contains("<title>A &amp; B</title>"));
        assert!(h.contains("<h1>One</h1>"));
        assert!(h.contains("<p>She <em>ran</em> to snake_case_town and <strong>fell</strong>.</p>"));
        assert!(h.contains("<p class=\"break\">#</p>"));
        assert!(h.contains("<p class=\"quote\">Quoted.</p>"));
    }

    #[test]
    fn markup_in_the_text_is_escaped() {
        let h = to_html("t", "a", "<script>alert(1)</script> 2 * 3 * 4");
        assert!(!h.contains("<script>"));
        assert!(h.contains("2 * 3 * 4"));
    }

    #[test]
    fn unclosed_marks_do_not_lose_text() {
        for t in ["*open", "**", "`x", "_", "***x", "a*"] {
            let _ = to_html("t", "a", t);
        }
        assert!(to_html("t", "a", "*open words").contains("*open words"));
        assert_eq!(rounded(1249), 1200);
    }
}
