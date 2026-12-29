//! What a reader sees in the PDF: the drawn lines are read back from the file.

use crate::export::to_pdf;

/// Letters that only the second pair of fonts has, by the name the file gives them.
const NAMED: &[(&str, char)] = &[
    ("rcaron", '\u{159}'),
    ("Rcaron", '\u{158}'),
    ("Lslash", '\u{141}'),
    ("lslash", '\u{142}'),
    ("ohungarumlaut", '\u{151}'),
    ("zacute", '\u{17a}'),
    ("minus", '\u{2212}'),
];

/// Windows-1252, as far as these tests need it.
fn win_ansi(b: u8) -> char {
    match b {
        0x80 => '\u{20ac}',
        0x85 => '\u{2026}',
        0x92 => '\u{2019}',
        0x93 => '\u{201c}',
        0x94 => '\u{201d}',
        0x97 => '\u{2014}',
        0x9a => '\u{161}',
        b => char::from(b),
    }
}

/// Every drawn line: where it starts, in points, and its text.
fn lines(pdf: &[u8]) -> Vec<(f32, String)> {
    let file: String = pdf.iter().map(|b| char::from(*b)).collect();
    let names: Vec<&str> = file
        .split_once("/Differences [33 ")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(list, _)| list.split_whitespace().collect())
        .unwrap_or_default();
    let named = |code: u8| {
        let name = names[usize::from(code) - 33].trim_start_matches('/');
        let found = NAMED.iter().find(|(n, _)| *n == name);
        found.map_or('\u{fffd}', |(_, c)| *c)
    };
    let mut out = Vec::new();
    for line in file.lines().filter(|l| l.starts_with("BT /F")) {
        let (_, place) = line.split_once("Tf 1 0 0 1 ").unwrap();
        let x: f32 = place.split(' ').next().unwrap().parse().unwrap();
        let mut font = line.as_bytes()[5];
        let mut text = String::new();
        let mut rest = line.chars().peekable();
        while let Some(c) = rest.next() {
            if c == '/' && rest.next_if_eq(&'F').is_some() {
                font = rest.next().unwrap() as u8;
            }
            if c != '(' {
                continue;
            }
            loop {
                let byte = match rest.next().unwrap() {
                    ')' => break,
                    '\\' if rest.peek().unwrap().is_ascii_digit() => {
                        let octal: String = rest.by_ref().take(3).collect();
                        u8::from_str_radix(&octal, 8).unwrap()
                    }
                    '\\' => rest.next().unwrap() as u8,
                    c => c as u8,
                };
                text.push(if font >= b'3' {
                    named(byte)
                } else {
                    win_ansi(byte)
                });
            }
        }
        out.push((x, text));
    }
    out
}

fn texts(pdf: &[u8]) -> Vec<String> {
    lines(pdf).into_iter().map(|(_, t)| t).collect()
}

#[test]
fn names_and_signs_keep_their_letters() {
    let text =
        "# Lod\u{17a}\n\nTom\u{e1}\u{161} paid \u{20ac}4 \u{2014} \u{201c}yes\u{201d}\u{2026}\n\n\
                \u{141}ukasz isn\u{2019}t (very) t\u{151}ke, \u{2212}5\\6?\n\n# Two\n\nEnd.\n";
    let got = texts(&to_pdf("The Night Tram", "Jana Dvo\u{159}\u{e1}k", text));
    for want in [
        "Jana Dvo\u{159}\u{e1}k",
        "by Jana Dvo\u{159}\u{e1}k",
        "DVO\u{158}\u{c1}K / THE NIGHT TRAM / 2",
        "Lod\u{17a}",
        "Tom\u{e1}\u{161} paid \u{20ac}4 \u{2014} \u{201c}yes\u{201d}\u{2026}",
        "\u{141}ukasz isn\u{2019}t (very) t\u{151}ke, \u{2212}5\\6?",
    ] {
        assert!(got.iter().any(|l| l == want), "{want} is not in {got:#?}");
    }
}

#[test]
fn marks_go_and_the_text_stays() {
    for (markdown, want) in [
        ("She read _slowly_.", "She read slowly."),
        ("Stops: 5 * 3, or 2*3 = 6.", "Stops: 5 * 3, or 2*3 = 6."),
        ("The file snake_case_name.", "The file snake_case_name."),
        ("This is ***very*** odd.", "This is very odd."),
        (
            "**bold with *nested* words** too",
            "bold with nested words too",
        ),
        ("__strong__ and `a * b_c`", "strong and a * b_c"),
        ("An *open mark", "An *open mark"),
    ] {
        let got = texts(&to_pdf("T", "A", &format!("# One\n\n{markdown}\n")));
        assert!(got.iter().any(|l| l == want), "{want} is not in {got:#?}");
    }
}

#[test]
fn no_line_leaves_the_page_and_none_is_cut() {
    let url = format!("https://example.org/{}", "a-long/path/".repeat(12));
    let title = "A Title That Goes On and On Until It Is Wider Than a Page of Courier Can Be";
    let code = format!("let x = {};", "1 + ".repeat(40));
    let text =
        format!("# {title}\n\n## {title}\n\nSee {url} there.\n\n> {url}\n\n```\n    {code}\n```\n");
    let pdf = to_pdf(title, &"Longname ".repeat(12), &text);
    for (x, line) in lines(&pdf) {
        let end = x + 7.2 * line.chars().count() as f32;
        assert!(x >= 71.9 && end <= 540.1, "{x} to {end}: {line}");
    }
    let squeeze = |s: &str| s.split_whitespace().collect::<String>();
    let all = squeeze(&texts(&pdf).concat());
    assert_eq!(all.matches(&squeeze(&url)).count(), 2, "{all}");
    assert_eq!(all.matches(&squeeze(title)).count(), 3, "{all}");
    assert!(all.contains(&squeeze(&code)), "{all}");
}
