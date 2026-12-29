//! Text for the PDF: Markdown marks taken out, lines broken, letters put into the two encodings of
//! Courier that the file declares. Courier comes with every PDF reader, so no font is embedded.

use std::fmt::Write as _;

/// Letters of Courier that Windows-1252 lacks, by their PostScript names. They get the codes from
/// `FIRST` on in a second pair of fonts.
const EXTRA: &[(char, &str)] = &[
    ('\u{102}', "Abreve"),
    ('\u{103}', "abreve"),
    ('\u{100}', "Amacron"),
    ('\u{101}', "amacron"),
    ('\u{104}', "Aogonek"),
    ('\u{105}', "aogonek"),
    ('\u{106}', "Cacute"),
    ('\u{107}', "cacute"),
    ('\u{10c}', "Ccaron"),
    ('\u{10d}', "ccaron"),
    ('\u{10e}', "Dcaron"),
    ('\u{10f}', "dcaron"),
    ('\u{110}', "Dcroat"),
    ('\u{111}', "dcroat"),
    ('\u{11a}', "Ecaron"),
    ('\u{11b}', "ecaron"),
    ('\u{116}', "Edotaccent"),
    ('\u{117}', "edotaccent"),
    ('\u{112}', "Emacron"),
    ('\u{113}', "emacron"),
    ('\u{118}', "Eogonek"),
    ('\u{119}', "eogonek"),
    ('\u{11e}', "Gbreve"),
    ('\u{11f}', "gbreve"),
    ('\u{122}', "Gcommaaccent"),
    ('\u{123}', "gcommaaccent"),
    ('\u{130}', "Idotaccent"),
    ('\u{131}', "dotlessi"),
    ('\u{12a}', "Imacron"),
    ('\u{12b}', "imacron"),
    ('\u{12e}', "Iogonek"),
    ('\u{12f}', "iogonek"),
    ('\u{136}', "Kcommaaccent"),
    ('\u{137}', "kcommaaccent"),
    ('\u{139}', "Lacute"),
    ('\u{13a}', "lacute"),
    ('\u{13d}', "Lcaron"),
    ('\u{13e}', "lcaron"),
    ('\u{13b}', "Lcommaaccent"),
    ('\u{13c}', "lcommaaccent"),
    ('\u{141}', "Lslash"),
    ('\u{142}', "lslash"),
    ('\u{143}', "Nacute"),
    ('\u{144}', "nacute"),
    ('\u{147}', "Ncaron"),
    ('\u{148}', "ncaron"),
    ('\u{145}', "Ncommaaccent"),
    ('\u{146}', "ncommaaccent"),
    ('\u{150}', "Ohungarumlaut"),
    ('\u{151}', "ohungarumlaut"),
    ('\u{14c}', "Omacron"),
    ('\u{14d}', "omacron"),
    ('\u{154}', "Racute"),
    ('\u{155}', "racute"),
    ('\u{158}', "Rcaron"),
    ('\u{159}', "rcaron"),
    ('\u{156}', "Rcommaaccent"),
    ('\u{157}', "rcommaaccent"),
    ('\u{15a}', "Sacute"),
    ('\u{15b}', "sacute"),
    ('\u{15e}', "Scedilla"),
    ('\u{15f}', "scedilla"),
    ('\u{218}', "Scommaaccent"),
    ('\u{219}', "scommaaccent"),
    ('\u{164}', "Tcaron"),
    ('\u{165}', "tcaron"),
    ('\u{162}', "Tcommaaccent"),
    ('\u{163}', "tcommaaccent"),
    ('\u{170}', "Uhungarumlaut"),
    ('\u{171}', "uhungarumlaut"),
    ('\u{16a}', "Umacron"),
    ('\u{16b}', "umacron"),
    ('\u{172}', "Uogonek"),
    ('\u{173}', "uogonek"),
    ('\u{16e}', "Uring"),
    ('\u{16f}', "uring"),
    ('\u{179}', "Zacute"),
    ('\u{17a}', "zacute"),
    ('\u{17b}', "Zdotaccent"),
    ('\u{17c}', "zdotaccent"),
    ('\u{2260}', "notequal"),
    ('\u{2264}', "lessequal"),
    ('\u{2265}', "greaterequal"),
    ('\u{2212}', "minus"),
    ('\u{2202}', "partialdiff"),
    ('\u{2206}', "Delta"),
    ('\u{221a}', "radical"),
    ('\u{2211}', "summation"),
    ('\u{25ca}', "lozenge"),
];
const FIRST: u8 = 33;

/// The part of Windows-1252 that is not Latin-1.
const WIN_ANSI: &[(char, u8)] = &[
    ('\u{20ac}', 0x80),
    ('\u{201a}', 0x82),
    ('\u{192}', 0x83),
    ('\u{201e}', 0x84),
    ('\u{2026}', 0x85),
    ('\u{2020}', 0x86),
    ('\u{2021}', 0x87),
    ('\u{2c6}', 0x88),
    ('\u{2030}', 0x89),
    ('\u{160}', 0x8a),
    ('\u{2039}', 0x8b),
    ('\u{152}', 0x8c),
    ('\u{17d}', 0x8e),
    ('\u{2018}', 0x91),
    ('\u{2019}', 0x92),
    ('\u{201c}', 0x93),
    ('\u{201d}', 0x94),
    ('\u{2022}', 0x95),
    ('\u{2013}', 0x96),
    ('\u{2014}', 0x97),
    ('\u{2dc}', 0x98),
    ('\u{2122}', 0x99),
    ('\u{161}', 0x9a),
    ('\u{203a}', 0x9b),
    ('\u{153}', 0x9c),
    ('\u{17e}', 0x9e),
    ('\u{178}', 0x9f),
];

