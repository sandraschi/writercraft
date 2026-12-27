//! Manuscript exporters: Shunn Standard Manuscript Format (`.rtf`, `.shunn.html`),
//! EPUB 3 (`.epub`), and PDF 1.4 (`.pdf`).
//!
//! Pure Rust, offline-first, zero external binaries required.

use crate::text::Prose;
use std::fmt::Write as _;

/// A parsed block from Markdown manuscript text.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Block {
    Chapter(String),
    Subheading(String),
    SceneBreak,
    Quote(String),
    Code(String),
    Paragraph(String),
}

fn parse_blocks(markdown: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut para: Vec<&str> = Vec::new();
    let mut code: Vec<&str> = Vec::new();
    let mut in_code = false;
    let mut quote = false;

    let flush = |para: &mut Vec<&str>, quote: &mut bool, blocks: &mut Vec<Block>| {
        if !para.is_empty() {
            let joined = para.join(" ");
            if *quote {
                blocks.push(Block::Quote(joined));
            } else {
                blocks.push(Block::Paragraph(joined));
            }
            para.clear();
        }
        *quote = false;
    };

    for raw in markdown.lines() {
        let line = raw.trim();
        if line.starts_with("```") {
            flush(&mut para, &mut quote, &mut blocks);
            if in_code {
                blocks.push(Block::Code(code.join("\n")));
                code.clear();
            }
            in_code = !in_code;
        } else if in_code {
            code.push(raw);
        } else if line.is_empty() {
            flush(&mut para, &mut quote, &mut blocks);
        } else if let Some(h) = line.strip_prefix("# ") {
            flush(&mut para, &mut quote, &mut blocks);
            blocks.push(Block::Chapter(h.trim().to_string()));
        } else if line.starts_with("##") {
            flush(&mut para, &mut quote, &mut blocks);
            blocks.push(Block::Subheading(
                line.trim_start_matches('#').trim().to_string(),
            ));
        } else if line.len() >= 3 && line.chars().all(|c| matches!(c, '-' | '*' | '_' | ' ')) {
            flush(&mut para, &mut quote, &mut blocks);
            blocks.push(Block::SceneBreak);
        } else if let Some(q) = line.strip_prefix('>') {
            quote = true;
            para.push(q.trim());
        } else if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            flush(&mut para, &mut quote, &mut blocks);
            para.push(item);
        } else {
            para.push(line);
        }
    }
    flush(&mut para, &mut quote, &mut blocks);
    if in_code && !code.is_empty() {
        blocks.push(Block::Code(code.join("\n")));
    }
    blocks
}

fn rounded_words(markdown: &str) -> usize {
    let words = Prose::read(markdown).words.len();
    (words + 50) / 100 * 100
}

fn short_header(title: &str, author: &str) -> String {
    let last = author
        .split_whitespace()
        .last()
        .filter(|s| !s.is_empty())
        .unwrap_or("AUTHOR");
    let short_title: String = title
        .split_whitespace()
        .take(4)
        .collect::<Vec<_>>()
        .join(" ");
    let slug = if short_title.is_empty() {
        "UNTITLED".to_string()
    } else {
        short_title.to_uppercase()
    };
    format!("{} / {}", last.to_uppercase(), slug)
}

fn strip_inline_md(s: &str) -> String {
    s.replace("**", "")
        .replace("__", "")
        .replace(['*', '`'], "")
}

// ---------------------------------------------------------------------------
// 1. Shunn Standard Manuscript Format (.rtf and .shunn.html)
// ---------------------------------------------------------------------------

fn rtf_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '\n' => out.push_str("\\line "),
            c if (c as u32) < 128 => out.push(c),
            c => {
                let code = c as u32;
                if code <= 0xFFFF {
                    let signed = code as i16;
                    let _ = write!(out, "\\u{signed}?");
                } else {
                    out.push('?');
                }
            }
        }
    }
    out
}

