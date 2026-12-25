"""併 main 後沿用原 PASS 判定（PROC-review-reuse-pump-speed 第 1 節，2026-12-24）。

只有下列條件**全部**成立才沿用，任一不成立或查詢失敗 → 不沿用（fail closed），照常開 review tab 重審：
  ① review 單的判定是 PASS（FAIL 不沿用），且它的 Head 是本 PR 的舊 head（pr_lib.ticket_head_verdict），並已成立（pr_lib.review_verdict）。
  ② 舊 head 是新 head 的祖先；舊..新之間每個 commit 都是合併 commit，且恰有一個親代在 origin/main 上（＝併入 main；沒有自寫 commit）。
  ③ 每個合併 commit 的 tree 等於 git 目前自動合併的結果（git merge-tree --write-tree 以同樣兩個親代重算後比 tree；有衝突或人工改動 → 重審）。
  ④ 原判定 Reply 區（不含「**備註**」區）沒有附帶條件（CONDITION_RE，例如「合併前須處理」「附帶條件」）。
沿用時：review 單末尾追加一行（舊 head、新 head、理由）、判定保存為新 head 的 PASS（pr_lib.record_verdict），patrol.log 記一行。
CI 不受影響：新 head 仍由 pr-merge.sh --check 驗 CI；只省審查。敏感路徑由使用者合併的規則不變（pr_lib.approval 仍依新 diff 分級）。
由 review_start.py 的 start() 在建立 review tab 之前呼叫（推進器與審查快速路徑都經過它）。
"""
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402

HEX40 = re.compile(r"[0-9a-f]{40}")
# ④ 附帶條件的寫法（命中 → 不沿用）。「條件」單字不列：一般審查文字常提「驗收條件」。
CONDITION_RE = re.compile(r"附帶|合併前|須處理|待處理|需先|前提")


def _merge_ok(ctx, c, main):
    """合併 commit c 是否符合②③ → "" 或不符合原因。"""
    rc, out, _ = ctx.git("rev-list", "--parents", "-n", "1", c)
    f = out.split()
    if rc or len(f) != 3:
        return "不是合併 commit（自寫 commit）"
    p1, p2 = f[1], f[2]
    on_main = []
    for p in (p1, p2):
        rc = ctx.git("merge-base", "--is-ancestor", p, main)[0]
        if rc not in (0, 1):
            return "查詢 origin/main 失敗"
        on_main.append(rc == 0)
    if on_main.count(True) != 1:
        return "兩個親代都不在 origin/main 上，或兩個都在（不是併入 main）"
    main_p, branch_p = (p1, p2) if on_main[0] else (p2, p1)
    rc, out, _ = ctx.git("merge-tree", "--write-tree", branch_p, main_p)
    if rc:
        return "自動合併有衝突（解過衝突）"
    lines = out.split()
    auto = lines[0] if lines else ""
    rc, tree, _ = ctx.git("rev-parse", f"{c}^{{tree}}")
    if rc or not auto or tree.strip() != auto:
        return "合併 tree 與自動合併不同（人工改動或夾帶改動）"
    return ""


def check(ctx, n, new, kind=None):
    """→ (沿用的舊 head, "")；不沿用 → ("", 原因)。kind == "batch"：一律不沿用（批次 PASS 覆蓋多任務逐任務 diff，沿用等效未定義；PR-793 review）。"""
    if kind == "batch":
        return "", "批次不沿用"
    h, v = L.ticket_head_verdict(ctx, n)
    if v != "PASS" or not HEX40.fullmatch(h or ""):   # ①
        return "", "原判定不是 PASS，或 Head 讀不出"
    old = h
    if old == new:
        return "", "新 head 與判定的 head 相同"
    if L.review_verdict(ctx, n, old) != "PASS":   # ①：判定須已成立（依據仍在）
        return "", "舊 head 的 PASS 判定未成立"
    m = CONDITION_RE.search(L.review_body(ctx, n) or "")   # 備註不算附帶條件
    if m:   # ④
        return "", f"原判定含附帶條件（{m.group(0)}）"
    if ctx.git("fetch", "-q", "origin", "main", timeout=120)[0]:
        return "", "fetch origin main 失敗"
    main = "refs/remotes/origin/main"
    if ctx.git("rev-parse", "--verify", "-q", f"{main}^{{commit}}")[0]:
        return "", "本機沒有 origin/main"
    if ctx.git("merge-base", "--is-ancestor", old, new)[0]:   # ②：舊 head 是新 head 的祖先（force push 改寫歷史 → 否）
        return "", "舊 head 不是新 head 的祖先（改寫歷史，或查詢失敗）"
    rc, out, _ = ctx.git("rev-list", "--reverse", f"{old}..{new}", f"^{main}")   # 已在 origin/main 上的 commit（併進來的 main 本身）不算
    cs = out.split()
    if rc or not cs:
        return "", "列不出舊..新之間的 commit"
    for c in cs:
        why = _merge_ok(ctx, c, main)   # ②③
        if why:
            return "", f"{c[:12]}：{why}"
    return old, ""


def apply(ctx, n, new, old):
    """沿用：review 單追加一行（不含「**Head：**」行，不影響判定解析）、保存新 head 的 PASS、patrol.log 記一行。"""
    with open(ctx.review_file(n), "a", encoding="utf-8") as f:
        f.write(f"\n**沿用判定：** 舊 head {old} 的 PASS 沿用於新 head {new}（新 head 只比舊 head 多併入 origin/main 的合併 commit，"
                "每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。\n")
    L.record_verdict(ctx, n, new, "PASS")
    ctx.log("review", f"沿用 PR #{n} 的 PASS：舊 head {old} → 新 head {new}（只併入 origin/main，未重審）")
