#
# regen_foundry_entries_config.py
#
# Copyright © 2026 Monotype Imaging, Inc. All rights reserved
#
"""Build `-c` overlay for monotype/name/foundry_entries from Manufacturing Settings Excel.

Not imported by fontspector; rules are loaded at runtime via profile config (`-c`).

Environment:
  MANUFACTURING_SETTINGS_XLSX — path to workbook (default: ~/Downloads/Monotype Manufacturing Settings.xlsx)
  FONDRY_ENTRIES_OUT_DIR — output directory (default: same directory as the workbook)

Optional argv[1]: workbook path override.
"""

from __future__ import annotations

import json
import os
import re
import sys
from datetime import date
from pathlib import Path
from urllib.parse import urlparse

import openpyxl
import tomllib

CHECK_ID = "monotype/name/foundry_entries"
SHEET = os.environ.get("MANUFACTURING_SETTINGS_SHEET", "Manufacturing Settings 2027")

YEAR_PH = "\ue000YEAR\ue001"
COPY_PH = "\ue000COPY\ue001"


def _default_excel() -> Path:
    env = os.environ.get("MANUFACTURING_SETTINGS_XLSX")
    if env:
        return Path(env)
    return Path.home() / "Downloads" / "Monotype Manufacturing Settings.xlsx"


def _s(cell) -> str:
    if cell is None:
        return ""
    return str(cell).strip()


def copyright_to_regex(template: str) -> str:
    t = _s(template)
    if not t:
        return ""
    t = re.sub(r"\s+", " ", t)
    t = t.replace("XXXX-YYYY", YEAR_PH).replace("©", COPY_PH)
    escaped = re.escape(t)
    escaped = escaped.replace(re.escape(YEAR_PH), r"\d{4}(-\d{4})?")
    escaped = escaped.replace(re.escape(COPY_PH), r"(©|\(c\))")
    return f"regex:{escaped}"


def url_to_regex(url: str) -> str:
    u = _s(url)
    if not u:
        return ""
    parsed = urlparse(u if "://" in u else f"http://{u}")
    host = (parsed.netloc or parsed.path).lower()
    path = parsed.path or ""
    path_re = "/?" if path in ("", "/") else re.escape(path.rstrip("/")) + "/?"
    host_re = (
        r"(www\.)?" + re.escape(host[4:])
        if host.startswith("www.")
        else re.escape(host)
    )
    return f"regex:https?://{host_re}{path_re}"


def _clean_trademark_entity(raw: str) -> str:
    ent = _s(raw)
    ent = re.split(r"\s+registered\b", ent, maxsplit=1, flags=re.I)[0].strip()
    ent = ent.rstrip(".,;")
    if not ent or any(ch in ent for ch in "<>{}"):
        return ""
    if len(ent) > 120:
        return ""
    return ent


def _trademark_entities(template: str, manufacturer: str) -> list[str]:
    mfg = _s(manufacturer)
    cleaned = (
        template.replace("<XXX>", "")
        .replace("<entity>", "")
        .replace(">xxxxx®<", "")
        .replace(">xxxxx™<", "")
        .replace(":>xxxxx™<", "")
    )
    entities: list[str] = []
    for candidate in (mfg, cleaned):
        if not candidate:
            continue
        for pattern in (
            r"\bis a registered trademark of\s+([^\n\t.<]+)",
            r"\bis a trademark of\s+([^\n\t.<]+)",
        ):
            for match in re.finditer(pattern, candidate, flags=re.IGNORECASE):
                ent = _clean_trademark_entity(match.group(1))
                if ent and ent not in entities:
                    entities.append(ent)
    if mfg and mfg not in entities:
        entities.insert(0, mfg)
    return entities


def trademark_to_regex(template: str, manufacturer: str) -> str:
    tpl = template or ""
    mfg = _s(manufacturer)
    entities = _trademark_entities(tpl, manufacturer)
    entity_alt = "|".join(re.escape(e) for e in entities)

    branches: list[str] = []
    if entity_alt:
        branches.append(rf".*\bis a registered trademark of\b.*({entity_alt})")
        branches.append(rf".*\bis a trademark of\b.*({entity_alt})")

    if "の登録商標" in tpl:
        for ent in entities:
            branches.append(rf".*{re.escape(ent)}の登録商標です[。]?")
        if mfg and not any("の登録商標" in b for b in branches):
            branches.append(rf".*{re.escape(mfg)}の登録商標です[。]?")

    if not branches:
        return rf"regex:(?s).*\bis a trademark of\b.*({re.escape(mfg)}).*"

    inner = "|".join(f"(?:{b})" for b in branches)
    return f"regex:(?s)(?:{inner}).*"


def row_to_rule(row) -> dict[str, str]:
    manufacturer = _s(row[9])
    rule: dict[str, str] = {
        "manufacturer_nid_8": manufacturer,
        "copyright_nid_0": copyright_to_regex(row[3]),
        "trademark_nid_7": trademark_to_regex(row[4] or "", manufacturer),
        "url_vendor_nid_11": url_to_regex(row[5]),
        "url_license_nid_14": url_to_regex(row[7]),
        "license_description_nid_13": _s(row[11]),
    }
    return {k: v for k, v in rule.items() if v}


def dedupe_rules(rules: list[dict[str, str]]) -> list[dict[str, str]]:
    seen: set[str] = set()
    out: list[dict[str, str]] = []
    for rule in rules:
        key = json.dumps(rule, sort_keys=True, ensure_ascii=False)
        if key in seen:
            continue
        seen.add(key)
        out.append(rule)
    return out


def emit_toml(excel: Path, rules: list[dict[str, str]]) -> str:
    lines = [
        f"# Generated {date.today().isoformat()} from:",
        f"#   {excel.name} → sheet “{SHEET}”",
        "# Local fontspector config overlay (do not commit).",
        "# Usage: fontspector -c monotype-foundry-entries.toml …",
        "",
        f'["{CHECK_ID}"]',
        "rules = [",
    ]
    for rule in rules:
        parts = [
            f"{key} = {json.dumps(value, ensure_ascii=False)}"
            for key, value in rule.items()
        ]
        lines.append("  { " + ", ".join(parts) + " },")
    lines.append("]")
    return "\n".join(lines) + "\n"


def main() -> None:
    excel = Path(sys.argv[1]) if len(sys.argv) > 1 else _default_excel()
    out_dir = Path(
        os.environ.get("FONDRY_ENTRIES_OUT_DIR", excel.parent)
    )
    out_json = out_dir / "monotype-foundry-entries.json"
    out_toml = out_dir / "monotype-foundry-entries.toml"

    wb = openpyxl.load_workbook(excel, read_only=True, data_only=True)
    ws = wb[SHEET]
    rows = list(ws.iter_rows(values_only=True))[1:]
    wb.close()

    rules = dedupe_rules([row_to_rule(r) for r in rows if _s(r[9])])
    payload = {CHECK_ID: {"rules": rules}}

    out_json.write_text(
        json.dumps(payload, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    out_toml.write_text(emit_toml(excel, rules), encoding="utf-8")

    parsed = tomllib.loads(out_toml.read_text(encoding="utf-8"))
    assert CHECK_ID in parsed
    assert len(parsed[CHECK_ID]["rules"]) == len(rules)

    print(f"Wrote {len(rules)} rules from {excel}:")
    print(f"  {out_json}")
    print(f"  {out_toml}")


if __name__ == "__main__":
    main()