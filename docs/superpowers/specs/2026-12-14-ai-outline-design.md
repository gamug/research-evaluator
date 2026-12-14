# AI outline with manual review: design

Date: 2026-12-14. Requirement: `FR-036`. Decision: `adr-022`.

## Intent

A PDF has no heading styles, so section detection is a set of rules (`adr-012`). A document whose headings the rules do not know leaves sections Not found, or lets one section swallow the chapters after it. The user wants the model to propose where the sections are, and to correct the proposal before the evaluation.

## Approaches

| Approach | Trade-off | Chosen |
|---|---|---|
| More local rules only | Free and private, but each new heading style needs a rule | Done first (`WI-052`), not enough alone |
| The model marks heading lines, the user reviews | A small extra call; only line openings leave the computer; the text is never rewritten | Yes |
| The model rewrites the document with sections | Sends everything, costs more, and the evaluation would score text the author did not write | No |

## Behaviour

1. New evaluation has a checkbox, off by default: "Let AI propose the sections, and review them first".
2. With it on, choosing a file shows what will be sent and the estimated cost. Nothing is sent without confirmation.
3. The review lists each proposed heading (the line as written), its section kind and the size of the section. The user can change the kind or remove a heading, then evaluate or cancel.
4. The evaluation then runs as usual, including the cost cap.

## What is sent and returned

- Sent: the numbered non-blank lines of the document, each cut to its first 60 characters, up to the reference list heading. For most lines that is the whole line, so this is close to the whole text; the confirmation says so.
- Returned: line numbers with a section kind (`problem`, `objectives`, `literature_review`, `methodology`, `results`, `conclusions`, `other`). `other` marks a heading that only ends the section before it. An answer that is not this shape, or names a line that does not exist, is asked for once more and then refused.

## Applying an outline

- A section runs from its heading to the next chosen heading. The reference list heading always ends a section.
- Only the sections, the text before the first one and the heading count change. The body paragraphs stay those of the local parse, so duplicate detection (`FR-021`) behaves as before.
- The outline belongs to one run. It is not stored, so there is no schema change.

## Known limits

- A file already saved as a revision is refused as a duplicate. To evaluate it again with an outline, delete that revision first.
- Section fingerprints of an outline run differ from those of a local parse, so comparing an outline revision with a locally parsed one reports sections as changed, and if indexing such a revision fails, "add text from file" refuses the file.
- The review cannot add a heading the model missed. Run the proposal again, or cancel.

## Left to the builder

Names, layout and wording of the review screen.
