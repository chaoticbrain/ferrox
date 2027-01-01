---
name: ui-guide
description: >-
  Create or update the ASCII screenshots in docs/UI_WALKTHROUGH.md from the
  ferrox-core drawing code. Use when a change adds, removes, or alters an LCD
  screen (crates/ferrox-core/src/ui, calib.rs, runtime.rs overlays, board
  render_default_layout), or when the walkthrough or links into it need refreshing.
---

# UI Walkthrough Screenshots

`docs/UI_WALKTHROUGH.md` holds an ASCII screenshot of every screen the firmware draws.
Each screenshot is derived from the drawing code, not from memory, so the code is the
single source of truth and the doc is a cache of it. Drawing conventions (frame grid,
symbols, tall lists, large fonts, what to mark) live in
[references/conventions.md](references/conventions.md). Read it before drawing.

## Steps

### 1. Scope the drawing changes

List the changed drawing code against the doc's baseline commit (stated at the top of
`UI_WALKTHROUGH.md`):

```bash
git diff --stat <baseline>..HEAD -- crates/ferrox-core/src/ui crates/ferrox-core/src/calib.rs \
  crates/ferrox-core/src/runtime.rs crates/ferrox-core/src/board crates/ferrox-core/src/rx_config
git diff <baseline>..HEAD -- <file> | grep '^[-+]' | grep 'draw_\|"'
```

New screens show up as new `MenuState` variants in `ui/menu/mod.rs`, new dashboard page
branches in `ui/dashboard/mod.rs`, and new `pub fn update_*` / `render*` functions.

**Done when** every changed `draw_*` call is mapped to an existing walkthrough section or
to a new section you will add.

### 2. Read each screen from the code

For each affected screen, collect exactly what it draws:

- Header (`draw_header`), every footer variant (`draw_footer*`, one per state or
  selected row), and fixed text (`draw_str_*`).
- Row order and conditional rows. These come from item tables (`*_ITEMS` consts in
  `board/<board>.rs`), `push(...)` row builders, `match idx` arms, and `#[cfg(feature)]`
  gates. Follow the builder, not the enum declaration order.
- Value strings verbatim from the `match` arms. Pick example values from factory
  defaults (`storage.rs`, `default_for_index`) or plausible readings.
- Coordinates (`x`, `y`) only to decide left vs right alignment and row placement.

**Done when** every row, footer, and conditional of the screen is accounted for.

### 3. Draw

Generate frames with the helpers in `scripts/frame.py` (`screen`, `dash`, `row`, `lr`,
`raw`, `big`) from a scratch script, then paste the output into the doc. Show every row of
a scrolling list in one tall screenshot.

### 4. Place and describe

- Changed screen: replace its code block in place and update the prose around it.
- New screen: add a section **at the end of its chapter** with the next free number
  (for example `6.12`), so existing anchors keep working. Add it to the Screen Map at the
  top of the doc.
- Under each screenshot, cover what the frame cannot: value options, conditional rows,
  other states and their footers, and the feature flag or board it needs.
- If the code moved to a new baseline, update the baseline commit line at the top.

### 5. Validate

```bash
python3 .agents/skills/ui-guide/scripts/check.py
```

It checks every frame's width and every link into the walkthrough (from `README.md` and
`docs/*.md`) plus the walkthrough's internal links. When a heading is renamed, fix the
links it reports, mainly in `docs/USER_GUIDE.md`.

**Done when** the script reports `0 problem(s)`.

### 6. Keep the User Guide in step

When a screen's behavior or menu path changed, update the matching description in
`docs/USER_GUIDE.md` and link it to the screenshot. Commit as `docs(ui): ...` (or
`docs(guide): ...` for guide-only changes) on a `docs/` branch, per `CONTRIBUTING.md`.
