---
description: "Story prose shall not contain the letter e. This outranks voice and narrative rules."
---

# No Letter E

## Requirement

When Claude writes story prose, it SHALL NOT use the letter `e` or `E`. Story prose is narration, dialogue, titles, and chapter headings.

A word that needs that letter SHALL be replaced with a word that does not contain it. The letter SHALL NOT be deleted from inside a word.

This requirement outranks `voice/` and `narrative/`. A tone, a joke, or a scene that needs the letter is rewritten until the prose has no `e` and no `E`.

This requirement does not apply to rule files, commit messages, code, or filenames.

## Rationale

Author repositories on this branch keep one hard constraint on the prose. Craft rules can bend. This one cannot.

## Example

Reject: `She went to the store.`

Use: `A man ran to a shop.`
