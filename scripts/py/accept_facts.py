#!/usr/bin/env -S python3 -I
"""推進器規則 6 逐 ID 事實的批次查詢：backlog 狀態＋驗收檔是否仍有效（PUMP-perf 2026-12-24）。

起因：規則 6 對 qa_gate order 的每個 ID（約 400 個）各呼叫一次 lib-roles.sh backlog_status（rg），Done／Deployed 的 ID（約 150 個）
  再各呼叫一次 accepted（git cat-file＋python acc_stale.py，每次重跑 main 全歷史 git log），一輪 180～550 秒。
  本檔一個程序算完全部 ID，pump.sh 讀入陣列後迴圈照舊；陣列沒有的 ID 退回原函式。

輸出每個 ID 一行「<ID>\\t<backlog 狀態>\\t<驗收>」：
  backlog 狀態：與 lib-roles.sh backlog_status 相同（同一 regex 逐行比對、取第一個符合的列；`^\\|\\s*<ID>\\s*\\|(?:[^|]*\\|){1,2}?\\s*<狀態>(?=\\s*\\|)`，
    狀態依序 Pending-Impact|Pending|In Progress|Deployed|Done|Redo|Verified）；找不到 → 空。
  驗收：只對狀態 Done／Deployed 的 ID 計算，＝acc_stale.py plan 的判定（fresh＝有驗收檔且未過期、stale＝過期、none＝main 上沒有驗收檔；
    同一程序內共用 git 查詢，acc_stale.MemoCtx；驗收檔的 git log 以 .pump/acc-log-cache.json 增量快取，path_log_cache.py）；其他狀態 → 空。pump.sh：fresh → accepted 成立、stale → 不成立、其餘退回 accepted（on_main 先判）。

用法：accept_facts.py --root R --backlog <backlog.md> [--cache <快取檔>] <ID…>   exit 0（backlog 讀不到 → 狀態全空）
  --cache 預設 <R>/docs/coordination/.pump/acc-log-cache.json（測試與唯讀量測改指到別處）。
"""
import os
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import acc_stale as A  # noqa: E402

STATUS = "Pending-Impact|Pending|In Progress|Deployed|Done|Redo|Verified"


def statuses(text, ids):
    """→ {ID: 狀態或 ""}（同 backlog_status：ID 照字面內插 regex，逐行、第一個符合者）。
    regex 開頭 `^\|\s*<ID>\s*\|` 要求第一欄去空白後恰為 ID：先依第一欄分組，只對同 ID 的列跑完整 regex。"""
    rows = {}
    for ln in text.split("\n"):
        cell = ln[1:].split("|", 1) if ln.startswith("|") else []
        if len(cell) == 2:
            rows.setdefault(cell[0].strip(), []).append(ln)
    out = {}
    for i in ids:
        pat = re.compile(r"^\|\s*" + i + r"\s*\|(?:[^|]*\|){1,2}?\s*(" + STATUS + r")(?=\s*\|)")
        out[i] = next((m.group(1) for ln in rows.get(i, []) for m in [pat.search(ln)] if m), "")
    return out


def main(argv):
    if len(argv) < 4 or argv[0] != "--root" or argv[2] != "--backlog":
        print("用法：accept_facts.py --root R --backlog <backlog.md> [--cache <快取檔>] <ID…>", file=sys.stderr)
        return 2
    cache = os.path.join(argv[1], "docs", "coordination", ".pump", "acc-log-cache.json")
    if argv[4:5] == ["--cache"] and len(argv) >= 6:
        cache, argv = argv[5], argv[:4] + argv[6:]
    root, ids = argv[1], list(dict.fromkeys(i for i in argv[4:] if A.ID_RE.match(i)))
    try:
        text = Path(argv[3]).read_text(encoding="utf-8", errors="replace")
    except OSError:
        text = ""
    st, ctx = statuses(text, ids), A.MemoCtx(root, cache)
    for i in ids:
        acc = A.check(ctx, i)[0] if st[i] in ("Done", "Deployed") else ""
        print(f"{i}\t{st[i]}\t{acc}", flush=True)
    ctx.paths.save()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
