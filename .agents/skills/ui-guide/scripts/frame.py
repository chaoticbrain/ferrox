"""Helpers for drawing ASCII LCD screenshots for docs/UI_WALKTHROUGH.md.

Every frame is 34 characters wide: a border on each side around 32 columns,
one column per ~4 px of the 128 px LCD.

Usage from a scratch script:

    import sys; sys.path.insert(0, ".agents/skills/ui-guide/scripts")
    from frame import *
    print(screen("RADIO SETUP", [lr("Thr Trim:", "IDLE", sel=True), lr("Beeper:", "ENABLED")],
                 "[OK] Toggle/Cycle   [ESC] Back"))
"""

W = 32
TOP = "+" + "-" * W + "+"          # LCD edge
HR = "|" + "-" * W + "|"           # 1 px divider (header y = 11, footer y = 55)
FOLD = "|" + ". " * (W // 2) + "|"  # scroll fold: end of the visible window
SB = "|MODEL 01    ||||  R:92% 6.02V[#]|"  # dashboard status bar (AFHDS example)


def raw(text):
    """Free-form row, left-aligned, clipped to 32 columns."""
    return "|" + text.ljust(W)[:W] + "|"


def center(text):
    """Centered row (draw_header titles, splash text)."""
    return "|" + text.center(W) + "|"


def row(text, sel=False):
    """draw_list_row: label (and value) starting at column 1; sel=True draws >...<."""
    if sel:
        return "|>" + text.ljust(W - 2)[: W - 2] + "<|"
    return "| " + text.ljust(W - 1)[: W - 1] + "|"


def lr(label, value, sel=False):
    """draw_list_row_right: label left, value right-aligned."""
    return row(label + value.rjust(W - 3 - len(label)), sel)


def screen(title, rows, footer, fold_after=4):
    """A full menu screen: header, list rows, footer, inside a fenced code block.

    Rows past `fold_after` make the screenshot tall; a FOLD line marks where the
    physical LCD ends when the list first opens (4 list rows, 3 on the main menu).
    Pass fold_after=99 for screens that are not lists.
    """
    out = [TOP, center(title), HR]
    for i, r in enumerate(rows):
        out.append(r)
        if i == fold_after - 1 and len(rows) > fold_after:
            out.append(FOLD)
    out += [HR, raw(footer), TOP]
    return block(out)


def dash(rows, footer, status_bar=SB):
    """A dashboard page: status bar, divider, body rows, footer."""
    return block([TOP, status_bar, HR, *rows, HR, raw(footer), TOP])


def block(lines):
    return "```\n" + "\n".join(lines) + "\n```"


_SEG = {
    "0": (" _ ", "| |", "|_|"), "1": ("   ", "  |", "  |"), "2": (" _ ", " _|", "|_ "),
    "3": (" _ ", " _|", " _|"), "4": ("   ", "|_|", "  |"), "5": (" _ ", "|_ ", " _|"),
    "6": (" _ ", "|_ ", "|_|"), "7": (" _ ", "  |", "  |"), "8": (" _ ", "|_|", "|_|"),
    "9": (" _ ", "|_|", " _|"), ":": (" ", ".", "."), ".": (" ", " ", "."),
    "+": ("   ", " + ", "   "), "-": ("   ", " _ ", "   "), " ": ("  ", "  ", "  "),
    "V": ("   ", "   ", "\\/ "), "<": ("  ", "/ ", "\\ "), ">": ("  ", " \\", " /"),
}


def big(text):
    """Large-font value (8x12, 11x19, 12x20) as 3 lines of seven-segment ASCII.

    Supports digits and : . + - space V < >. Returns a list of 3 strings; wrap
    each with raw() and pad to place it.
    """
    return ["".join(_SEG[c][r] for c in text) for r in range(3)]
