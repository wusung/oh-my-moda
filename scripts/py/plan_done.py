#!/usr/bin/env -S python3 -I
"""RELEASE-PLAN-vX.Y.Z-pm.md 規劃完成判定（lib-release.sh plan_review_done 一行呼叫；2026-12-17 由 awk 搬入，bash_lint）。

用法：plan_done.py <規劃單路徑>
最後一個 `## Reply` 區（``` 區塊與 > 引用以外）有 `**規劃完成：**` 行，或 `**規劃完成：<YYYY-MM-DD[ HH:MM[:SS]]>**` 寫法；粗體內其他文字（例：`**規劃完成：尚未**`）不算→ exit 0；否則 exit 1。
"""
import re
import sys

MARK = re.compile(r"^\s*(- )?\*\*規劃完成[：:]\s*(\d{4}-\d{2}-\d{2}([ T]\d{2}:\d{2}(:\d{2})?)?\s*)?\*\*")   # 冒號到結尾 ** 之間只允許空白或日期（PR #257 review：「**規劃完成：尚未…**」不得算完成）


def done(text):
    ok = None
    fence = False
    for line in text.splitlines():
        if line.startswith("## Reply"):
            ok, fence = False, False
            continue
        if ok is None:
            continue
        if line.startswith("```"):
            fence = not fence
            continue
        if not fence and not line.lstrip().startswith(">") and MARK.match(line):
            ok = True
    return bool(ok)


def main(argv):
    try:
        with open(argv[0], encoding="utf-8", errors="replace") as f:
            return 0 if done(f.read()) else 1
    except (OSError, IndexError):
        return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