/// Whether a letter needs the second pair of fonts, and its code there or in the first.
fn code(c: char) -> Option<(bool, u8)> {
    if matches!(c, ' '..='~' | '\u{a0}'..='\u{ff}') {
        return u8::try_from(u32::from(c)).ok().map(|b| (false, b));
    }
    if let Some((_, b)) = WIN_ANSI.iter().find(|(w, _)| *w == c) {
        return Some((false, *b));
    }
    (FIRST..)
        .zip(EXTRA)
        .find(|(_, (e, _))| *e == c)
        .map(|(b, _)| (true, b))
}

/// The two pairs of fonts, F1 to F4: regular, bold, and both again with the letters in `EXTRA`.
pub(crate) fn fonts() -> [String; 4] {
    let names: Vec<String> = EXTRA.iter().map(|(_, name)| format!("/{name}")).collect();
    let extra = format!(
        "<< /Type /Encoding /Differences [{FIRST} {}] >>",
        names.join(" ")
    );
    let font = |name: &str, encoding: &str| {
        format!("<< /Type /Font /Subtype /Type1 /BaseFont /{name} /Encoding {encoding} >>")
    };
    [
        font("Courier", "/WinAnsiEncoding"),
        font("Courier-Bold", "/WinAnsiEncoding"),
        font("Courier", &extra),
        font("Courier-Bold", &extra),
    ]
}

/// The letters that Courier does not have, each once.
pub(crate) fn missing(text: &str) -> Vec<char> {
    let mut out = Vec::new();
    for c in tidy(text).chars() {
        if !c.is_control() && code(c).is_none() && !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// Invisible characters go, tabs become spaces, rare hyphens the common one.
pub(crate) fn tidy(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\t' => out.push_str("    "),
            '\u{ad}' | '\u{200b}'..='\u{200d}' | '\u{2060}' | '\u{feff}' => {}
            '\u{2010}' | '\u{2011}' => out.push('-'),
            '\u{2015}' => out.push('\u{2014}'),
            c => out.push(c),
        }
    }
    out
}

/// One line of 12 point text at `x`, `y`, as drawing commands.
pub(crate) fn draw(x: f32, y: f32, bold: bool, text: &str) -> String {
    let mut out = String::from("BT ");
    let mut open = None;
    for c in text.chars() {
        let (extra, byte) = code(c).unwrap_or((false, b'?'));
        if open != Some(extra) {
            if open.is_some() {
                out.push_str(") Tj ");
            }
            let font = 1 + u8::from(bold) + 2 * u8::from(extra);
            let _ = write!(out, "/F{font} 12 Tf ");
            if open.is_none() {
                let _ = write!(out, "1 0 0 1 {x:.1} {y:.1} Tm ");
            }
            out.push('(');
            open = Some(extra);
        }
        match byte {
            b'\\' | b'(' | b')' => {
                out.push('\\');
                out.push(char::from(byte));
            }
            b' '..=b'~' => out.push(char::from(byte)),
            _ => {
                let _ = write!(out, "\\{byte:03o}");
            }
        }
    }
    out.push_str(if open.is_some() { ") Tj ET\n" } else { "ET\n" });
    out
}

/// Where the text after an opening mark ends, or None when the mark is only a character.
fn closing(body: &str, mark: &str, before: char) -> Option<usize> {
    let sign = mark.chars().next()?;
    let word = |c: char| sign == '_' && c.is_alphanumeric();
    if body.starts_with(char::is_whitespace)
        || body.starts_with(sign)
        || before == sign
        || word(before)
    {
        return None;
    }
    body.match_indices(mark).map(|(i, _)| i).find(|i| {
        let last = body[..*i].chars().next_back();
        let next = body[i + mark.len()..].chars().next();
        last.is_some_and(|c| !c.is_whitespace() && c != sign)
            && !next.is_some_and(|c| c == sign || word(c))
    })
}

/// The text without its Markdown marks. A lone `*` or `_` is text and stays.
pub(crate) fn plain(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len());
    let mut rest = markdown;
    let mut before = ' ';
    while let Some(c) = rest.chars().next() {
        let hit = ["***", "**", "__", "*", "_", "`"].iter().find_map(|mark| {
            let body = rest.strip_prefix(mark)?;
            let end = closing(body, mark, before)?;
            Some((*mark, &body[..end], &body[end + mark.len()..]))
        });
        if let Some((mark, inner, after)) = hit {
            if mark == "`" {
                out.push_str(inner);
            } else {
                out.push_str(&plain(inner));
            }
            before = inner.chars().next_back().unwrap_or(' ');
            rest = after;
        } else {
            out.push(c);
            before = c;
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// Breaks text into lines of at most `cols` letters, the first one indented. A word that is
/// longer than a line is cut into pieces.
pub(crate) fn wrap(text: &str, cols: usize, first_indent: usize) -> Vec<(usize, String)> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut indent = first_indent;
    for word in text.split_whitespace() {
        let long = word.chars().count();
        if !line.is_empty() {
            if indent + line.chars().count() + 1 + long <= cols {
                line.push(' ');
                line.push_str(word);
                continue;
            }
            lines.push((indent, std::mem::take(&mut line)));
            indent = 0;
        }
        for c in word.chars() {
            if indent + line.chars().count() >= cols {
                lines.push((indent, std::mem::take(&mut line)));
                indent = 0;
            }
            line.push(c);
        }
    }
    if !line.is_empty() {
        lines.push((indent, line));
    }
    lines
}
