#!/usr/bin/env -S python3 -I
"""每日 Done 稽核（scripts/done-audit.sh）：lead 已裁決維持 Done 的 ❌ 不再計入（2026-12-23 DONE-AUDIT-release-lines）。

起因：lead 逐項裁決後（docs/coordination/done-audit-decisions-*.md）同一批 ❌ 每天重列、每天通知 lead。

裁決檔（main 上 docs/coordination/done-audit-decisions-*.md）：
  - 維持 Done 的 ID：表格中標題為「ID」那一欄列的 ID（`SA-064(已改)`、`~~…~~` 刪除線不算），標題含「改回」的段落不算；
    以及含「維持 Done」、以 ID 開頭的非表格行（例「SA-221 只有 ⑦ ❌，…維持 Done。」）。
  - 裁決對象：檔內「對象：…done-audit.md（<日期 時間>，…）」→ main 上 docs/coordination/done-audit.md 歷次版本中，
    標題含該時間者；找不到時改用該裁決檔首次 commit 時的 done-audit.md。該版表格中該 ID 的 ❌ 欄位（①～⑦）＝已裁決的組合。
判定：目前 ❌ 欄位非空，且是某份裁決已裁決組合的子集（❌ 減少不重列；新增了任何 ❌ 欄位即重列）→ 已裁決。

用法：done_decided.py --root R <ID> <c1> … <c7>   （c＝done-audit.sh 的 0／非 0；非 0＝❌）
  已裁決 → 印「已裁決維持 Done（<裁決檔名>）」exit 0；否則不印、exit 1。
"""
import argparse
import os
import re
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import pr_lib as L  # noqa: E402

AUDIT = "docs/coordination/done-audit.md"
DEC_DIR = "docs/coordination"
DEC_RE = re.compile(r"done-audit-decisions-.*\.md")
ID_RE = re.compile(r"(?<![\w-])([A-Z]+-\d+[a-z]?)(?![\w-])")
TARGET_RE = re.compile(r"對象[：:].*?done-audit\.md（(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2})")
KEEP_LINE_RE = re.compile(r"^([A-Z]+-\d+[a-z]?)\s.*維持 Done")


def cells(line):
    return [c.strip() for c in line.strip().strip("|").split("|")]


def decided_ids(text):
    """裁決檔 → 維持 Done 的 ID 集合。"""
    out, skip, col = set(), False, None
    for ln in text.splitlines():
        if ln.startswith("#"):
            skip, col = "改回" in ln, None
            continue
        if not ln.lstrip().startswith("|"):
            col = None
            m = KEEP_LINE_RE.match(ln.strip())
            if m and not skip:
                out.add(m.group(1))
            continue
        cs = cells(ln)
        if col is None:
            col = cs.index("ID") if "ID" in cs else -1
            continue
        if skip or col < 0 or col >= len(cs) or set(cs[col]) <= set("-: "):
            continue
        cell = re.sub(r"~~.*?~~", "", cs[col])
        cell = re.sub(r"([A-Z]+-\d+[a-z]?)\s*[(（]已改[)）]", "", cell)
        out |= set(ID_RE.findall(cell))
    return out


def audit_rows(text):
    """done-audit.md → {ID: ❌ 欄位集合（1～7）}。"""
    out = {}
    for ln in text.splitlines():
        cs = cells(ln) if ln.startswith("| ") else []
        m = ID_RE.match(cs[0]) if len(cs) >= 8 else None   # ID 欄可帶「（已裁決…）」附註
        if m:
            out[m.group(1)] = {k for k in range(1, 8) if cs[k].startswith("❌")}
    return out


class Decisions:
    def __init__(self, ctx):
        self.ctx = ctx
        self._audits = None

    def show(self, rev, path):
        rc, o, _ = self.ctx.git("show", f"{rev}:{path}")
        return o if rc == 0 else None

    def audits(self):
        if self._audits is None:
            rc, o, _ = self.ctx.git("log", "main", "--format=%H", "--", AUDIT)
            self._audits = o.split() if rc == 0 else []
        return self._audits

    def target(self, name, text):
        """裁決檔對應的稽核報告內容；找不到 → None。"""
        m = TARGET_RE.search(text)
        if m:
            for c in self.audits():
                t = self.show(c, AUDIT)
                if t and m.group(1) in t.split("\n", 1)[0]:
                    return t
        rc, o, _ = self.ctx.git("log", "main", "--diff-filter=A", "--format=%H", "--", f"{DEC_DIR}/{name}")
        first = o.split()[-1] if rc == 0 and o.split() else None
        return self.show(first, AUDIT) if first else None

    def files(self):
        rc, o, _ = self.ctx.git("ls-tree", "--name-only", f"main:{DEC_DIR}")
        return sorted(n for n in (o.split() if rc == 0 else []) if DEC_RE.fullmatch(n))

    def decided(self, i):
        """→ [(裁決檔名, 已裁決 ❌ 集合)]。"""
        out = []
        for n in self.files():
            text = self.show("main", f"{DEC_DIR}/{n}") or ""
            if i not in decided_ids(text):
                continue
            t = self.target(n, text)
            s = audit_rows(t).get(i) if t else None
            if s:
                out.append((n, s))
        return out


def check(ctx, i, bad):
    """bad：目前 ❌ 欄位集合 → 裁決檔名或 None。"""
    if not bad:
        return None
    for n, s in Decisions(ctx).decided(i):
        if bad <= s:
            return n
    return None


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("task_id")
    ap.add_argument("codes", nargs=7)
    a = ap.parse_args(argv)
    bad = {k + 1 for k, c in enumerate(a.codes) if c != "0"}
    n = check(L.Ctx(a.root), a.task_id, bad)
    if n:
        print(f"已裁決維持 Done（{n}）")
    return 0 if n else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
