#!/usr/bin/env -S python3 -I
"""待正式線不等候選版最短間隔的交接單（release.sh release_line 一行呼叫；RELEASE-empty-rc，2026-12-23）。

起因：舊寫法只看檔案時間——比本線上一個 rc 新的 REGRESS-*-triage.md（任何線、已結案也算）就跳過 120 分鐘間隔；
rel-triage 在已結案的 REGRESS-e624086e2-triage.md 補寫結論，觸發了內容與 rc.17 相同的 v0.8.0-rc.18。

規則：修改時間晚於 --since（epoch 秒）的
  - handoff/RELEASE-fail-v<ver>-rc.*-triage.md（本線出版失敗單，照舊：結案後由 release.sh 歸檔）；
  - handoff/REGRESS-<hash>-triage.md，且 Reply 區沒有結案標記（close_marker.CLOSE_RE：Done／結案／作廢／取消／不需修／完成…），
    且屬於本線：<hash>（7 位以上）是某條待正式線 rc tag commit 的前綴 → 歸該線；都不是（或檔名沒有 hash）→ 歸最舊的待正式線
    （同 release.sh load_lines 對 REGRESS-<hash> 修正分支的歸線）。
用法：release_hot.py --dir <handoff> --ver <X.Y.Z> --since <epoch> --lines "<X.Y.Z> <rc commit…>\\n…"（待正式線，舊→新）
輸出：第一個符合的檔案路徑（沒有則空）；exit 0（參數錯誤 exit 2）。
"""
import argparse
import glob
import os
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
from close_marker import CLOSE_RE  # noqa: E402  結案標記單一定義

HASH_RE = re.compile(r"^REGRESS-([0-9a-f]{7,40})-")


def reply_text(path):
    """最後一個「## Reply」開頭的行之後的原文（同 pr_lib.reply_section）。"""
    try:
        text = Path(path).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""
    buf = []
    for line in text.splitlines():
        if line.startswith("## Reply"):
            buf = []
            continue
        buf.append(line)
    return "\n".join(buf)


def parse_lines(s):
    out = []
    for ln in (s or "").splitlines():
        f = ln.split()
        if f:
            out.append((f[0], f[1:]))
    return out


def line_of(name, lines):
    m = HASH_RE.match(name)
    if m:
        h = m.group(1)
        for v, commits in lines:
            if any(c.startswith(h) for c in commits):
                return v
    return lines[0][0] if lines else None


def newer(path, since):
    try:
        return os.stat(path).st_mtime > since
    except OSError:
        return False


def hot(hdir, ver, since, lines):
    for p in sorted(glob.glob(os.path.join(glob.escape(hdir), f"RELEASE-fail-v{glob.escape(ver)}-rc.*-triage.md"))):
        if newer(p, since):
            return p
    for p in sorted(glob.glob(os.path.join(glob.escape(hdir), "REGRESS-*-triage.md"))):
        if not newer(p, since) or line_of(os.path.basename(p), lines) != ver:
            continue
        if CLOSE_RE.search(reply_text(p)):
            continue
        return p
    return ""


def main(argv):
    ap = argparse.ArgumentParser(prog="release_hot.py")
    ap.add_argument("--dir", required=True)
    ap.add_argument("--ver", required=True)
    ap.add_argument("--since", required=True, type=float)
    ap.add_argument("--lines", default="")
    a = ap.parse_args(argv)
    r = hot(a.dir, a.ver, a.since, parse_lines(a.lines))
    if r:
        print(r)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
