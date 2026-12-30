#!/usr/bin/env python3
"""Read-only supplemental diagnostic for the exact real formatting PNG boards.

Half of the foreground/background channel difference is a declared raster
support diagnostic, not a readability, contrast, or accessibility threshold.
The actual browser procedure and independent optical review remain necessary.
"""
import argparse
import hashlib
import io
import json
from pathlib import Path
import subprocess

from PIL import Image

PACKAGE = Path(__file__).resolve().parents[2]
REPO = PACKAGE.parents[1]
COUNTS = {"bold": 1, "italic": 1, "underline": 2, "strikethrough": 1, "inline-code": 3, "link": 3}
PAIRS = (("italic", "underline"), ("strikethrough", "underline"), ("inline-code", "link"))
SIZES = (16, 20, 24)
STATES = ("normal", "hover", "pressed", "inverse")


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def pin(raw):
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}


def read(path, limit):
    require(path.is_file() and not path.is_symlink(), "input-not-regular")
    with path.open("rb") as stream:
        raw = stream.read(limit + 1)
    require(len(raw) <= limit, "input-bound")
    return raw


def components(mask, width, height):
    # Eight adjacent pixels count as connected. Antialias fringe below the
    # declared half-relative shade is intentionally excluded from this mask.
    remaining = {i for i, yes in enumerate(mask) if yes}
    count = 0
    while remaining:
        pending = [remaining.pop()]
        count += 1
        while pending:
            point = pending.pop()
            x, y = point % width, point // width
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    nx, ny = x + dx, y + dy
                    index = ny * width + nx
                    if 0 <= nx < width and 0 <= ny < height and index in remaining:
                        remaining.remove(index)
                        pending.append(index)
    return count


def verify(folder):
    raw = read(folder / "render-receipt.json", 512 * 1024)
    receipt = json.loads(raw)
    require(receipt["actualStatus"] == "Pass" and receipt["sourceWasClean"] is True and
            receipt["inputsUnchanged"] is True and receipt["sandboxActualArgsVerified"] is True and
            receipt["suiteId"] == "formatting" and receipt["desktopWebView"] == "Not run", "unqualified-board")
    source = receipt["sourceRevision"]
    tree = subprocess.check_output(["git", "rev-parse", source + "^{tree}"], cwd=REPO).decode().strip()
    require(tree == receipt["sourceTree"], "measured-tree")
    for name, expected in receipt["inputs"]["sources"].items():
        require(name in COUNTS, "source-concept")
        path = f"packages/icons/glyphs/{name}.svg"
        require(pin(subprocess.check_output(["git", "show", f"{source}:{path}"], cwd=REPO)) == expected,
                "measured-source-pin")
    require(set(receipt["inputs"]["sources"]) == set(COUNTS), "source-inventory")
    for key, path in (("registry", "packages/icons/glyphs.json"),
                      ("suite", "packages/icons/tests/visual/formatting.json"),
                      ("procedure", "packages/icons/tests/render-glyph-board.py")):
        require(pin(subprocess.check_output(["git", "show", f"{source}:{path}"], cwd=REPO)) ==
                receipt["inputs"][key], "measured-procedure-pin")
    board_ids = set()
    statistics = {f"{a}/{b}": [] for a, b in PAIRS}
    checks = 0
    for board in receipt["boards"]:
        theme, dpr = board["theme"], board["devicePixelRatio"]
        require(theme in ("light", "dark") and dpr in (1, 2) and (theme, dpr) not in board_ids,
                "board-inventory")
        board_ids.add((theme, dpr))
        name = f"board-{theme}-dpr{dpr}.png"
        require(board["file"] == name and board["pageErrors"] == board["localRequests"] == 0, "board-identity")
        data = read(folder / name, 512 * 1024)
        require(pin(data) == {k: board[k] for k in ("bytes", "sha256")}, "image-pin")
        with Image.open(io.BytesIO(data)) as image:
            require(tuple(board["imageSizeDevicePx"]) == image.size, "image-extent")
            image = image.convert("RGB")
            masks = {}
            for row in board["actualSamples"]:
                concept, size, state = row["concept"], row["sizeCssPx"], row["state"]
                key = (concept, size, state)
                require(concept in COUNTS and size in SIZES and state in STATES and key not in masks, "sample-inventory")
                x, y, w, h = row["cropDevicePx"]
                require(w == h == size * dpr and 0 <= x < x + w <= image.width and
                        0 <= y < y + h <= image.height, "actual-crop-extent")
                pixels = image.crop((x, y, x + w, y + h)).get_flattened_data()
                fg, bg = (int(row[k][1:3], 16) for k in ("foreground", "background"))
                require(fg != bg and all(r == g == b and min(fg, bg) <= r <= max(fg, bg)
                                         for r, g, b in pixels), "opaque-monochrome-crop")
                support = bytes(r != bg for r, _, _ in pixels)
                require(hashlib.sha256(support).hexdigest() == row["maskSha256"] and
                        sum(support) == row["paintedPixels"], "actual-support")
                half = bytes(2 * abs(r - bg) >= abs(fg - bg) for r, _, _ in pixels)
                require(components(half, w, h) == COUNTS[concept], "half-coverage-component-count")
                masks[key] = support
                checks += 1
            require(set(masks) == {(c, s, t) for c in COUNTS for s in SIZES for t in STATES}, "missing-sample")
            for a, b in PAIRS:
                for size in SIZES:
                    for state in STATES:
                        left, right = masks[a, size, state], masks[b, size, state]
                        distance = sum(l != r for l, r in zip(left, right, strict=True))
                        require(distance > 0, "identical-paired-support")
                        statistics[f"{a}/{b}"].append(distance)
    require(board_ids == {(t, d) for t in ("light", "dark") for d in (1, 2)} and checks == 288,
            "incomplete-boards")
    return {"schema": "solace.icons.formatting-raster-review.v1", "status": "Pass",
            "measuredSource": source, "measuredTree": tree, "actualReceipt": pin(raw),
            "diagnosticOnly": "Eight-connected pixels at half relative foreground shade; separate from optical judgement",
            "halfCoverageComponentsPerConcept": COUNTS, "actualSamplesChecked": checks,
            "actualPairSupportDifferences": {k: {"comparisons": len(v), "minimum": min(v), "maximum": max(v)}
                                             for k, v in statistics.items()}}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt-dir", required=True, type=Path)
    print(json.dumps(verify(parser.parse_args().receipt_dir), indent=2, sort_keys=True))
