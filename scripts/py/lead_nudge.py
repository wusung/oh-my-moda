#!/usr/bin/env -S python3 -I
"""推進器規則 2 decide 階段：swe 回報「無變更，請 lead 裁決」時給 lead 的訊息（2026-12-14，使用者：「要有自動機制去觸發處理。不是人工查」）。

起因：swe-20261316（SA-216）在派工單 ## Reply 寫「已在 main 完整實作、無額外變更、請 Lead 裁決」，分支 0 commit；
推進器仍依 dev「尚無 commit」每 10 分鐘催 swe 改程式碼（patrol.log 18:02～19:12 `swe-swe-20261316-dev → wD:p04` 7 次），
swe 名額 2/2 被佔，規則 3 只在名額有空時推 lead（lead-spawn），lead 停在 done 請示「是否重派」也沒人推。

用法：lead_nudge.py --root R decide <swe label> <Task ID> [<backlog Pending 數>]
  印一行給 lead 的訊息：結案或重派該任務、關 swe tab 釋放名額，並依 backlog 優先序自行派排隊工作（AGENTS.md：派工 lead 自決，不請示）。
  排隊工作：handoff/*-round-limit-lead.md（停在輪數上限等 lead 裁決者；自動續做中或已有綁 head 的有效裁決〔pr_lib.round_waiting False〕與 Reply 已寫 Done／結案／作廢／取消／不需修／完成者不列）、比 PR 紀錄新的 *-verify-fail.md（等名額的修正）。
"""
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402
from close_marker import BASE_RE  # noqa: E402

SHOW = 8   # 訊息最多列幾個排隊 Task ID
CLOSED_RE = BASE_RE   # Reply 已結（close_marker 單一定義；不含裁決完成等程序標記）


def queued(ctx):
    """→ (輪數上限單的 Task ID, 等名額修正的 Task ID)，皆依檔案時間由舊到新。"""
    hd = ctx.handoff

    def mt(p):
        try:
            return p.stat().st_mtime
        except OSError:
            return None

    def waiting(p):   # 自動續做中（2026-12-16，pr_lib.round_waiting）→ 推進器自己開 swe，不列給 lead
        try:
            return L.round_waiting(p.read_text(encoding="utf-8", errors="replace"))
        except OSError:
            return False

    rl = sorted((p for p in hd.glob("*-round-limit-lead.md") if p.is_file() and not CLOSED_RE.search(L.reply_section(p) or "") and waiting(p)),
                key=lambda p: mt(p) or 0)
    vf = []
    for p in sorted((p for p in hd.glob("*-verify-fail.md") if p.is_file()), key=lambda p: mt(p) or 0):
        tid = p.name[:-len("-verify-fail.md")]
        mr = mt(hd / f"{tid}-merge-platform.md")
        if mr is not None and (mt(p) or 0) > mr:
            vf.append(tid)
    return [p.name[:-len("-round-limit-lead.md")] for p in rl], vf


def decide_msg(ctx, label, tid, pending="?"):
    h = ctx.handoff / f"{tid}-{label}.md"
    rl, vf = queued(ctx)
    lst = lambda xs: "、".join(xs[:SHOW]) + (f" 等 {len(xs)} 個" if len(xs) > SHOW else "") if xs else "無"   # noqa: E731
    return (f"推進器（事實核對）：{label} 回報 {tid} 無變更、請 lead 裁決（{h} 的 ## Reply），分支相對 main 0 個 commit、無未提交改動，"
            f"推進器已停止催 swe。請：1) 核對後結案（backlog 狀態、該單 ## Reply 寫「**結案：**…」）或重派；2) herdr tab close 關 {label} 的 tab 釋放 swe 名額"
            f"（worktree 交 wt-cleanup）；3) 依 backlog 優先序自行派排隊工作——輪數上限單：{lst(rl)}；等名額的修正：{lst(vf)}；backlog Pending={pending}。"
            "派工排序與技術裁決由 lead 自決（AGENTS.md 產品原則），不要請示使用者或 coordinator。")


def main(argv):
    if len(argv) >= 5 and argv[0] == "--root" and argv[2] == "decide":
        print(decide_msg(L.Ctx(argv[1]), argv[3], argv[4], argv[5] if len(argv) > 5 else "?"))
        return 0
    print("用法：lead_nudge.py --root R decide <swe label> <Task ID> [<backlog Pending 數>]", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
