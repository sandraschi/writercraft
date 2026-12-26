//! Scene cards, tropes and beat sheets.
//!
//! A beat sheet is a plan to argue with. Each beat says what the scene has to do for the
//! story and leaves the events to the writer. The one exception is the satirical sheet.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SceneCard {
    pub scene_id: String,
    pub act_number: u32,
    pub title: String,
    pub pov_character: String,
    pub dramatic_goal: String,
    pub conflict_obstacle: String,
    pub outcome_disaster: String,
    /// How things stand for the character at the end: -1.0 is ruin, +1.0 is triumph.
    pub emotional_valence: f64,
    pub associated_tropes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Trope {
    pub name: String,
    /// "Universal", "Romance", "Sci-Fi", "Thriller", "Action" or "Prestige".
    pub category: String,
    /// What it promises the reader, and where it tends to go wrong.
    pub description: String,
    /// Which way the character's fortune usually moves, from -1.0 to +1.0.
    pub typical_valence_shift: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BeatSheet {
    pub genre: String,
    pub logline: String,
    pub beats: Vec<SceneCard>,
}

/// One row of a beat sheet: act, title, wants, but, so, fortune, tropes.
type Beat = (
    u32,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    f64,
    &'static [&'static str],
);

const ROMANCE: &[Beat] = &[
    (
        1,
        "The life that works",
        "Keep things as they are, alone and in order",
        "One habit or empty chair shows what the order is for",
        "Somebody arrives who notices",
        -0.2,
        &["Enemies to Lovers"],
    ),
    (
        1,
        "A reason to stay in the room",
        "Get through this with good manners and leave",
        "Work, family or weather binds the two together, with a date on it",
        "They agree on rules, and the rules say what each is afraid of",
        0.1,
        &["Fake Relationship", "Forced Proximity"],
    ),
    (
        2,
        "Seen at work",
        "Prove that the first impression was right",
        "The other one is good at something, and kind when nobody is looking",
        "A rule is broken by accident, and neither mentions it",
        0.4,
        &["Forced Proximity"],
    ),
    (
        2,
        "The good day",
        "Have this without giving it a name",
        "It is too good to stay unnamed",
        "They cross the line; now each has something to lose",
        0.8,
        &["Enemies to Lovers"],
    ),
    (
        2,
        "The old fear is right",
        "Hold on to the other without telling the last secret",
        "The secret comes out, and it is true",
        "Each does the thing the other always feared; they part",
        -0.9,
        &["Dark Night of the Soul"],
    ),
    (
        3,
        "Paying for it",
        "Ask for forgiveness with no claim to it",
        "It costs the very thing guarded in the first scene",
        "They choose each other knowing the worst",
        0.95,
        &["Grand Gesture"],
    ),
];

const THRILLER: &[Beat] = &[
    (
        1,
        "An ordinary job goes wrong",
        "Finish the shift",
        "Something small does not fit, and only this person would see it",
        "Looking closer makes an enemy who now knows their name",
        -0.5,
        &["Call to Adventure", "The Ticking Clock"],
    ),
    (
        1,
        "No way back",
        "Hand the problem to the people whose job it is",
        "They cannot or will not take it",
        "Home, work or good name is gone by the end of the day",
        -0.6,
        &["Point of No Return"],
    ),
    (
        2,
        "The wrong answer",
        "Follow the best lead there is",
        "It fits everything except one fact, and the fact gets explained away",
        "Someone trusted pays for the mistake",
        -0.3,
        &["Red Herring"],
    ),
    (
        2,
        "The enemy's reasons",
        "Bring the truth into the open",
        "The opponent has a case, and makes it well",
        "Caught, with the deadline now in hours",
        -0.95,
        &["Dark Night of the Soul", "The Ticking Clock"],
    ),
    (
        3,
        "The skill from page one",
        "Stop it with what is in the room",
        "Winning means giving up safety, or being believed",
        "It stops; count what it cost and who will never know",
        0.85,
        &["Point of No Return"],
    ),
];

