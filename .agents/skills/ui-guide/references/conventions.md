# Screenshot Conventions

The rules every screenshot in `docs/UI_WALKTHROUGH.md` follows. The doc's own
"How to Read the Screenshots" section is the reader-facing version of the symbol list;
keep the two in step when you add a symbol.

## Reference target and grid

- Reference radio: **FlySky FS-i6X**, a 128 x 64 ST7567 LCD. Draw for it and note
  where other boards differ (switch names, pin labels, menu items behind
  `board/<board>.rs` tables).
- A frame is 34 characters: a border on each side around **32 columns**. One column is
  about 4 px, the width of the `4x6` font. Text in the `6x10` font is written at its
  string length, so proportions are close but not exact. Place it by its `x` coordinate
  (`x / 4` is roughly the column).
- Two frames may sit side by side with 6 spaces between them (74 characters).
- Annotations may follow a frame line after a space, for example `|...|   (feature: soaring)`.

## Screen structure

Menu screens: header title centered, divider (`y = 11`), list rows from `y = 14` at 9 px
each (4 visible), divider (`y = 55`), footer (`y = 57`). The main menu uses 3 icon rows
of 14 px each. Dashboard pages replace the header with the status bar (`SB` in
`frame.py`).

## Symbols

| Symbol | Meaning |
| :--- | :--- |
| `>...<` | Selected row (inverted) |
| `[...]` around a value | Value in edit mode |
| `[----#----]` | Bipolar gauge, `#` is the cursor |
| `[####.....]` | Bar gauge or progress bar |
| `\|\|..` | RX signal bars |
| `[#]` | Battery glyph |
| `^` `-` `v` | Switch position |
| `\|. . . .\|` | Scroll fold (`FOLD`) |
| `####TEXT####` | Inverted banner or title bar (for example the F5J touchdown banner, the HoTT title) |
| seven-segment digits (`big()`) | Large fonts: `8x12`, `11x19`, `12x20` |

## Tall screenshots

When a list holds more rows than fit (4, or 3 on the main menu), draw all rows in one
frame and put the scroll fold after the last row visible when the list opens. Rows that
only exist under a condition are still drawn. Name the condition in the prose below.
Lists whose rows come from outside the firmware (CRSF device parameters, DSM Forward
Programming pages, SD file lists) stay at normal height with a representative example.

Paged screens (Channel Monitor, Diagnostics) are not scrolling lists. Each page is its
own normal-height frame.

## Marking variants

- **Feature flags:** put the flag in the section heading when the whole screen needs it
  (``### 9.6 USB Storage (STM32F4, `usb-msc` feature)``). Put it in prose when only some
  rows need it.
- **`advanced-telem`:** on by default for STM32F4, off by default on STM32F0. Screens that
  change with it show both forms or say which form is drawn.
- **Protocol variants:** one subsection per protocol where the rows differ (AFHDS 2A,
  CRSF, MPM / CC2500, DSM, ISRM PXX2).
- **External data:** receiver names, parameter values, and receiver-drawn text grids are
  examples. Say so in the prose. Row labels and layout still come from the code.

## Numbering and anchors

Section anchors are linked from `docs/USER_GUIDE.md`. New screens get the next free
number at the end of their chapter, and existing sections keep their numbers. When a
heading must change, run `scripts/check.py` and fix every link it reports.

## Pixel-exact reference (optional)

With a Rust toolchain, a host test that calls the screen's `update_*` / `render`
function on `St7567::new()` and dumps `framebuffer()` (page = `y / 8`, bit = `y % 8`)
as `#` / `.` gives a pixel-exact render to transcribe from. Use the default board
(FS-i6X) and the feature set the screen needs.
