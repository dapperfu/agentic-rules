---
description: "StrictDoc directory structure for reqs/ sources and HTML under docs/ or docs/reqs/"
paths:
  - "reqs/**/*.sdoc"
  - "docs/**/*.html"
  - "docs/reqs/**/*.html"
  - "**/*.sdoc"
  - "**/strictdoc.toml"
  - "**/strictdoc_config.py"
---

# StrictDoc Directory Structure for GitHub Pages

## Requirement

StrictDoc requirements source files SHALL be stored in the `reqs/` directory.

Generated HTML files SHALL be written under `docs/`. The HTML root depends on whether `reqs/` belongs to a top-level repository or sits inside another repository.

## Top-level repository

When `reqs/` is in a top-level repository, StrictDoc SHALL generate HTML into `docs/`.

The published index SHALL be `docs/index.html`.

```
reqs/
├── srs/
│   └── SRS001.sdoc
├── sss/
│   └── SSS001.sdoc
├── sdd/
│   └── SDD001.sdoc
├── irs/
│   └── IRS001.sdoc
├── tp/
│   └── TP001.sdoc
└── td/
    └── TD001.sdoc
docs/
├── index.html
├── srs/
│   └── SRS001.html
├── sss/
│   └── SSS001.html
├── sdd/
│   └── SDD001.html
├── irs/
│   └── IRS001.html
├── tp/
│   └── TP001.html
└── td/
    └── TD001.html
```

## Nested `reqs/` directory

When `reqs/` is within another repository, StrictDoc SHALL generate HTML into that repository's `docs/reqs/`.

The published index SHALL be `docs/reqs/index.html`.

```
docs/
└── reqs/
    ├── index.html
    ├── srs/
    │   └── SRS001.html
    └── sss/
        └── SSS001.html
```

## Source Files Location

- All `.sdoc` source files SHALL be located in `reqs/` or its subdirectories
- Source files SHALL be organized by document type in subdirectories (e.g., `reqs/srs/`, `reqs/sss/`)
- Source files SHALL NOT be placed in the HTML output directory

## HTML Output Location

- A top-level repository SHALL store generated HTML in `docs/`
- A nested `reqs/` tree SHALL store generated HTML in `docs/reqs/`
- HTML output SHALL mirror the source document structure within that HTML root
- The chosen HTML root SHALL be configured as the StrictDoc HTML output directory

## Source to HTML Mapping

Each `.sdoc` source file SHALL have a corresponding HTML file under the HTML root.

The HTML file SHALL be located in the same subdirectory structure as the source file.

Top-level repository:

- `reqs/srs/SRS001.sdoc` → `docs/srs/SRS001.html`
- `reqs/sss/SSS001.sdoc` → `docs/sss/SSS001.html`

Nested `reqs/` directory:

- `reqs/srs/SRS001.sdoc` → `docs/reqs/srs/SRS001.html`
- `reqs/sss/SSS001.sdoc` → `docs/reqs/sss/SSS001.html`

## GitHub Pages Configuration

- The HTML root SHALL be configured as the GitHub Pages source directory
- HTML files in that root SHALL be published to GitHub Pages
- StrictDoc SHALL be configured to output HTML to the HTML root named above

## StrictDoc Configuration

The HTML output directory SHALL be specified in StrictDoc configuration (e.g., `strictdoc.toml` or `strictdoc_config.py`).

Top-level repository:

```toml
[project]
title = "Requirements"
html_root = "docs"
```

Nested `reqs/` directory:

```toml
[project]
title = "Requirements"
html_root = "docs/reqs"
```

## HTML File Maintenance

- HTML files SHALL be regenerated whenever source `.sdoc` files are modified
- HTML files SHALL be committed to version control alongside source files
- HTML files SHALL NOT be manually edited; all changes SHALL be made to source `.sdoc` files
