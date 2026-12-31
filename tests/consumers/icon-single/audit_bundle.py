"""Exact closed emitted-input graph check; no compiler or runtime simulation."""
import base64
import hashlib
import re

RUNTIME = "node_modules/solace-icons/dist/internal/packed-glyph.js"
GLYPH = re.compile(r"node_modules/solace-icons/dist/glyphs/([a-z][a-z0-9]*(?:-[a-z0-9]+)*)/default\.js")


def normalized(mapping):
    if not isinstance(mapping, dict):
        raise ValueError("graph-shape")
    result = {}
    for name, value in mapping.items():
        if not isinstance(name, str):
            raise ValueError("graph-path")
        key = name.removeprefix("./")
        if not key or "\\" in key or any(x in ("", ".", "..") for x in key.split("/")) or key in result:
            raise ValueError("graph-path")
        result[key] = value
    return result


def audit_bundle(meta, emitted_bytes, entry, fixture_inputs, selected, admitted):
    """Compare actual graph and nonzero output contributions to the agreed set.

    The eager negative is passed to this same function with selected={undo}.
    A separate full-set audit of that exact output establishes actual leakage.
    """
    report = {"status": "Fail", "selected": sorted(selected), "glyphInputs": [], "extraGlyphs": []}

    def fail(reason):
        return {**report, "reason": reason}

    try:
        if not selected or not selected <= admitted or entry not in fixture_inputs:
            return fail("audit-scope")
        top, outs = normalized(meta["inputs"]), normalized(meta["outputs"])
        if set(outs) != {"fixture.js"}:
            return fail("output-inventory")
        output = outs["fixture.js"]
        if output["entryPoint"] != entry or output["bytes"] != emitted_bytes or output["imports"] != []:
            return fail("output-identity-or-external")
        contributed = normalized(output["inputs"])
        report["actualInputs"] = sorted(top)
        report["outputContributions"] = {k: v["bytesInOutput"] for k, v in sorted(contributed.items())}
        if set(top) != set(contributed) or any(type(v) is not int or v <= 0 for v in report["outputContributions"].values()):
            return fail("missing-output-contribution")
        glyphs = {GLYPH.fullmatch(x)[1] for x in top if GLYPH.fullmatch(x)}
        report["glyphInputs"] = sorted(glyphs)
        report["extraGlyphs"] = sorted(glyphs - selected)
        others = set(top) - {x for x in top if GLYPH.fullmatch(x)}
        if others != set(fixture_inputs) | {RUNTIME} or not glyphs <= admitted:
            return fail("unexpected-input")
        if glyphs - selected:
            return fail("extra-glyph-inputs")
        if glyphs != selected:
            return fail("missing-glyph-inputs")
        return {**report, "status": "Pass", "reason": None}
    except (KeyError, TypeError, ValueError):
        return fail("malformed-graph")


def verify_installed_archive(archive_files, tar_bytes, actual):
    # Bun 1.5 creates one exact regular installer-only .bun-tag SRI,
    # not a packed member. No other unrecognized file or drift is admitted.
    if ".bun-tag" in archive_files or not isinstance(tar_bytes, bytes) or not tar_bytes:
        raise ValueError("installed-archive-member-byte-mismatch")
    tag = b"sha512-" + base64.b64encode(hashlib.sha512(tar_bytes).digest())
    if actual != {**archive_files, ".bun-tag": tag}:
        raise ValueError("installed-archive-member-byte-mismatch")
    return tag
