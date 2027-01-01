# Where the prose rules come from

Written on 2026-12-30 (updated 2026-12-31), after reading eight papers in full and trying every rule on human and model
stories. It says what each rule rests on, what was tried and dropped, and what none of this can do.

## What it cannot do

No count here shows who or what wrote a text. The papers agree on that much. Readers who accuse
someone of using a model do not go by features that separate the two (2606.12073), word lists do no
better than a coin at finding what experts call slop (2509.19163), and most proposed signs hold only
for some models and some kinds of text (2606.04177). So the program says "unlike these stories", with
the range, and stops there.

## What the papers gave

| Paper | What it found | What became of it here |
|---|---|---|
| [2604.03136](https://arxiv.org/abs/2604.03136) StoryScope | Story choices alone separate human from model stories (93% macro-F1). Models explain the theme (77 against 52%), show feeling through the body (81 against 38%) and hardly ever name it (8 against 29%), use smells (82 against 57%), have no second thread (79 against 57%) and end in acceptance (47 against 27%) | Findings "Feelings by body part" and "Explained ending"; the smell measure; the questions in the tab "Compare"; the drafting rules on comparisons, body parts and endings |
| [2612.41139](https://arxiv.org/abs/2612.41139) Deslopper | Slop is distance from a body of reference texts for the genre, not a property of a sentence. Openings vary less in 41 of 43 comparisons | Comparing with the classics, with one story, or with a text of your own; the two measures of openings |
| [2605.27878](https://arxiv.org/abs/2605.27878) Narrative Flattening | Training evens out variation; conflict and surprise shrink; people cut where models build a bridge | The two measures of unevenness; the question about jumps in the tab "Compare" |
| [2606.17350](https://arxiv.org/abs/2606.17350) Do LLMs Always Tell The Same Stories | Model stories resemble each other far more than human ones. Asking for something different hardly helps | The drafting help asks for your own events, and a question asks what could only come from you |
| [2606.04177](https://arxiv.org/abs/2606.04177) Linguistic features | Only richness of vocabulary holds across models and topics, and it depends on length | Comparing in equal stretches of 500 words. The richness itself was dropped, see below |
| [2509.19163](https://arxiv.org/abs/2509.19163) Measuring AI Slop | Experts judge by relevance, density and tone and often disagree; a model cannot find the passages they mark | No model is asked to score a text |
| [2606.12073](https://arxiv.org/abs/2606.12073) That's AI Slop, You Bot | Accusations do not follow the features of the text | The wording of every message: a difference, not a verdict |
| [2612.40127](https://arxiv.org/abs/2612.40127) SlopBench | Fifty essays put through sixteen rounds of whole-essay critique and revision by a frontier model: Claude judges chose the revised draft 98 to 100% of the time and GPT judges 69 to 86%, while 273 blinded human readers chose it in 8.0% of comparisons | Advice works on one marked passage at a time, once; there is no whole-chapter rewrite loop and no model judge |

Two warnings about the evidence. StoryScope's stories, Deslopper's scientific papers and a novel are
different things. And a model of next year may have other habits.

## The trial

Marks per 1,000 words. "Outside" is how many of the nine measures lie outside the range of the
classics, on average.

| Texts | Words | Twelve older rules | Four new rules | Outside, of 9 |
|---|---|---|---|---|
| The 14 classics | 72,431 | 24.3 | 0.40 | 0 (they set the range) |
| 10 later stories by three human authors | 112,350 | 25.4 | 0.30 | 0.2 |
| 20 Gemma drafts of one tense scene | 19,208 | 24.0 | 2.76 | 4.8 |
| 12 stories, Gemma 12B and Mistral Small | 8,748 | 25.0 | 5.83 | 1.8 |
| 12 stories, Llama 3.1 8B and Gemma 26B, not looked at before the rules were fixed | 8,464 | 20.3 | 4.96 | 1.6 |

The twelve older rules, taken together, do not tell people from models at all. They are still useful
for revision, which is what they are for: echoes and passives are a matter of craft. "Not X, but Y" is
the one that leans clearly, at 2 in 10,000 words for people and 7 to 16 for models.

When each classic is held against the others only, it lies outside in at most three of the nine
measures; a test keeps it so. The endings were the clearest sign: 13 of 24 fresh model stories explain
themselves in the last 120 words, and none of the 14 classics, the 11 famous endings or the 10 later
stories does. The phrases for that rule were collected from the first 12 of those stories (8 hits), so
the second 12 (5 hits) are the fairer number.

The trial is small, uses local models only, and the later human stories are science fiction from the
1950s and 1960s and one novel of 2003.

### The drafting rules

Six drafts each by Gemma 12B, two scenes:

| | Old prompt | New prompt |
|---|---|---|
| New-rule marks in 1,000 words | 3.05 | 1.02 |
| "Not X, but Y" in 10,000 words | 12.5 | 2.0 |
| Measures outside the range, of 9 | 4.5 | 4.0 |
| Words in a sentence | 17.3 | 15.8 |

The gain is modest. The drafts still open too many sentences with a name or a pronoun and still have
too many smells. Fuller sets of rules (varied openings, names, talk, jumps without a bridge) did better,
down to 2.2 measures outside the range, but brought sentences back to about twelve words, and choppy
drafts are worse to work with. Five versions were tried, with six drafts each; differences this small
can be chance.

## Advice from a model

The tab "Revise" can ask a model about each marked passage. The model sees the paragraphs around it and
the marks, and answers with a reason and an edit, "keep" or "cut". On 2026-12-31 gemma4:12b, on this
computer, was asked about the first marked passages of four texts, once each:

| Text | Passages | Edits suggested | Left alone | Edit refused by the program |
| --- | --- | --- | --- | --- |
| A scene written in the manner of a model | 9 | 7 | 2 | 0 |
| The sample chapter, with faults put in | 9 | 5 | 4 | 0 |
| M. R. James, "Oh, Whistle" | 10 | 3 | 5 | 2 |
| Poe, "The Tell-Tale Heart" | 10 | 2 | 8 | 0 |

So it mostly leaves the classics alone, but not always: both suggestions for Poe were worse than Poe.
In James it put "a student" where the author had "a person not in the story". The program
catches new names and numbers, growth, new marks and changed quotation marks. It cannot catch a changed
meaning, so read the old words beside the new ones. The answers differ from run to run.

An earlier version of the prompt told the model only that good writers do all of this on purpose. It then
kept both cases of "not X, but Y" it was shown. Asking what a reader would lose without the marked words worked better.

This is also why the tab never offers "critique and rewrite the whole chapter" or a second round of polish.
In SlopBench ([2612.40127](https://arxiv.org/abs/2612.40127)), sixteen rounds of whole-essay critique and
revision looked like a clean win to frontier model judges (98 to 100% for Claude, 69 to 86% for GPT) while
blinded human readers preferred the revised draft only 8.0% of the time. Keeping the unit small (one marked
passage) and stopping after one pass leaves the judgment with the writer.

## Short sentences in a row

"No voices. No footsteps. No breath but her own." is the sign of machine prose readers notice first, so
it gets three measures.

- **The mark** covers three sentences in a row, outside dialogue and in one paragraph, when two have at
  most five words and the third at most eight, or when all have at most eight and open with the same
  word. The fourteen classics together have 16 such places in about 72,000 words, 7 of them in Poe's
  "The Tell-Tale Heart"; the earlier limit of five words for all found 6.
- **Advice** may not be "keep" or "cut" here. In the trial above the model kept that very
  example. It has to join the sentences; you can still refuse.
- **Drafts** are checked before you see them. Each run goes back to the model, twice at most. What it
  cannot join stays and is quoted above the draft. If the model stops answering, the draft is kept.

On 2026-12-31 gemma4:12b joined five of five examples, in about a second each. Four read well; one lost its
sense ("No hacks or workarounds mean that is the real win"). The program cannot tell the difference.
Three short sentences may become one list of three, which is then marked as such.

## Tried and dropped

- **Richness of vocabulary** (different words in the first 300 of a stretch): 0.56 for the classics,
  0.57 to 0.59 for the models. No use here.
- **Trailing "-ing" phrases**: common in the Gemma drafts, and as common in the later human stories.
- **Contractions, semicolons, dashes**: they tell a century or a house style, not a person.
- **Colons before a clause**: a sign in scientific papers. In our stories the models used fewer than
  the people did.
- **Naming of feelings**: the classics do it far more than the models, the later stories do not.
  It became a question instead of a count.
- **"Rather than"**: a sign in scientific papers, too rare in stories (10 times in 256,000 words).

## Repeating it

`writercraft-cli revise <file> --json` and `writercraft-cli compare <file> --json` give all the
numbers. The tests in `crates/writercraft-core/src/story_rules.rs` and `compare.rs` fail when a rule
begins to mark the classics.
