//! Fourteen famous short stories, and famous first and last lines of novels, built into the program.
//!
//! They are here to compare with, not to imitate: all of them are about a hundred years old. Every
//! author and translator died before 1947 and every text appeared before 1931, so the texts are
//! in the public domain in the EU and in the United States. `classics/README.md` has the sources.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Story {
    pub slug: &'static str,
    pub title: &'static str,
    pub author: &'static str,
    pub translator: Option<&'static str>,
    pub year: u16,
    #[serde(skip)]
    pub text: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Opening,
    Ending,
}

/// The first or last lines of a famous book, word for word.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Passage {
    pub place: Place,
    pub author: String,
    pub work: String,
    pub year: u16,
    pub text: String,
}

macro_rules! story {
    ($slug:literal, $title:literal, $author:literal, $translator:expr, $year:literal) => {
        Story {
            slug: $slug,
            title: $title,
            author: $author,
            translator: $translator,
            year: $year,
            text: include_str!(concat!("../classics/", $slug, ".txt")),
        }
    };
}

pub const STORIES: [Story; 14] = [
    story!(
        "poe-tell-tale-heart",
        "The Tell-Tale Heart",
        "Edgar Allan Poe",
        None,
        1843
    ),
    story!(
        "bierce-owl-creek",
        "An Occurrence at Owl Creek Bridge",
        "Ambrose Bierce",
        None,
        1890
    ),
    story!(
        "doyle-red-headed-league",
        "The Red-Headed League",
        "Arthur Conan Doyle",
        None,
        1891
    ),
    story!(
        "gilman-yellow-wallpaper",
        "The Yellow Wallpaper",
        "Charlotte Perkins Gilman",
        None,
        1892
    ),
    story!(
        "chopin-silk-stockings",
        "A Pair of Silk Stockings",
        "Kate Chopin",
        None,
        1897
    ),
    story!(
        "chekhov-lady-with-the-dog",
        "The Lady with the Dog",
        "Anton Chekhov",
        Some("Constance Garnett"),
        1899
    ),
    story!(
        "jacobs-monkeys-paw",
        "The Monkey's Paw",
        "W. W. Jacobs",
        None,
        1902
    ),
    story!(
        "james-oh-whistle",
        "Oh, Whistle, and I'll Come to You, My Lad",
        "M. R. James",
        None,
        1904
    ),
    story!(
        "henry-gift-of-the-magi",
        "The Gift of the Magi",
        "O. Henry",
        None,
        1905
    ),
    story!(
        "london-to-build-a-fire",
        "To Build a Fire",
        "Jack London",
        None,
        1908
    ),
    story!("saki-sredni-vashtar", "Sredni Vashtar", "Saki", None, 1910),
    story!("joyce-araby", "Araby", "James Joyce", None, 1914),
    story!(
        "mansfield-garden-party",
        "The Garden Party",
        "Katherine Mansfield",
        None,
        1922
    ),
    story!(
        "lovecraft-colour-out-of-space",
        "The Colour Out of Space",
        "H. P. Lovecraft",
        None,
        1927
    ),
];

pub fn story(slug: &str) -> Option<&'static Story> {
    STORIES.iter().find(|s| s.slug == slug)
}

/// Famous openings and endings, oldest first within each kind.
pub fn passages() -> Vec<Passage> {
    // The file is part of the program and a test reads it, so there is nothing to report here.
    serde_json::from_str(include_str!("../classics/passages.json")).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stories_are_whole_and_clean() {
        for s in &STORIES {
            let words = s.text.split_whitespace().count();
            assert!((1_500..13_000).contains(&words), "{}: {words}", s.slug);
            assert!(s.year < 1931);
            for trace in ["Gutenberg", "***", "[Illustration", "\r", "_"] {
                assert!(!s.text.contains(trace), "{}: {trace:?}", s.slug);
            }
            assert_eq!(story(s.slug), Some(s));
        }
        let ends = |slug, end| story(slug).is_some_and(|s| s.text.trim_end().ends_with(end));
        assert!(ends("henry-gift-of-the-magi", "They are the magi."));
        assert!(ends("joyce-araby", "burned with anguish and anger."));
    }

    #[test]
    fn the_famous_lines_are_word_for_word() {
        let all = passages();
        let count = |p| all.iter().filter(|x| x.place == p).count();
        assert_eq!((count(Place::Opening), count(Place::Ending)), (12, 11));
        let has = |p, start: &str| {
            all.iter()
                .any(|x| x.place == p && x.text.starts_with(start))
        };
        assert!(has(Place::Opening, "Call me Ishmael."));
        assert!(has(
            Place::Opening,
            "It was the best of times, it was the worst of times,"
        ));
        assert!(has(
            Place::Ending,
            "\u{201c}It is a far, far better thing that I do, than I have ever done; it is a far, \
             far better rest that I go to than I have ever known.\u{201d}"
        ));
        assert!(all.iter().all(|x| x.year < 1931 && !x.text.contains('_')));
    }
}
