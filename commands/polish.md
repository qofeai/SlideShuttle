---
description: Visually critique and polish an existing SlideShuttle deck project to editorial presentation quality.
argument-hint: "<path to deck.xml or project directory>"
---

Invoke the `slideshuttle` skill in **Art Director Polish mode** on: `$ARGUMENTS`.

1. Build the current deck into a fresh output revision directory using `scripts/build.py --strict-design`.
2. Read `outline.md`, `build.json`, `contact-sheet.png`, and every rendered `slide-*.png` (or delegate inspection to the `slide-critic` agent).
3. Eliminate bloated animations/transitions (unless explicitly requested), fix weak focal hierarchy, upgrade plain text blocks into charts/tables/SVG diagrams where appropriate, tighten typography and spacing, and diversify repetitive layouts.
4. Rebuild into a new revision directory (`v+1`), verify zero diagnostics and zero designAudit warnings, re-inspect every modified slide PNG, and report before/after visual improvements.