const ACTION: &[Beat] = &[
    (
        1,
        "What peace looks like",
        "Keep a promise to a neighbour",
        "Somebody from the old life comes up the drive",
        "The promise is broken before supper",
        -0.6,
        &[
            "The Retired Assassin (\"One Last Job\")",
            "Call to Adventure",
        ],
    ),
    (
        1,
        "Finding the thread",
        "Learn who and where",
        "The only witness has good reason to keep quiet",
        "A name, got by a trick that will have consequences",
        0.3,
        &["Red Herring"],
    ),
    (
        2,
        "Behind their lines",
        "Get in, take it, get out",
        "The plan depends on one thing that turns out different",
        "In too deep to leave, and the employer has lied",
        -0.4,
        &["The Rogue CIA Handler"],
    ),
    (
        2,
        "Beaten",
        "Finish it by force, as always",
        "Age, injury or a hostage: force is no use here",
        "Everything lost except one ally and one idea",
        -0.8,
        &["Dark Night of the Soul", "The Ticking Clock"],
    ),
    (
        3,
        "The other way",
        "Win without becoming what they were",
        "The opponent offers exactly the old life back",
        "It ends; the fence at home still needs mending",
        0.9,
        &["Point of No Return"],
    ),
];

const SCIFI: &[Beat] = &[
    (
        1,
        "One thing is different",
        "Do an ordinary day's work in a changed world",
        "The new thing does what it was built for, with a side effect",
        "The side effect has a pattern",
        -0.3,
        &["Call to Adventure", "Ghost in the Machine"],
    ),
    (
        1,
        "Telling them",
        "Get someone with authority to look",
        "The new thing is making life better for nearly everyone",
        "Heard politely, and moved to other duties",
        -0.7,
        &["The Cassandra Truth"],
    ),
    (
        2,
        "How it really works",
        "Understand it before stopping it",
        "The explanation makes sense, and is worse than malice",
        "It is needed now; switching it off would hurt people",
        -0.85,
        &["Technological Singularity", "Point of No Return"],
    ),
    (
        3,
        "Whose choice",
        "Decide, with half the facts and no time",
        "Both answers are defensible, and one of them is permanent",
        "The choice is made; the world is different again and has to be lived in",
        0.6,
        &["Dark Night of the Soul"],
    ),
];

/// Every bad habit at once, on purpose.
const FRANKENSTEIN: &[Beat] = &[
    (
        1,
        "The Grumpy Glare at the Train Station",
        "Pick up the alien artefact and speak to no one",
        "A cheerful billionaire is standing on the hem of the trenchcoat",
        "They trade insults until the briefcase begins to beep",
        -0.2,
        &[
            "The Retired Assassin (\"One Last Job\")",
            "Enemies to Lovers",
        ],
    ),
    (
        1,
        "Enhance the Alien Nanites!",
        "Make twelve pixels bigger",
        "Two people, one keyboard, both typing",
        "Reflected in a puddle: the handler, who is the billionaire's ex-husband",
        0.2,
        &["Enhance That Image!", "The Rogue CIA Handler"],
    ),
    (
        2,
        "Only One Bed in the Safehouse",
        "Remain hostile through a blizzard",
        "The heating is broken, and the armchair is an antique",
        "By three in the morning the border is no longer patrolled",
        0.5,
        &["Only One Bed in the Safehouse", "Forced Proximity"],
    ),
    (
        2,
        "Damp Kitchen Sink Interlude",
        "Make a cup of tea",
        "Capitalism; also mortality",
        "Eight minutes of drizzle, seen through the steam",
        -0.4,
        &["The Damp Kitchen Sink Existentialism"],
    ),
    (
        2,
        "The Midpoint Betrayal and the Dental Chair",
        "Hand the artefact in at the neutral embassy",
        "The neutral embassy is a meatpacking plant",
        "Truth serum: 'I never loved the money!'",
        -0.7,
        &["Truth Serum / Torture Confession", "The Rogue CIA Handler"],
    ),
    (
        3,
        "Disarming the Warhead at 00:01",
        "Cut a wire, upside down, from a crane",
        "It is the same red as the other one",
        "Both cut; a kiss in slow motion; the fireball waits for them to finish",
        0.95,
        &["The Ticking Digital Bomb Clock", "Grand Gesture"],
    ),
    (
        3,
        "Ambiguous Mist on the Scottish Moor",
        "Walk into it",
        "Bakery or MI6? The film declines to say",
        "An unwashed cup. Weeping at Cannes",
        0.4,
        &["Unearned Ambiguity (Ellipsis Ending)"],
    ),
];