/// Converts inline `*em*` / `_em_` into RTF italics (`{\i ...}`), as Shunn recommends
/// italics (or underline) in modern submissions.
fn rtf_inline(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    let mut before = ' ';
    while let Some(c) = rest.chars().next() {
        let marks: &[(&str, &str)] = &[("**", "\\b "), ("*", "\\i "), ("_", "\\i ")];
        let hit = marks.iter().find_map(|(mark, cmd)| {
            let body = rest.strip_prefix(mark)?;
            if (*mark == "_" && before.is_alphanumeric()) || body.starts_with(char::is_whitespace) {
                return None;
            }
            let end = body.find(mark).filter(|e| *e > 0)?;
            Some((body, end, mark.len(), *cmd))
        });
        if let Some((body, end, mark_len, cmd)) = hit {
            let inner = rtf_escape(&body[..end]);
            let _ = write!(out, "{{{cmd}{inner}}}");
            rest = &body[end + mark_len..];
            before = 'x';
        } else {
            out.push_str(&rtf_escape(&c.to_string()));
            before = c;
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// Writes a Shunn Standard Manuscript Format RTF file:
/// US Letter, 1-inch margins, 12pt Courier New, double-spaced, 0.5-inch first-line indent,
/// running header `LASTNAME / SHORT TITLE / <page>` suppressed on page 1,
/// contact/word-count header on page 1, centered `#` scene breaks, `###` end mark.
pub fn to_shunn_rtf(title: &str, author: &str, markdown: &str) -> String {
    let words = rounded_words(markdown);
    let hdr = rtf_escape(&short_header(title, author));
    let author_esc = rtf_escape(if author.is_empty() { "Author" } else { author });
    let title_esc = rtf_escape(if title.is_empty() { "Untitled" } else { title });

    let mut out = String::with_capacity(markdown.len() + 1024);
    out.push_str("{\\rtf1\\ansi\\ansicpg1252\\deff0\n");
    out.push_str("{\\fonttbl{\\f0\\fmodern\\fcharset0 Courier New;}}\n");
    // US Letter (12240 x 15840 twips), 1-inch margins (1440 twips), titlepg suppresses header on page 1
    out.push_str(
        "\\paperw12240\\paperh15840\\margl1440\\margr1440\\margt1440\\margb1440\\titlepg\n",
    );
    let _ = writeln!(
        out,
        "{{\\header \\pard\\qr\\f0\\fs24 {hdr} / {{\\field{{\\*\\fldinst PAGE}}}}\\par}}"
    );
    out.push_str("\\f0\\fs24\\sl480\\slmult1\n");

    // Page 1 header block: author left, approximate word count right
    let _ = writeln!(
        out,
        "\\pard\\sl240\\slmult1\\tqr\\tx9360 {author_esc}\\tab about {words} words\\par"
    );
    out.push_str("\\pard\\sl480\\slmult1\\par\\par\\par\\par\\par\n");
    let _ = writeln!(out, "\\pard\\qc\\sl480\\slmult1 {title_esc}\\par");
    let _ = writeln!(out, "\\pard\\qc\\sl480\\slmult1 by {author_esc}\\par");
    out.push_str("\\pard\\sl480\\slmult1\\par\\par\n");

    let mut first_chapter = true;
    for block in parse_blocks(markdown) {
        match block {
            Block::Chapter(h) => {
                if !first_chapter {
                    out.push_str("\\page\n");
                }
                first_chapter = false;
                let _ = writeln!(
                    out,
                    "\\pard\\qc\\sb1440\\sa480\\sl480\\slmult1 {}\\par",
                    rtf_inline(&h)
                );
            }
            Block::Subheading(h) => {
                let _ = writeln!(
                    out,
                    "\\pard\\qc\\sb480\\sa240\\sl480\\slmult1 {}\\par",
                    rtf_inline(&h)
                );
            }
            Block::SceneBreak => {
                out.push_str("\\pard\\qc\\sl480\\slmult1 #\\par\n");
            }
            Block::Quote(q) => {
                let _ = writeln!(
                    out,
                    "\\pard\\li720\\ri720\\sl480\\slmult1 {}\\par",
                    rtf_inline(&q)
                );
            }
            Block::Code(c) => {
                let _ = writeln!(out, "\\pard\\li720\\sl240\\slmult1 {}\\par", rtf_escape(&c));
            }
            Block::Paragraph(p) => {
                let _ = writeln!(out, "\\pard\\fi720\\sl480\\slmult1 {}\\par", rtf_inline(&p));
            }
        }
    }
    out.push_str("\\pard\\qc\\sb480\\sl480\\slmult1 ###\\par\n");
    out.push_str("}\n");
    out
}

/// Shunn Standard Manuscript Format as printable HTML (with `@page` running headers).
pub fn to_shunn_html(title: &str, author: &str, markdown: &str) -> String {
    let base = crate::manuscript::to_html(title, author, markdown);
    let hdr = short_header(title, author).replace('"', "'");
    let shunn_page = format!(
        "@page {{ size: letter; margin: 1in; @top-right {{ content: \"{hdr} / \" counter(page); font: 12pt \"Courier New\", Courier, monospace; }} }}\n\
@page :first {{ @top-right {{ content: none; }} }}"
    );
    let with_hdr = base.replace("@page { size: A4; margin: 2.54cm }", &shunn_page);
    with_hdr.replace("</body>", "<p class=\"break\">###</p>\n</body>")
}

// ---------------------------------------------------------------------------
// 2. EPUB 3 (.epub) — pure-Rust stored ZIP archive
// ---------------------------------------------------------------------------

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn xhtml_inline(s: &str) -> String {
    let s = xml_escape(s);
    let mut out = String::with_capacity(s.len());
    let mut rest = s.as_str();
    let mut before = ' ';
    while let Some(c) = rest.chars().next() {
        let marks: &[(&str, &str)] = &[("**", "strong"), ("*", "em"), ("_", "em"), ("`", "code")];
        let hit = marks.iter().find_map(|(mark, tag)| {
            let body = rest.strip_prefix(mark)?;
            if (*mark == "_" && before.is_alphanumeric()) || body.starts_with(char::is_whitespace) {
                return None;
            }
            let end = body.find(mark).filter(|e| *e > 0)?;
            Some((body, end, mark.len(), *tag))
        });
        if let Some((body, end, mark_len, tag)) = hit {
            let inner = &body[..end];
            let _ = write!(out, "<{tag}>{inner}</{tag}>");
            rest = &body[end + mark_len..];
            before = 'x';
        } else {
            out.push(c);
            before = c;
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

struct StoredZip {
    buf: Vec<u8>,
    entries: Vec<(String, u32, u32, u32)>, // (name, crc, size, local_offset)
}

impl StoredZip {
    fn new() -> Self {
        Self {
            buf: Vec::new(),
            entries: Vec::new(),
        }
    }

    fn add(&mut self, name: &str, data: &[u8]) {
        let offset = self.buf.len() as u32;
        let crc = crc32(data);
        let size = data.len() as u32;
        let name_bytes = name.as_bytes();
        // Local file header
        self.buf.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        self.buf.extend_from_slice(&20u16.to_le_bytes()); // version needed: 2.0
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // flags
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // method 0 = stored
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // mod time
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // mod date
        self.buf.extend_from_slice(&crc.to_le_bytes());
        self.buf.extend_from_slice(&size.to_le_bytes());
        self.buf.extend_from_slice(&size.to_le_bytes());
        self.buf
            .extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // extra len
        self.buf.extend_from_slice(name_bytes);
        self.buf.extend_from_slice(data);
        self.entries.push((name.to_string(), crc, size, offset));
    }

    fn finish(mut self) -> Vec<u8> {
        let cd_offset = self.buf.len() as u32;
        for (name, crc, size, offset) in &self.entries {
            let name_bytes = name.as_bytes();
            self.buf.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
            self.buf.extend_from_slice(&20u16.to_le_bytes()); // version made by
            self.buf.extend_from_slice(&20u16.to_le_bytes()); // version needed
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // flags
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // method 0 = stored
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // time
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // date
            self.buf.extend_from_slice(&crc.to_le_bytes());
            self.buf.extend_from_slice(&size.to_le_bytes());
            self.buf.extend_from_slice(&size.to_le_bytes());
            self.buf
                .extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // extra
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // comment
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // disk start
            self.buf.extend_from_slice(&0u16.to_le_bytes()); // internal attr
            self.buf.extend_from_slice(&0u32.to_le_bytes()); // external attr
            self.buf.extend_from_slice(&offset.to_le_bytes());
            self.buf.extend_from_slice(name_bytes);
        }
        let cd_size = (self.buf.len() as u32).saturating_sub(cd_offset);
        let count = self.entries.len() as u16;
        // End of central directory record
        self.buf.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // disk
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // cd disk
        self.buf.extend_from_slice(&count.to_le_bytes());
        self.buf.extend_from_slice(&count.to_le_bytes());
        self.buf.extend_from_slice(&cd_size.to_le_bytes());
        self.buf.extend_from_slice(&cd_offset.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes()); // comment len
        self.buf
    }
}

/// Builds a spec-compliant EPUB 3 package (`.epub`) from a manuscript.
pub fn to_epub(title: &str, author: &str, markdown: &str) -> Vec<u8> {
    let book_title = if title.is_empty() { "Untitled" } else { title };
    let book_author = if author.is_empty() { "Unknown" } else { author };

    // Split blocks into chapters (each `# ` heading starts a chapter).
    let mut chapters: Vec<(String, Vec<Block>)> = Vec::new();
    for block in parse_blocks(markdown) {
        match block {
            Block::Chapter(h) => chapters.push((h, Vec::new())),
            other => {
                if chapters.is_empty() {
                    chapters.push((book_title.to_string(), Vec::new()));
                }
                if let Some((_, list)) = chapters.last_mut() {
                    list.push(other);
                }
            }
        }
    }
    if chapters.is_empty() {
        chapters.push((book_title.to_string(), Vec::new()));
    }

    let mut zip = StoredZip::new();
    // 1. mimetype MUST be first and stored uncompressed.
    zip.add("mimetype", b"application/epub+zip");

    // 2. META-INF/container.xml
    let container = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n\
  <rootfiles>\n\
    <rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/>\n\
  </rootfiles>\n\
</container>\n";
    zip.add("META-INF/container.xml", container.as_bytes());

    // 3. OEBPS/style.css
    let css = "body { font-family: Georgia, serif; line-height: 1.6; margin: 1.5em; }\n\
h1 { text-align: center; margin: 2em 0 1em; page-break-before: always; }\n\
h2 { margin: 1.5em 0 0.5em; }\n\
p { text-indent: 1.2em; margin: 0 0 0.4em; }\n\
p.break { text-align: center; text-indent: 0; margin: 1.2em 0; }\n\
blockquote { margin: 1em 2em; font-style: italic; }\n\
pre { font-family: monospace; white-space: pre-wrap; }\n";
    zip.add("OEBPS/style.css", css.as_bytes());

    // 4. Chapters
    let mut manifest_items = String::new();
    let mut spine_items = String::new();
    let mut nav_items = String::new();

    for (idx, (ch_title, blocks)) in chapters.iter().enumerate() {
        let num = idx + 1;
        let fname = format!("ch{num:02}.xhtml");
        let id = format!("ch{num:02}");
        let mut body = String::new();
        let _ = writeln!(body, "<h1>{}</h1>", xhtml_inline(ch_title));
        for b in blocks {
            match b {
                Block::Chapter(h) => {
                    let _ = writeln!(body, "<h1>{}</h1>", xhtml_inline(h));
                }
                Block::Subheading(h) => {
                    let _ = writeln!(body, "<h2>{}</h2>", xhtml_inline(h));
                }
                Block::SceneBreak => {
                    body.push_str("<p class=\"break\">#</p>\n");
                }
                Block::Quote(q) => {
                    let _ = writeln!(body, "<blockquote><p>{}</p></blockquote>", xhtml_inline(q));
                }
                Block::Code(c) => {
                    let _ = writeln!(body, "<pre>{}</pre>", xml_escape(c));
                }
                Block::Paragraph(p) => {
                    let _ = writeln!(body, "<p>{}</p>", xhtml_inline(p));
                }
            }
        }
        let xhtml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE html>\n\
<html xmlns=\"http://www.w3.org/1999/xhtml\" lang=\"en\">\n\
<head><meta charset=\"utf-8\"/><title>{}</title><link rel=\"stylesheet\" href=\"style.css\"/></head>\n\
<body>\n{body}</body>\n</html>\n",
            xml_escape(ch_title)
        );
        zip.add(&format!("OEBPS/{fname}"), xhtml.as_bytes());

        let _ = writeln!(
            manifest_items,
            "    <item id=\"{id}\" href=\"{fname}\" media-type=\"application/xhtml+xml\"/>"
        );
        let _ = writeln!(spine_items, "    <itemref idref=\"{id}\"/>");
        let _ = writeln!(
            nav_items,
            "      <li><a href=\"{fname}\">{}</a></li>",
            xml_escape(ch_title)
        );
    }

    // 5. OEBPS/nav.xhtml
    let nav = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE html>\n\
<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" lang=\"en\">\n\
<head><meta charset=\"utf-8\"/><title>Table of Contents</title></head>\n\
<body>\n  <nav epub:type=\"toc\" id=\"toc\">\n    <h1>{}</h1>\n    <ol>\n{nav_items}    </ol>\n  </nav>\n</body>\n</html>\n",
        xml_escape(book_title)
    );
    zip.add("OEBPS/nav.xhtml", nav.as_bytes());

    // 6. OEBPS/content.opf
    let modified = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ");
    let uid = format!("urn:writercraft:{}", crate::desk::slug(book_title));
    let opf = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"bookid\">\n\
  <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n\
    <dc:identifier id=\"bookid\">{}</dc:identifier>\n\
    <dc:title>{}</dc:title>\n\
    <dc:creator>{}</dc:creator>\n\
    <dc:language>en</dc:language>\n\
    <meta property=\"dcterms:modified\">{modified}</meta>\n\
  </metadata>\n\
  <manifest>\n\
    <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n\
    <item id=\"css\" href=\"style.css\" media-type=\"text/css\"/>\n\
{manifest_items}  </manifest>\n\
  <spine>\n\
{spine_items}  </spine>\n\
</package>\n",
        xml_escape(&uid),
        xml_escape(book_title),
        xml_escape(book_author)
    );
    zip.add("OEBPS/content.opf", opf.as_bytes());

    zip.finish()
}

// ---------------------------------------------------------------------------
// 3. PDF 1.4 (.pdf) — pure-Rust Shunn manuscript PDF with Base-14 Courier
// ---------------------------------------------------------------------------

/// Encodes UTF-8 text into PDF WinAnsi (CP1252) literal string bytes.
fn pdf_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        let b: u8 = match ch {
            '\\' => {
                out.push_str("\\\\");
                continue;
            }
            '(' => {
                out.push_str("\\(");
                continue;
            }
            ')' => {
                out.push_str("\\)");
                continue;
            }
            '\u{2014}' => b'-',
            '\u{2013}' => b'-',
            '\u{2018}' | '\u{2019}' => b'\'',
            '\u{201C}' | '\u{201D}' => b'"',
            '\u{2026}' => {
                out.push_str("...");
                continue;
            }
            c if (c as u32) >= 0x20 && (c as u32) <= 0x7E => c as u8,
            c if (c as u32) >= 0xA0 && (c as u32) <= 0xFF => c as u8,
            _ => b'?',
        };
        if b < 0x80 {
            out.push(b as char);
        } else {
            let _ = write!(out, "\\{b:03o}");
        }
    }
    out
}

fn wrap_words(text: &str, max_cols: usize, first_indent: usize) -> Vec<(usize, String)> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    let mut indent = first_indent;
    let mut limit = max_cols.saturating_sub(indent).max(10);

    for word in text.split_whitespace() {
        if cur.is_empty() {
            cur.push_str(word);
        } else if cur.chars().count() + 1 + word.chars().count() <= limit {
            cur.push(' ');
            cur.push_str(word);
        } else {
            lines.push((indent, cur));
            cur = word.to_string();
            indent = 0;
            limit = max_cols.max(10);
        }
    }
    if !cur.is_empty() {
        lines.push((indent, cur));
    }
    lines
}

