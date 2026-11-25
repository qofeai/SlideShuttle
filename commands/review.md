---
description: Audit and visually critique a SlideShuttle deck's rendered slides without modifying source files.
argument-hint: "<path to deck.xml or built output directory>"
---

Invoke the `slide-critic` agent (or follow `skills/slideshuttle/references/review.md`) to inspect: `$ARGUMENTS`.

- If given a source project (`deck.xml`), build it into a fresh review output directory first with `scripts/build.py`.
- Inspect `outline.md`, `build.json` (`diagnostics` + `designAudit`), `contact-sheet.png`, and every `slide-*.png`.
- Produce a concise, slide-by-slide Art Director critique covering Narrative Clarity, Focal Hierarchy, Visual Diversity, Typography & Surface Craft, Chart/Table Quality, and Motion Restraint, with exact XML fixes. Do not edit source files unless asked.
