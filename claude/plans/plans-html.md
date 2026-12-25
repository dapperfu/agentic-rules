---
description: "After a plan is saved, convert it 1:1 to HTML under docs/plans/ and update the docs/plans/index.html table of contents for GitHub Pages."
---

# Plan HTML for GitHub Pages

## Requirement

After a plan is saved, it SHALL be converted 1:1 into HTML under `docs/plans/` for GitHub Pages.

The `docs/plans/index.html` table of contents SHALL be updated to list that plan.

## HTML conversion

Each plan markdown file SHALL have one HTML file with the same stem.

- `plans/20261210_205900_upload-retry.md` → `docs/plans/20261210_205900_upload-retry.html`

The HTML SHALL be a 1:1 conversion of the saved plan. Headings, TODO lists, and later checkoffs SHALL appear in the HTML as they appear in the markdown.

The HTML files SHALL be committed with the plan. GitHub Pages SHALL publish `docs/plans/`.

A later edit to the plan, including a TODO checkoff, SHALL regenerate that plan's HTML file.

## Table of contents

`docs/plans/index.html` SHALL be the GitHub Pages table of contents for plans.

After a plan is saved, the table of contents SHALL gain or refresh the entry for that plan. The entry SHALL link to the plan's HTML file.

The table of contents SHALL list plans by their timestamped filename. SHALL NOT leave a saved plan off the table of contents.

## Maintenance

- HTML files SHALL be regenerated whenever the source plan is saved or edited
- HTML files SHALL NOT be edited by hand; changes SHALL be made in the plan markdown
- `docs/plans/index.html` and the plan HTML files SHALL stay in sync with `plans/`
