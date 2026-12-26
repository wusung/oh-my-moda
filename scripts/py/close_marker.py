#!/usr/bin/env -S python3 -I
"""交接單 Reply 區結案標記的單一定義（work_audit.py、rel_start.py、lead_nudge.py import；lib-roles.sh blk_closed 一行呼叫）。

兩組：
  BASE_RE   粗體行首 Done／結案／作廢／取消／不需修／完成（blk_closed、lead_nudge 的輪數上限單；不含程序專用標記）。
  CLOSE_RE  BASE＋規劃完成（規則 1e）／裁決完成（10b）／釐清完成（needs_clarify）／收尾完成（PR-<n>-done-platform，與 pr_pump 一致）：work_audit、rel_start 的一般交接單。
          （2026-12-21：platform 寫 `**收尾完成：…**`，pr_pump 停止提醒但 work_audit 不認，7 張已完成的收尾單整天被升級 coordinator）
「完成」只認後接 `：`、`:`、`（` 或 `**`（`**完成：** 18:37`、`**完成**：PR #525`）；`**完成度：**`、`**完成標準：**`、
`**完成證據：**` 等進度／說明欄位不算（2026-12-20：platform／swe 以 `**完成：**` 結案，work_audit 不認，
USAGE-v0.9.0-rc.1-platform 等已完成的單一直被判 STALE／升級 coordinator）。
位置：粗體在行首；或在清單項目開頭、句號之後（`- **Done：** x`、`- 核對完成。**Done：** x`），這兩種只認 Done／結案／作廢／取消／不需修——
「完成」在清單裡多半是逐項進度（2026-12-27：lead 一律寫成 `- …。**Done：** …`，稽核不認，同一批已結案的單每輪被判 STALE，lead 重複回覆 9～13 次）。
lib-roles.sh blk_closed 第一行既有的 grep -P（bash_lint 禁改）保留，其後一行呼叫本檔 `base` 補上 BASE_RE。

用法：close_marker.py base|close < 文字    stdin 任一行符合 → exit 0，否則 exit 1（呼叫端先取 Reply 區）。
"""
import re
import sys

_BASE = r"Done|結案|作廢|取消|不需修|完成(?=[：:（]|\*\*)"
# 清單項目開頭或句號之後；引用（> 開頭）不算
_INLINE = r"^[ \t]*(?!>)(?:[-*][ \t]+|[^\n]*。[ \t]*)\*\*(?:Done|結案|作廢|取消|不需修)[^*\n]*\*\*"
BASE_RE = re.compile(rf"^\s*\*\*(?:{_BASE})[^*]*\*\*|{_INLINE}", re.M)
CLOSE_RE = re.compile(rf"{_INLINE}|^\s*\*\*(?:{_BASE}|規劃完成|裁決完成|釐清完成|收尾完成)[^*]*\*\*", re.M)


def main(argv):
    if len(argv) != 2 or argv[1] not in ("base", "close"):
        print("用法：close_marker.py base|close < 文字", file=sys.stderr)
        return 2
    rx = BASE_RE if argv[1] == "base" else CLOSE_RE
    return 0 if rx.search(sys.stdin.read()) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
