#!/usr/bin/env python3
"""Regenerate normalize_punctuation golden fixtures from Python botok v1.1.7.

Each input runs under all four (use_gter_shad, original_eol) combinations.

Usage:
  python3 scripts/regenerate_punctuation_fixtures.py          # write fixtures
  python3 scripts/regenerate_punctuation_fixtures.py --check  # exit 1 if drift
"""

from __future__ import annotations

import argparse
import json
import sys
from itertools import product
from pathlib import Path

REQUIRED_BOTOK = "1.1.7"

# Keep ids stable; each should exercise at least one rule.
CORPUS: list[tuple[str, str]] = [
    ("tsheg_variants", "ཀ༌ཁ࿒ག"),
    ("shad_variants", "ཀ་ཁ༑ ག༏ ང༐ ཅ༒"),
    ("nyis_shad", "བཀྲ་ཤིས༎བདེ"),
    ("crlf", "ཀ་ཁ།\r\nག་ང།\rཅ"),
    ("unicode_spaces", "ཀ་\u00a0\u00a0ཁ\u3000ག\u200bང"),
    ("tsheg_runs", "ཀ་་་ཁ་་"),
    ("spaces_around_tsheg", "ཀ ་ ཁ ་། ག"),
    ("yig_mgo_start_and_mid", "༄༅། །བཀྲ་ཤིས། །༄༅། །བདེ་ལེགས།"),
    ("yig_mgo_leading_space", "  ༄༅།། བཀྲ"),
    ("yig_mgo_variants", "༁ཀ། ༆ཁ། ༈ ག། ࿐ང"),
    ("ka_ga_sha", "ཆོས་ཀྱི་བཀའ། ལམ་དུ་ཞུགས། ཡོད་ཤ། ཀླུ་ཡི་ཀ།"),
    ("ka_ga_sha_spacing", "ག། ག ། ག་། ག། ། ཀི། གུ ། ཤེ་།"),
    ("nga", "ང། ཁམས་ང། ངང་། ངོ ། ངུ།"),
    ("tsheg_before_shad", "ཡིན་། ཡོད་ ། པ་།།"),
    ("double_shad", "ཀ།།ཁ  །  །ཆ ། ། །"),
    ("gter_tsheg", "ཨོཾ་ཨཱཿ་ཧཱུྃ༔ ༔ བཛྲ་༔ཏ༔"),
    ("visarga", "ཨཱཿ་ཧཱུྃ"),
    ("trailing_space", "ཀ།   \nཁ།  "),
    ("multiline", "བཀྲ་ཤིས\nབདེ་ལེགས\nཆོས་ཀྱི་ཀ\nཔ་ཤ\n\nལམ།\n"),
    ("space_around_newline", "ཀ་  \n  ཁ།  \n ག"),
    (
        "folio",
        "༄༅། །བྱང་ཆུབ་སེམས་དཔའི་སྤྱོད་པ་ལ་འཇུག་པ་བཞུགས་སོ། །\n"
        "རྒྱ་གར་སྐད་དུ། བོ་དྷི་སཏྭ་ཙརྻ་ཨ་བ་ཏཱ་ར།\n"
        "བོད་སྐད་དུ། བྱང་ཆུབ་སེམས་དཔའི་སྤྱོད་པ་ལ་འཇུག་པ། \n"
        "སངས་རྒྱས་དང་བྱང་ཆུབ་སེམས་དཔའ་ཐམས་ཅད་ལ་ཕྱག་འཚལ་ལོ༎",
    ),
]

ROOT = Path(__file__).resolve().parents[1]
FIXTURE_PATH = ROOT / "tests" / "fixtures" / "golden" / "punctuation.json"


def require_botok() -> None:
    """Exit unless the pinned botok version is importable."""
    try:
        import botok
    except ImportError as exc:
        raise SystemExit(
            "botok is not installed. Install with: pip install 'botok==1.1.7'"
        ) from exc
    if botok.__version__ != REQUIRED_BOTOK:
        raise SystemExit(f"need botok=={REQUIRED_BOTOK}, found {botok.__version__}")


def build_fixture() -> dict:
    """Run every corpus input under every option combination."""
    from botok.utils.lenient_normalization import normalize_punctuation

    cases = []
    for (case_id, text), (gter, eol) in product(CORPUS, product((False, True), repeat=2)):
        out, pos, counts = normalize_punctuation(
            text, use_gter_shad=gter, original_eol=eol, return_positions=True
        )
        cases.append({
            "id": case_id,
            "input": text,
            "use_gter_shad": gter,
            "original_eol": eol,
            "text": out,
            "positions": pos,
            "counts": [[name, n] for name, n in counts.items()],
        })
    return {"botok_version": REQUIRED_BOTOK, "cases": cases}


def main() -> int:
    """Write the fixture, or with --check report whether it is stale."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    require_botok()
    rendered = json.dumps(build_fixture(), ensure_ascii=False, indent=2) + "\n"
    if args.check:
        current = FIXTURE_PATH.read_text(encoding="utf-8") if FIXTURE_PATH.exists() else ""
        if current != rendered:
            print(f"{FIXTURE_PATH} is out of date", file=sys.stderr)
            return 1
        return 0
    FIXTURE_PATH.write_text(rendered, encoding="utf-8")
    print(f"wrote {FIXTURE_PATH}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
