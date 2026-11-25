---
description: Create a new editorial-grade SlideShuttle presentation (.qppt / .pptx / .pdf / .png) from notes, documents, or a topic.
argument-hint: "[topic, brief, or path to source material]"
---

Invoke the `slideshuttle` skill and follow its complete 5-stage art-directed workflow for the user's request: `$ARGUMENTS`.

Key non-negotiables:
1. Run `python3 <skill_dir>/scripts/build.py --doctor` first to verify/bootstrap the CLI and font pair.
2. Write `brief.md` with a **Visual Rhythm Map** (every slide assigned a distinct visual archetype — never 2 identical layouts in a row, never 3 text-only slides in a row) and pass the Title Test before writing XML.
3. Choose an intentional Theme Preset from `references/themes.md` (12 palettes across 4 mood families + matching chart scales) with bilingual font pairing and surface tokens in `design.xml`.
4. Craft **guided storytelling charts** (`references/charts.md` — spotlight per-bar `colors`, `target`/`target-label` reference lines, `grid="false"` + `data-labels="value"`). Whenever real photography or screenshots elevate the deck, follow `references/media.md`: first inspect local workspace assets, or proactively use your own web search / browser / image tools to find clean, watermark-free, orientation-matched images, then ingest them into `deck/media/` with `scripts/media.py add` or `fetch`.
5. **Static-first by default**: do NOT add `<Animate>` or slide `transition` unless the user explicitly asked for motion. Use progressive multi-slide builds instead of click-by-click animations.
6. Build (`v1`), inspect `outline.md`, `contact-sheet.png`, and every rendered PNG (delegating visual critique to `slide-critic` when available), and complete at least one intentional visual polish pass (`v2`) before delivery.
