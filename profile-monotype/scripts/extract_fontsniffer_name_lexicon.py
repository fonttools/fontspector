#
# extract_fontsniffer_name_lexicon.py
#
# Copyright © 2026 Monotype Imaging, Inc. All rights reserved
#
"""Regenerate profile-monotype/data/fontsniffer_name_lexicon.json from FontSniffer.py."""

from __future__ import annotations

import json
import sys
from pathlib import Path

# Default sibling checkout; override with FONTOOLKIT_ROOT.
FONTOOLKIT_ROOT = Path(__file__).resolve().parents[2].parent / "fonttools-fonttoolkit"
if len(sys.argv) > 1:
    FONTOOLKIT_ROOT = Path(sys.argv[1])

REPO_ROOT = Path(__file__).resolve().parents[1]
OUT = REPO_ROOT / "data" / "fontsniffer_name_lexicon.json"


def main() -> None:
    root = FONTOOLKIT_ROOT.resolve()
    if not (root / "fonttoolkit" / "cli" / "FontSniffer.py").is_file():
        raise SystemExit(f"FontSniffer not found under {root}")

    sys.path.insert(0, str(root))
    from fonttoolkit.cli import FontSniffer as fs  # noqa: PLC0415

    payload = {
        "extracted_from": "fonttoolkit/cli/FontSniffer.py",
        "fonttoolkit_root": str(root),
        "notes": [
            "widthNamesAll / weightNamesAll match FontSniffer flat_* + set() construction.",
            "weight_names_canonical is weightNames.keys() only (FontSniffer ID 70 width-before-weight).",
            "ExtraCompressed abbreviations are one string in FontSniffer (missing commas in widthNames).",
        ],
        "width_names": fs.widthNames,
        "other_width_names": fs.otherWidthNames,
        "weight_names": fs.weightNames,
        "other_weight_names": fs.otherWeightNames,
        "style_additions": fs.styleAdditions,
        "other_style_additions": fs.otherStyleAdditions,
        "width_names_all": sorted(fs.widthNamesAll, key=str.lower),
        "weight_names_all": sorted(fs.weightNamesAll, key=str.lower),
        "weight_names_canonical": sorted(fs.weightNames.keys(), key=str.lower),
        "weight_width_names_all": sorted(fs.weightWidthNamesAll, key=str.lower),
        "style_additions_all": sorted(fs.styleAdditionsAll, key=str.lower),
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    print(f"Wrote {OUT} ({len(payload['width_names_all'])} width_names_all)")


if __name__ == "__main__":
    main()