/// Generates a clean, printable PDF 1.4 manuscript in Shunn Standard Manuscript Format
/// (US Letter, 1-inch margins, 12pt Courier, double-spaced, running headers on pages 2+).
pub fn to_pdf(title: &str, author: &str, markdown: &str) -> Vec<u8> {
    let book_title = if title.is_empty() { "Untitled" } else { title };
    let book_author = if author.is_empty() { "Author" } else { author };
    let words = rounded_words(markdown);
    let hdr_prefix = short_header(book_title, book_author);

    // US Letter: 612 x 792 pt; 1-inch margins => printable x in [72, 540] (468 pt).
    // 12pt Courier char width is 7.2 pt => 65 characters per line.
    // Double spacing => 24 pt per line; y from 708 down to 72 => 26 lines per page.
    const MARGIN_X: f32 = 72.0;
    const TOP_Y: f32 = 708.0;
    const BOTTOM_Y: f32 = 72.0;
    const LEADING: f32 = 24.0;
    const CHAR_W: f32 = 7.2;
    const MAX_COLS: usize = 65;

    let mut pages: Vec<String> = Vec::new();
    let mut cur_page = String::new();
    let mut y = TOP_Y;

    let start_page = |pages: &mut Vec<String>, cur_page: &mut String, y: &mut f32| {
        if !cur_page.is_empty() {
            pages.push(std::mem::take(cur_page));
        }
        let page_num = pages.len() + 1;
        if page_num > 1 {
            let hdr = format!("{hdr_prefix} / {page_num}");
            let hdr_x = (540.0 - (hdr.chars().count() as f32 * CHAR_W)).max(MARGIN_X);
            let _ = writeln!(
                cur_page,
                "BT /F1 12 Tf 1 0 0 1 {hdr_x:.1} 748.0 Tm ({}) Tj ET",
                pdf_escape(&hdr)
            );
        }
        *y = TOP_Y;
    };

    let draw_line = |cur_page: &mut String, x: f32, y_pos: f32, bold: bool, text: &str| {
        let font = if bold { "/F2" } else { "/F1" };
        let _ = writeln!(
            cur_page,
            "BT {font} 12 Tf 1 0 0 1 {x:.1} {y_pos:.1} Tm ({}) Tj ET",
            pdf_escape(text)
        );
    };

    // Page 1 header & title block
    draw_line(&mut cur_page, MARGIN_X, y, false, book_author);
    let wc_str = format!("about {words} words");
    let wc_x = (540.0 - (wc_str.chars().count() as f32 * CHAR_W)).max(MARGIN_X);
    draw_line(&mut cur_page, wc_x, y, false, &wc_str);
    y -= LEADING * 6.0;

    let title_x = (306.0 - (book_title.chars().count() as f32 * CHAR_W * 0.5)).max(MARGIN_X);
    draw_line(&mut cur_page, title_x, y, true, book_title);
    y -= LEADING;
    let byline = format!("by {book_author}");
    let by_x = (306.0 - (byline.chars().count() as f32 * CHAR_W * 0.5)).max(MARGIN_X);
    draw_line(&mut cur_page, by_x, y, false, &byline);
    y -= LEADING * 2.0;

    let mut first_chapter = true;
    for block in parse_blocks(markdown) {
        match block {
            Block::Chapter(h) => {
                if !first_chapter {
                    start_page(&mut pages, &mut cur_page, &mut y);
                    y -= LEADING * 3.0;
                }
                first_chapter = false;
                let clean = strip_inline_md(&h);
                if y < BOTTOM_Y + LEADING * 2.0 {
                    start_page(&mut pages, &mut cur_page, &mut y);
                }
                let x = (306.0 - (clean.chars().count() as f32 * CHAR_W * 0.5)).max(MARGIN_X);
                draw_line(&mut cur_page, x, y, true, &clean);
                y -= LEADING * 2.0;
            }
            Block::Subheading(h) => {
                let clean = strip_inline_md(&h);
                if y < BOTTOM_Y + LEADING {
                    start_page(&mut pages, &mut cur_page, &mut y);
                }
                draw_line(&mut cur_page, MARGIN_X, y, true, &clean);
                y -= LEADING;
            }
            Block::SceneBreak => {
                if y < BOTTOM_Y {
                    start_page(&mut pages, &mut cur_page, &mut y);
                }
                draw_line(&mut cur_page, 302.4, y, false, "#");
                y -= LEADING;
            }
            Block::Quote(q) => {
                let clean = strip_inline_md(&q);
                for (_, line) in wrap_words(&clean, MAX_COLS.saturating_sub(10), 0) {
                    if y < BOTTOM_Y {
                        start_page(&mut pages, &mut cur_page, &mut y);
                    }
                    draw_line(&mut cur_page, MARGIN_X + 36.0, y, false, &line);
                    y -= LEADING;
                }
            }
            Block::Code(c) => {
                for raw in c.lines() {
                    if y < BOTTOM_Y {
                        start_page(&mut pages, &mut cur_page, &mut y);
                    }
                    let clipped: String = raw.chars().take(MAX_COLS - 5).collect();
                    draw_line(&mut cur_page, MARGIN_X + 36.0, y, false, &clipped);
                    y -= LEADING * 0.6;
                }
                y -= LEADING * 0.4;
            }
            Block::Paragraph(p) => {
                let clean = strip_inline_md(&p);
                for (indent, line) in wrap_words(&clean, MAX_COLS, 5) {
                    if y < BOTTOM_Y {
                        start_page(&mut pages, &mut cur_page, &mut y);
                    }
                    let x = MARGIN_X + (indent as f32 * CHAR_W);
                    draw_line(&mut cur_page, x, y, false, &line);
                    y -= LEADING;
                }
            }
        }
    }

    if y < BOTTOM_Y {
        start_page(&mut pages, &mut cur_page, &mut y);
    }
    draw_line(&mut cur_page, 295.2, y, false, "###");
    pages.push(cur_page);

    // Assemble PDF objects:
    // 1: Catalog, 2: Pages, 3: Font F1 (Courier), 4: Font F2 (Courier-Bold),
    // then for each page i: (5 + 2*i) = Page obj, (6 + 2*i) = Content stream obj.
    let mut pdf = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets: Vec<usize> = vec![0]; // 1-based object table

    let mut push_obj = |body: &[u8]| {
        offsets.push(pdf.len());
        let id = offsets.len() - 1;
        let header = format!("{id} 0 obj\n");
        pdf.extend_from_slice(header.as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    };

    push_obj(b"<< /Type /Catalog /Pages 2 0 R >>");

    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 5 + i * 2))
        .collect();
    let pages_obj = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.join(" "),
        pages.len()
    );
    push_obj(pages_obj.as_bytes());
    push_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>");
    push_obj(
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier-Bold /Encoding /WinAnsiEncoding >>",
    );

    for (i, stream) in pages.iter().enumerate() {
        let content_id = 6 + i * 2;
        let page_obj = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_id} 0 R >>"
        );
        push_obj(page_obj.as_bytes());
        let stream_bytes = stream.as_bytes();
        let mut content = format!("<< /Length {} >>\nstream\n", stream_bytes.len()).into_bytes();
        content.extend_from_slice(stream_bytes);
        content.extend_from_slice(b"endstream");
        push_obj(&content);
    }

    let xref_pos = pdf.len();
    let mut xref = format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len());
    for &off in offsets.iter().skip(1) {
        let _ = writeln!(xref, "{off:010} 00000 n ");
    }
    let _ = write!(
        xref,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
        offsets.len()
    );
    pdf.extend_from_slice(xref.as_bytes());
    pdf
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# Chapter One\n\nMarta opened the *ledger* and checked the **ink**.\n\n***\n\n> \"Never sign in green,\" Tomas said.\n\n# Chapter Two\n\nThe lamp flickered.\n";

    #[test]
    fn shunn_rtf_has_header_margins_and_end_mark() {
        let rtf = to_shunn_rtf("The Lighthouse Ledger", "Sandra Schipal", SAMPLE);
        assert!(rtf.starts_with("{\\rtf1"));
        assert!(rtf.contains("Courier New"));
        assert!(rtf.contains("SCHIPAL / THE LIGHTHOUSE LEDGER"));
        assert!(rtf.contains("\\titlepg"));
        assert!(rtf.contains("{\\i ledger}"));
        assert!(rtf.contains("{\\b ink}"));
        assert!(rtf.contains("###\\par"));
    }

    #[test]
    fn shunn_html_sets_running_header() {
        let html = to_shunn_html("The Lighthouse Ledger", "Sandra Schipal", SAMPLE);
        assert!(html.contains("SCHIPAL / THE LIGHTHOUSE LEDGER"));
        assert!(html.contains("<p class=\"break\">###</p>"));
    }

    #[test]
    fn epub_has_uncompressed_mimetype_first_and_valid_entries() {
        let bytes = to_epub("The Lighthouse Ledger", "Sandra Schipal", SAMPLE);
        assert_eq!(&bytes[0..4], b"PK\x03\x04");
        // Entry 0 name starts at offset 30, length 8 ("mimetype"), method 0 at bytes 8..10
        assert_eq!(&bytes[8..10], &[0, 0]);
        assert_eq!(&bytes[30..38], b"mimetype");
        assert_eq!(&bytes[38..58], b"application/epub+zip");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("META-INF/container.xml"));
        assert!(text.contains("OEBPS/content.opf"));
        assert!(text.contains("OEBPS/nav.xhtml"));
        assert!(text.contains("OEBPS/ch01.xhtml"));
        assert!(text.contains("OEBPS/ch02.xhtml"));
        assert!(text.contains("<em>ledger</em>"));
    }

    #[test]
    fn pdf_has_valid_header_pages_and_eof() {
        let bytes = to_pdf("The Lighthouse Ledger", "Sandra Schipal", SAMPLE);
        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("/Type /Catalog"));
        assert!(text.contains("/BaseFont /Courier"));
        assert!(text.contains("SCHIPAL / THE LIGHTHOUSE LEDGER / 2"));
        assert!(text.contains("(###) Tj"));
        assert!(text.ends_with("%%EOF\n"));
    }
}
