#!/usr/bin/env python3
"""Validate docs/UI_WALKTHROUGH.md screenshots and every link into it.

Run from the repo root:  python3 .agents/skills/ui-guide/scripts/check.py
Exits non-zero and lists each problem when a check fails.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[4]
WT = ROOT / "docs" / "UI_WALKTHROUGH.md"
FRAME = 34  # border + 32 columns + border
EDGE = "|+"


def slug(heading):
    """GitHub heading anchor."""
    h = heading.strip().lower().replace("`", "")
    h = re.sub(r"[^\w\- ]", "", h)
    return h.replace(" ", "-")


def anchors(text):
    return {slug(h) for h in re.findall(r"^#{1,6} (.+)$", text, re.M)}


def frame_ok(line):
    """A frame line is 34 wide; extra text must be an annotation or a second frame."""
    if len(line) < FRAME or line[FRAME - 1] not in EDGE:
        return False
    rest = line[FRAME:]
    if not rest:
        return True
    if re.match(r"^ {6}[|+]", rest):  # side-by-side frame
        return len(rest) == 6 + FRAME and rest[-1] in EDGE
    return rest[0] == " "  # trailing annotation


def main():
    problems = []
    wt = WT.read_text(encoding="utf-8")

    in_block = False
    for n, line in enumerate(wt.splitlines(), 1):
        if line.startswith("```"):
            in_block = not in_block
            continue
        if in_block and line[:1] in EDGE and not frame_ok(line):
            problems.append(f"UI_WALKTHROUGH.md:{n}: frame width {len(line)}: {line}")

    wt_anchors = anchors(wt)
    for a in sorted(set(re.findall(r"\]\(#([\w-]+)\)", wt)) - wt_anchors):
        problems.append(f"UI_WALKTHROUGH.md: broken internal link #{a}")

    for doc in [ROOT / "README.md", *sorted((ROOT / "docs").glob("*.md"))]:
        text = doc.read_text(encoding="utf-8")
        for a in sorted(set(re.findall(r"UI_WALKTHROUGH\.md#([\w-]+)", text)) - wt_anchors):
            problems.append(f"{doc.relative_to(ROOT)}: broken link UI_WALKTHROUGH.md#{a}")

    for p in problems:
        print(p)
    print(f"{len(problems)} problem(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
