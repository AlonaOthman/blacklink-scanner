#!/usr/bin/env python3
"""Generate specialized peel keyword-prefilter table from source gates.

Soundness: for each peel, collect low.contains("...") needles, then keep
carrier-specific needles only (drop ultra-common http(s)/path tokens — v3 #165).
At runtime, if the page lowercase body contains none of the remaining needles,
skip calling the peel. Empty gates always run. v3 #189 also harvests html.contains gates. Peels re-apply their full keyword
gate internally, so detection is unchanged; specific-needle prefilter only avoids
calling peels that cannot pass a meaningful carrier gate on clean pages.

Order source of truth: src/crawler/parser/PEEL_ORDER.txt
"""
from __future__ import annotations

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PARSER = ROOT / "src" / "crawler" / "parser"
OUT = PARSER / "text_peels_prefilter.inc.rs"
ORDER = PARSER / "PEEL_ORDER.txt"
SOURCES = [
    PARSER / "text_peels_depth.rs",
    PARSER / "text_peels_depth2.rs",
    PARSER / "text_server.rs",
    PARSER / "text_peels_core.rs",
]


def skip_string(text: str, i: int) -> int:
    """i points at opening quote; return index after closing quote."""
    quote = text[i]
    i += 1
    while i < len(text):
        ch = text[i]
        if ch == "\\":
            i += 2
            continue
        if ch == quote:
            return i + 1
        i += 1
    return i


def extract_fn_body(text: str, name: str) -> str | None:
    m = re.search(rf"(?:pub\(super\)\s+)?fn\s+{re.escape(name)}\s*\(", text)
    if not m:
        return None
    brace = text.find("{", m.end())
    if brace < 0:
        return None
    depth = 0
    i = brace
    while i < len(text):
        ch = text[i]
        if ch in ('"', "'"):
            i = skip_string(text, i)
            continue
        if ch == "/" and i + 1 < len(text):
            nxt = text[i + 1]
            if nxt == "/":
                nl = text.find("\n", i)
                i = len(text) if nl < 0 else nl + 1
                continue
            if nxt == "*":
                end = text.find("*/", i + 2)
                i = len(text) if end < 0 else end + 2
                continue
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return text[brace : i + 1]
        i += 1
    return None


def rust_unescape(s: str) -> str:
    return bytes(s, "utf-8").decode("unicode_escape")


def rust_string(s: str) -> str:
    esc = (
        s.replace("\\", "\\\\")
        .replace('"', '\\"')
        .replace("\n", "\\n")
        .replace("\r", "\\r")
        .replace("\t", "\\t")
    )
    return f'"{esc}"'


def load_order() -> list[str]:
    if not ORDER.exists():
        raise SystemExit(f"missing {ORDER}")
    peels = []
    for line in ORDER.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("peel_") or line.startswith("extract_"):
            peels.append(line)
    if not peels:
        raise SystemExit("PEEL_ORDER.txt empty")
    return peels


def main() -> None:
    sources_text = {p: p.read_text(encoding="utf-8") for p in SOURCES}
    peels = load_order()

    rows: list[tuple[str, list[str]]] = []
    for name in peels:
        body = None
        for text in sources_text.values():
            body = extract_fn_body(text, name)
            if body is not None:
                break
        if body is None:
            raise SystemExit(f"missing peel fn body: {name}")
        # Collect all low.contains("...") needles in the peel body (OR-union).
        # Using the full body is conservative if nested gate logic uses braces.
        # Collect all low.contains("...") needles, then keep carrier-specific ones only
        # (v3 #165). Ultra-common tokens like http(s):// light up every marketing page
        # and defeat the page-level prefilter; peels still re-check full gate at runtime.
        COMMON_NEEDLES = {
            "http://",
            "https://",
            "http",
            "https",
            "://",
            "tps://",
            "tp://",
            "www",
            ".com",
            ".com/",
            ".php",
            ".js",
            "url",
            "href",
            "src",
            "get",
            "post",
            "http%",
            "https%",
        }
        SPECIFIC_MIN_LEN = 3
        HTML_MIN_LEN = 2  # v3 #189: &# / \x early gates are short but decisive
        raw_needles: list[str] = []
        raw_low = re.findall(
            r'low\.contains\(\s*"((?:\\.|[^"\\])*)"\s*\)',
            body,
        )
        # v3 #189: harvest cheap html.contains("...") early-return gates.
        # Prefilter searches an ascii-lowercased page view, so normalize needles.
        raw_html = re.findall(
            r'(?:html|hay|body|text)\.contains\(\s*"((?:\\.|[^"\\])*)"\s*\)',
            body,
        )
        seen: set[str] = set()
        html_needles: list[str] = []
        for k in raw_low:
            k2 = rust_unescape(k)
            if k2 not in seen:
                seen.add(k2)
                raw_needles.append(k2)
        for k in raw_html:
            k2 = rust_unescape(k)
            # Match against lowercased page body in run_specialized_keyword_peels.
            k2 = "".join(ch.lower() if "A" <= ch <= "Z" else ch for ch in k2)
            if k2 not in seen:
                seen.add(k2)
                raw_needles.append(k2)
                html_needles.append(k2)
        needles = []
        for n in raw_needles:
            min_len = HTML_MIN_LEN if n in html_needles else SPECIFIC_MIN_LEN
            if len(n) >= min_len and n not in COMMON_NEEDLES:
                needles.append(n)
        # If filtering removed everything but the peel had raw needles, keep the raw
        # set so we do not invent a false empty-gate always-run. (Should be rare.)
        if not needles and raw_needles:
            needles = list(raw_needles)
        rows.append((name, needles))

    ORDER.write_text("\n".join(peels) + "\n", encoding="utf-8")

    lines: list[str] = [
        "// @generated by scripts/gen-peel-prefilter.py — do not hand-edit.",
        "// Keyword prefilter needles extracted from each peel gate (OR-union).",
        "// Empty gates => always invoke. Skip is sound: never suppresses a peel that could hit.",
        "struct SpecializedPeel {",
        "    run: SpecializedPeelFn,",
        "    /// ASCII needles used in the peel keyword gate (may be empty).",
        "    gates: &'static [&'static str],",
        "}",
        "",
        "const PEELS: &[SpecializedPeel] = &[",
    ]
    for name, needles in rows:
        if needles:
            arr = ", ".join(rust_string(n) for n in needles)
            lines.append(f"    SpecializedPeel {{ run: {name}, gates: &[{arr}] }},")
        else:
            lines.append(f"    SpecializedPeel {{ run: {name}, gates: &[] }},")
    lines.append("];")
    lines.append("")

    OUT.write_text("\n".join(lines), encoding="utf-8")
    empty = sum(1 for _, n in rows if not n)
    unique = len({x for _, ns in rows for x in ns})
    print(
        f"wrote {OUT.relative_to(ROOT)} peels={len(rows)} empty_gates={empty} unique_needles={unique}"
    )


if __name__ == "__main__":
    main()
