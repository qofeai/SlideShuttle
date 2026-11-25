---
description: Safely import an existing .pptx into a SlideShuttle project while preserving losses and baseline diff protection.
argument-hint: "<path to original.pptx> [output project directory]"
---

Invoke the `slideshuttle` skill's PPTX import workflow for: `$ARGUMENTS`.

1. Ensure the CLI and fonts are ready via `scripts/build.py --doctor`.
2. Run `slide-shuttle inspect` and `slide-shuttle import` into a new project directory, keeping `.slide-shuttle/` baselines intact.
3. Summarize `losses.json`, check compilation (`slide-shuttle check`), render native previews, and explain any fidelity gaps before making edits.
4. Never delete `.slide-shuttle/` sidecar baselines or bypass `diff` / `--accept` decisions when re-exporting.
