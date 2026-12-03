#!/usr/bin/env python3
"""Regenerate WordTokenizer golden fixtures from Python botok v1.1.7.

Pinned comparison dependency: botok==1.1.7.

Usage:
  python3 scripts/regenerate_golden_fixtures.py          # write fixtures
  python3 scripts/regenerate_golden_fixtures.py --check  # exit 1 if drift
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

REQUIRED_BOTOK = "1.1.7"

# Starter WordTokenizer corpus. Keep ids stable; regenerator overwrites tokens only.
CORPUS: list[tuple[str, str]] = [
    ("greeting", "བཀྲ་ཤིས་བདེ་ལེགས།"),
    ("i_am_tibetan", "ང་བོད་པ་ཡིན།"),
    ("tibetan_language", "བོད་སྐད།"),
    ("he_is_working", "ཁོང་གིས་ལས་ཀ་བྱེད་ཀྱི་འདུག"),
    ("particles", "བོད་ཀྱི་སྐད།"),
    ("affixed", "བུམ་པར་ཆུ་བླུགས།"),
]

ROOT = Path(__file__).resolve().parents[1]
FIXTURE_PATH = ROOT / "tests" / "fixtures" / "golden" / "word_tokenizer.json"
EXPECTED_FAIL_PATH = ROOT / "tests" / "fixtures" / "golden" / "expected_fail.json"


def require_botok() -> None:
    try:
        import botok
    except ImportError as exc:
        raise SystemExit(
            "botok is not installed. Install with: pip install 'botok==1.1.7'"
        ) from exc
    version = getattr(botok, "__version__", None)
    if version != REQUIRED_BOTOK:
        raise SystemExit(
            f"botok=={REQUIRED_BOTOK} required for golden fixtures; found {version!r}"
        )


def primary_sense_lemma(token) -> str:
    """Primary dictionary sense lemma (gates sense selection fidelity)."""
    senses = getattr(token, "senses", None) or []
    if not senses:
        return ""
    sense0 = senses[0]
    return sense0.get("lemma") or sense0.get("sense") or ""


def token_record(token) -> dict[str, str]:
    pos = token.pos or ""
    lemma = token.lemma or ""
    return {
        "text": token.text,
        "pos": pos,
        "lemma": lemma,
        "sense": primary_sense_lemma(token),
    }


def build_fixture() -> dict:
    from botok import WordTokenizer

    wt = WordTokenizer()
    cases = []
    for case_id, text in CORPUS:
        tokens = [token_record(t) for t in wt.tokenize(text)]
        cases.append({"id": case_id, "input": text, "tokens": tokens})
    return {
        "botok_version": REQUIRED_BOTOK,
        "dialect": "general",
        "fields": ["text", "pos", "lemma", "sense"],
        "cases": cases,
    }


def dumps(data: dict) -> str:
    return json.dumps(data, ensure_ascii=False, indent=2) + "\n"


def ensure_expected_fail(case_ids: list[str]) -> None:
    """Create expected_fail.json if missing; never invent new ids on regenerate."""
    if EXPECTED_FAIL_PATH.exists():
        return
    # Default: empty list. CI starts with whatever the Rust side discovers;
    # maintainers edit this file after first comparison.
    EXPECTED_FAIL_PATH.write_text(
        dumps({"description": "Case ids that currently diverge from botok 1.1.7", "ids": []}),
        encoding="utf-8",
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--check",
        action="store_true",
        help="Fail if checked-in fixtures differ from a fresh regeneration",
    )
    args = parser.parse_args()

    require_botok()
    fixture = build_fixture()
    text = dumps(fixture)

    if args.check:
        if not FIXTURE_PATH.exists():
            print(f"missing fixture file: {FIXTURE_PATH}", file=sys.stderr)
            return 1
        existing = FIXTURE_PATH.read_text(encoding="utf-8")
        if existing != text:
            print(
                f"fixture drift: {FIXTURE_PATH} does not match botok=={REQUIRED_BOTOK}",
                file=sys.stderr,
            )
            return 1
        print(f"ok: {FIXTURE_PATH} matches botok=={REQUIRED_BOTOK}")
        return 0

    FIXTURE_PATH.parent.mkdir(parents=True, exist_ok=True)
    FIXTURE_PATH.write_text(text, encoding="utf-8")
    ensure_expected_fail([c["id"] for c in fixture["cases"]])
    print(f"wrote {FIXTURE_PATH} ({len(fixture['cases'])} cases)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