const TROPES: &[(&str, &str, &str, f64)] = &[
    ("Call to Adventure", "Universal", "Something breaks the routine and asks for an answer. The refusal is often more telling than the acceptance.", 0.1),
    ("Point of No Return", "Universal", "A decision that cannot be taken back. Make sure turning round was possible until now.", -0.3),
    ("Dark Night of the Soul", "Universal", "The plan has failed, and so has the belief behind it. If only the plan fails, it is a setback.", -0.9),
    ("Unreliable Narrator", "Universal", "The reader learns to doubt the one who tells it. Play fair: the clues have to be there on a second reading.", -0.2),
    ("Chekhov's Gun", "Universal", "What is shown early will matter later. Give it an innocent reason to be there the first time.", 0.0),
    ("Enemies to Lovers", "Romance", "They will change their minds about each other. Each needs a real reason for the dislike, and has to be partly wrong.", 0.5),
    ("Forced Proximity", "Romance", "They cannot leave, so they will have to be polite, and then honest. Weather works; a shared duty works longer.", 0.2),
    ("Fake Relationship", "Romance", "They will have to say true things as if they were false. It fails if nobody would believe the pretence.", 0.4),
    ("Grand Gesture", "Romance", "Someone will pay in public. It should cost what that person guards most; money seldom counts.", 0.9),
    ("Slow Burn", "Romance", "It will take a long time and be worth it. Something has to change in every scene, if only by a finger's width.", 0.3),
    ("Only One Bed in the Safehouse", "Romance", "The excuse not to talk is taken away. Ask what these two people in particular would do.", 0.4),
    ("Ghost in the Machine", "Sci-Fi", "The tool wants something. Decide what, and keep it small enough to understand.", -0.2),
    ("The Cassandra Truth", "Sci-Fi", "The one who knows will not be believed. The others need a decent reason; fools make it cheap.", -0.5),
    ("Technological Singularity", "Sci-Fi", "Change outruns understanding. A curve going straight up has no second act, so look for what holds it back.", -0.8),
    ("First Contact", "Sci-Fi", "Two kinds of mind will misread each other. The mistake is the story; perfect translation ends it.", 0.2),
    ("The Ticking Clock", "Thriller", "Time will run out. Let the reader know the hour, and then let somebody waste ten minutes.", -0.4),
    ("Red Herring", "Thriller", "A good answer that is wrong. It should reveal something true about somebody, or the reader has been cheated.", -0.2),
    ("The Rogue CIA Handler", "Thriller", "The order came from inside. By now everyone suspects the man in rimless glasses; suspect someone with a reason.", -0.7),
    ("Enhance That Image!", "Thriller", "Knowledge out of nothing. A person who remembers is better than a machine that invents pixels.", 0.3),
    ("Truth Serum / Torture Confession", "Thriller", "A secret is taken by force. Under pain people say whatever ends it, so let the information be wrong.", -0.6),
    ("The Retired Assassin (\"One Last Job\")", "Action", "A peaceful life will be spoilt. Show enough of the peace that we miss it.", -0.5),
    ("The Ticking Digital Bomb Clock", "Action", "It will stop at 00:01. Everyone knows, so put the danger somewhere else in the room.", -0.8),
    ("The Damp Kitchen Sink Existentialism", "Prestige", "Drizzle will stand in for grief. Try the scene in sunshine; if it still hurts, it was a scene.", -0.4),
    ("Unearned Ambiguity (Ellipsis Ending)", "Prestige", "The end will be left open. Open means that two answers are possible, and that the writer knows both.", 0.0),
];

