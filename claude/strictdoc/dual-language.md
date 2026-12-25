---
description: "Requirements are written in English and German. Titles and names stay English. The body is translated inside the StrictDoc tag."
paths:
  - "reqs/**/*.sdoc"
  - "**/*.sdoc"
---

# Dual-Language Requirements

## Requirement

Requirements SHALL be written in both English and German.

Titles and names SHALL be English.

The body SHALL be translated within the StrictDoc tag.

## Titles and names

The following SHALL be English:

- Document titles
- Section titles
- Requirement `TITLE` fields
- Requirement identifiers and other names

SHALL NOT write a German title or a German name.

## Body inside the StrictDoc tag

Each body field SHALL contain the English text and the German translation of that same text.

Body fields include `STATEMENT`, `RATIONALE`, `COMMENT`, and any other multiline StrictDoc field.

The English body SHALL come first. The German translation SHALL follow it inside the same tag.

```
[REQUIREMENT]
UID: SRS001
TITLE: Contactor trip time
STATEMENT: >>>
The software shall open the contactor within 50 ms when DC bus voltage exceeds the trip threshold.

Die Software muss den Schütz innerhalb von 50 ms öffnen, wenn die Zwischenkreisspannung die Auslöseschwelle überschreitet.
<<<
RATIONALE: >>>
A late trip leaves the DC bus above the safe voltage for too long.

Eine zu späte Auslösung lässt die Zwischenkreisspannung zu lange über der sicheren Spannung.
<<<
```

SHALL NOT put the German translation in `TITLE`. SHALL NOT move the German body outside the StrictDoc tag. SHALL NOT keep a German-only body.
