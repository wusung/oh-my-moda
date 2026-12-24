#!/usr/bin/env -S python3 -I
"""列出 CI 測試輸出中的「略過／SKIPPED」行（ci.yml build-test「skipped tests」步驟；只用標準庫；exit 一律 0，不擋 CI）。

背景（2026-12-23，handoff/CI-bubblewrap-coordinator.md）：缺 bwrap／tmux 時，sa093_sandbox_fs、sa210_fixed_bar 等測試只印
「SKIPPED…」或「SKIP…」到 stderr 就結束、仍計為通過；nextest 不顯示通過測試的輸出，所以在 log 看不到漏跑。
ci.yml 以 tool config（`--tool-config-file ommd-ci:<檔>`）開 nextest JUnit 報告並存通過測試的輸出（store-success-output），
本腳本讀該 JUnit XML 的 system-out／system-err，加上「cargo test」步驟的 log（doctest 段），列出命中的測試與行。

命中規則（逐行）：去掉前導空白後以 `SKIP`（含 SKIPPED）或 `略過` 開頭，或行內出現 `SKIPPED`。
  產品碼自己的警告（例：`[mcp] 略過 …`、`warning: …；已略過`）不在行首，不算。

用法：ci_test_skips.py [--junit <junit.xml>] [--log <test.log>] [--max <行數，預設 200>]
輸出：每個命中測試一行「SKIP <binary-id> <測試名>：<第一個命中行>」（同一測試多行時附「（另 N 行）」）；
最後一行：`TEST SKIPS <n> 個測試、<m> 行（檔：<binary-id…>）` 或 `TEST SKIPS 0`；讀不到檔印 `TEST SKIPS ? <原因>`。
"""
import argparse
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

HIT = re.compile(r"^\s*(SKIP|略過)|SKIPPED")


def _clip(s, k=200):
    s = "".join(c if c.isprintable() else " " for c in s).strip()
    return s if len(s) <= k else s[:k] + "…"


def junit_hits(path):
    """回傳 [(binary_id, test, [行…])]；testcase 的 classname＝binary-id、name＝測試名。"""
    out = []
    for tc in ET.parse(path).getroot().iter("testcase"):
        lines = []
        for tag in ("system-out", "system-err"):
            for el in tc.findall(tag):
                lines += [ln for ln in (el.text or "").splitlines() if HIT.search(ln)]
        if lines:
            out.append((tc.get("classname") or "?", tc.get("name") or "?", lines))
    return out


def log_hits(path):
    """test.log 的 doctest 段（`ommd-ci: doctest` 之後）：doctest 輸出不在 JUnit 內。nextest 段已由 JUnit 涵蓋，不重複計。"""
    lines, on = [], False
    for ln in Path(path).read_text(encoding="utf-8", errors="replace").splitlines():
        if ln.startswith("ommd-ci: doctest"):
            on = True
        elif ln.startswith("ommd-ci: end"):
            on = False
        elif on and HIT.search(ln):
            lines.append(ln)
    return [("doctest", "-", lines)] if lines else []


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--junit")
    ap.add_argument("--log")
    ap.add_argument("--max", type=int, default=200)
    a = ap.parse_args(argv)
    hits, missing = [], []
    for kind, p, fn in (("junit", a.junit, junit_hits), ("log", a.log, log_hits)):
        if not p:
            continue
        try:
            hits += fn(p)
        except (OSError, ET.ParseError) as e:
            missing.append(f"{kind} {type(e).__name__}")
    shown = 0
    for bid, name, lines in hits:
        if shown >= a.max:
            print(f"…（其餘 {len(hits) - shown} 個測試未列出）")
            break
        more = f"（另 {len(lines) - 1} 行）" if len(lines) > 1 else ""
        print(f"SKIP {_clip(bid, 80)} {_clip(name, 120)}：{_clip(lines[0])}{more}")
        shown += 1
    if missing and not hits:
        print(f"TEST SKIPS ? 讀不到：{', '.join(missing)}")
        return 0
    if not hits:
        print("TEST SKIPS 0")
        return 0
    files = sorted({bid for bid, _, _ in hits})
    print(f"TEST SKIPS {len(hits)} 個測試、{sum(len(x[2]) for x in hits)} 行（檔：{_clip(' '.join(files), 400)}）"
          + (f"；讀不到：{', '.join(missing)}" if missing else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main())