fn cards(rows: &[Beat], prefix: &str, who: &str) -> Vec<SceneCard> {
    rows.iter()
        .enumerate()
        .map(
            |(i, &(act, title, wants, but, so, fortune, tropes))| SceneCard {
                scene_id: format!("{prefix}-{:02}", i + 1),
                act_number: act,
                title: title.into(),
                pov_character: who.into(),
                dramatic_goal: wants.into(),
                conflict_obstacle: but.into(),
                outcome_disaster: so.into(),
                emotional_valence: fortune,
                associated_tropes: tropes.iter().map(|t| t.to_string()).collect(),
            },
        )
        .collect()
}

pub struct NarrativeModel;

impl NarrativeModel {
    /// Two cards from the sample story, shown until a project has cards of its own.
    pub fn sample_scenes() -> Vec<SceneCard> {
        const ROWS: &[Beat] = &[
            (
                1,
                "The green ink",
                "Finish the night's entry in the lighthouse log",
                "Someone has added a line below her father's last one",
                "The line gives tomorrow's date and a ship that is not due",
                -0.4,
                &["Call to Adventure"],
            ),
            (
                1,
                "The harbour does not answer",
                "Warn the harbour master by radio",
                "Tomas says he has walked from there, and that there is no harbour",
                "She has to choose whom to believe before the ship comes in",
                -0.7,
                &["The Cassandra Truth", "The Ticking Clock"],
            ),
        ];
        cards(ROWS, "SCENE", "Marta")
    }

    pub fn trope_catalog() -> Vec<Trope> {
        TROPES
            .iter()
            .map(|&(name, category, description, shift)| Trope {
                name: name.into(),
                category: category.into(),
                description: description.into(),
                typical_valence_shift: shift,
            })
            .collect()
    }

    /// The plan for a genre. An unknown genre gets the science fiction sheet.
    pub fn generate_beat_sheet(genre: &str, title: &str, protagonist: &str) -> BeatSheet {
        let (rows, logline) = match genre.to_lowercase().as_str() {
            "romance" => (
                ROMANCE,
                format!("{title}: {protagonist} has a life that works, and meets the person who sees what is missing from it."),
            ),
            "thriller" => (
                THRILLER,
                format!("{title}: {protagonist} notices one thing that does not fit, and has little time to find out why."),
            ),
            "action" | "action-thriller" => (
                ACTION,
                format!("{title}: {protagonist} had given all this up."),
            ),
            "frankenstein" | "smorgasbord" | "satire" => (
                FRANKENSTEIN,
                format!("{title}: {protagonist}, a retired assassin, shares one bed with a cheerful billionaire while the briefcase beeps and it rains."),
            ),
            _ => (
                SCIFI,
                format!("{title}: something new works as promised, and {protagonist} is the first to see what else it does."),
            ),
        };
        BeatSheet {
            genre: genre.to_string(),
            logline,
            beats: cards(rows, "BEAT", protagonist),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_trope_on_a_card_is_in_the_catalogue() {
        let known: Vec<String> = NarrativeModel::trope_catalog()
            .into_iter()
            .map(|t| t.name)
            .collect();
        let mut scenes = NarrativeModel::sample_scenes();
        for genre in ["romance", "thriller", "action", "satire", "sci-fi"] {
            scenes.extend(NarrativeModel::generate_beat_sheet(genre, "T", "P").beats);
        }
        for scene in scenes {
            for trope in &scene.associated_tropes {
                assert!(known.contains(trope), "{}: {trope}", scene.title);
            }
        }
    }
}
