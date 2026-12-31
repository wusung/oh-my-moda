"""PR 流程共用（pr_merge.py、review_start.py、pr_pump.py；lib-roles.sh 的 pr_review_*／pr_pick／pr_state_cleanup／review_running 以一行呼叫本檔 CLI）。

只用標準庫；外部指令一律陣列、不經 shell。ROOT 由呼叫端以 --root 傳入（bash 端是 lib-roles.sh 的 $ROOT；測試沙盒改指向假 repo）。
CLI（lib-roles.sh 用）：
  pr_lib.py --root R verdict <n> <head>     → PASS｜FAIL｜（空）
  pr_lib.py --root R lines <n>              → 比對用的 Reply 區行
  pr_lib.py --root R pick <gh json> <sha>   → 有效批次 PR 的 JSON（沒有→空）
  pr_lib.py --root R cleanup <n> <分支>     → 清狀態檔
  pr_lib.py --root R review-running         → exit 0（沒有空位：分頁數 ≥ REVIEW_CAP，或狀態不明）／1（還有空位）
  pr_lib.py --root R approval <登記目錄> <n> <head> <REQUIRES-USER 路徑（空白分隔，可空）> <PRLAND_REVIEW（1 或空）> <merge-base> [<pr-land 模式 run|check>]
                                            → pr-land.sh 的核准判定（見 approval）：`OK review` | `WAIT <原因>`；模式 run 才寫舊登記的 log 標記
  pr_lib.py --root R land-fail-msg <n> <head> <原因>   → pr-land.sh 的 FAIL 通知文字
  pr_lib.py --root R premerge <n> <head> <登記目錄> <REQUIRES-USER> <PRLAND_REVIEW> <merge-base> <模式> <先前核准結果>
                                            → pr-land.sh 合併前重新驗證：OK（exit 0）| WAIT／ERROR <原因>（exit 1）
  pr_lib.py --root R handoff-filter <路徑…>  → 推進器規則 11：去掉與開工紀錄對不上的 handoff/PR-<n>-review.md
  pr_lib.py --root R persist <n> <head>     → 判定成立就保存（record_verdict）並印出 PASS｜FAIL｜（空）
  pr_lib.py is-platform                     → exit 0：呼叫者在 platform tab 的 pane 內（platform_pane；git-guard 規則 d 用）；否則 1
task PR（PR-PER-TASK，使用者 2026-12-09「platform 合併工作應該是單純呼 gh merge」）：swe 的任務分支 `<TaskID>-…`（is_task_branch）各開一張 PR；
  出版線修正分支（RELEASE-v<X.Y.Z>-…、REGRESS-…、INTEGRATE-…、FIX-…、DEVELOP-…；is_fix_branch，類別 fix）也以 task_pr.py 開 PR 進 main（2026-12-10 C1）。
  兩者合稱「變更分支」（is_change_branch）：pr_merge.py／pr_pump.py／review_start.py／task_pr.py／migrate_merge_tickets.py／work_audit.py 共用本檔的
  branch_kind、task_rid、task_record、record_rid、verify_fail_of、worktree_list、worktree_of、own_task_pr、parse_pr_url、main_root、delete_remote_if、sync_main。
  pr_lib.py push-kind <分支>（不需 --root）：push-remote.sh --branch 的分支類別 批次｜PR｜出版（一行呼叫）。
"""
import fcntl
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))   # -I 不含腳本目錄：同目錄的 pr_policy、review_state
import review_state  # noqa: E402  審查分頁狀態檔（.review-started 多筆格式）

WS = "wD"
COORD_PANE = "wD:p12"
PM_PANE = "wD:pW"
SA_PANE = "wD:p18"
TRIAGE_PANE = "wD:pF8"
LEAD_PANE = "wD:pT"
PLAT_PANE = "wD:pZ"
# 出版專用臨時角色（使用者 2026-12-10：獨立資源、用完即關）：不是 pane，是 tab label；推進器 push 遇到 rel-* 改呼叫 rel_start.py（找 tab／開 tab）
REL_TRIAGE = "rel-triage"
REL_PM = "rel-pm"
REL_CAP = 2                    # rel-swe-<n> 上限（同 lib-roles.sh REL_CAP；不計入 swe CAP）
TASK_RE = r"[A-Z]+-[A-Za-z0-9]+[a-z]?"
BATCH_RE = re.compile(r"^batch-[0-9]{8}-[0-9]{4}$")
PR_RE = re.compile(r"^pr/[a-z0-9][a-z0-9._-]{0,60}$")   # 同 lib-batch.sh PR_RE
# 任務分支（swe 的 <TaskID>-<label>；main_merges.py（lib-release.sh batch_merges）的 task 分類同一套判定）
TASK_BR_RE = re.compile(r"^[A-Z]+-[A-Za-z0-9]+[a-z]?-[A-Za-z0-9._-]{1,80}$")
# 出版線修正分支（2026-12-10 A5／C1）：不是 task 分支；以 task_pr.py 開 PR（類別 fix）。REGRESS-<hash>- 不論 hash 長相一律算修正分支
#   （舊判定：REGRESS-1234567-x 合 TASK_BR_RE 而被當成 task、REGRESS-37237a7-x 不合，依 hash 長相不一致）。
FIX_PREFIX_RE = re.compile(r"^(RELEASE-v|REGRESS-|INTEGRATE-|FIX-|DEVELOP-)")
FIX_BR_RE = re.compile(r"^(RELEASE-v[0-9]+\.[0-9]+\.[0-9]+|REGRESS|INTEGRATE|FIX|DEVELOP)-[A-Za-z0-9._-]{1,100}$")
BACKPORT_RE = re.compile(r"-backport-v[0-9]")   # backport 分支在出版線上（backport-register.sh），不進 main
REL_PUSH_RE = re.compile(r"^(release|hotfix)/v[0-9]+\.[0-9]+\.[0-9]+$")   # 同 lib-batch.sh REL_RE
# 與 lib-roles.sh REVIEW_FMT 相同（tests/test_pr_lib.py 比對兩者）
_FMT_HEAD = "「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；"
_FMT_FAIL = {
    "batch": ("FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」"
              "（沒問題的任務不列，摘要寫成一般段落、不用清單符號）"),
    "pr": ("FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」"
           "（沒問題的不列，摘要寫成一般段落、不用清單符號）"),
}
# 判定標準（2026-12-25 PROC-review-bar-model）：只有下列才 FAIL；其餘寫進「**備註：**」區並判 PASS。
_FMT_NOTE = ("判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、"
             "違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、"
             "推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證"
             "（含交接單與同號的多個 REQ 檔）。")


def review_fmt(kind="batch"):
    """review 單的判定格式說明（batch／task：清單以 Task ID 開頭；pr：以檔案開頭）。"""
    return _FMT_HEAD + _FMT_FAIL["batch" if kind == "task" else kind] + "；" + _FMT_NOTE


def is_task_branch(b):
    """task PR 的 head 分支：<TaskID>-…（TASK_BR_RE）。不算：swe-ommd 試跑（*-swe-ommd，成果不進系統）、backport（*-backport-v…）、
    出版線修正分支（FIX_PREFIX_RE：RELEASE-v／REGRESS-／INTEGRATE-／FIX-／DEVELOP-，即使形狀像 <TaskID>-…）。"""
    b = b or ""
    return bool(TASK_BR_RE.match(b)) and not b.endswith("-swe-ommd") and not FIX_PREFIX_RE.match(b) and not BACKPORT_RE.search(b)


def is_fix_branch(b):
    """出版線修正分支（類別 fix）：FIX_BR_RE，backport 除外。"""
    b = b or ""
    return bool(FIX_BR_RE.match(b)) and not BACKPORT_RE.search(b)


def is_rel_branch(b):
    """出版線修正（交 rel-triage／rel-pm）：RELEASE-v*、REGRESS-*、*-backport-v*。"""
    return bool(re.match(r"^(RELEASE-v|REGRESS-)", b or "")) or bool(BACKPORT_RE.search(b or ""))


def is_change_branch(b):
    """task_pr.py 可開 PR 的分支：task 或 fix。"""
    return is_task_branch(b) or is_fix_branch(b)


SWE_SUFFIX_RE = re.compile(r"-(rel-)?swe-[0-9]+$")


def task_id(b):
    """分支的 Task ID：結尾是 -(rel-)swe-<數字> → 去掉這段（只去結尾一段：SA-200-swe-1121 → SA-200、
    SA-206-swe-ommd-task-mismatch-defect-swe-20261291 → SA-206-swe-ommd-task-mismatch-defect；原取開頭 TASK_RE 誤得 SA-206，
    2026-12-13 swe-20261291 tab 未被收）；否則取開頭 TASK_RE（SA-200-coord → SA-200）；不符 → ""。"""
    b = b or ""
    m = re.match(rf"^({TASK_RE})-", b)
    if not m:
        return ""
    t = SWE_SUFFIX_RE.sub("", b)
    return t if t != b and re.match(rf"^{TASK_RE}(-|$)", t) else m.group(1)


def branch_kind(b):
    """batch｜pr｜task｜""（pr_merge.py、review_start.py、pr_pump.py 共用）。"""
    if BATCH_RE.match(b or ""):
        return "batch"
    if PR_RE.match(b or ""):
        return "pr"
    if is_task_branch(b):
        return "task"
    return "fix" if is_fix_branch(b) else ""


def push_kind(b):
    """push-remote.sh --branch 的分支類別：PR（pr/*、task、fix：只由 pr-open.sh／task_pr.py 以 OMMD_PR_PUSH=1 推）｜出版（release/v*、hotfix/v*）｜批次（其他，由 push-remote.sh 再驗格式）。"""
    if PR_RE.match(b or "") or is_change_branch(b):
        return "PR"
    return "出版" if REL_PUSH_RE.match(b or "") else "批次"


def task_rid(b):
    """變更分支的紀錄 ID：task → Task ID（SA-200-swe-1 → SA-200）；fix → 分支名本身；其他 → ""。"""
    if is_task_branch(b):
        return task_id(b)
    return b if is_fix_branch(b) else ""


REVIEW_FMT = review_fmt("batch")


class Ctx:
    def __init__(self, root):
        self.root = Path(root)
        self.coord = self.root / "docs" / "coordination"
        self.handoff = self.root / "handoff"
        self.rs = "oh-my-moda"
        self.sa_dir = self.root / self.rs / "docs" / "requirements" / "sa"
        self.log_file = self.coord / "patrol.log"
        self.review_rec = self.coord / ".review-started"
        self.pump_dir = self.coord / ".pump"

    def log(self, tag, msg):
        try:
            self.coord.mkdir(parents=True, exist_ok=True)
            with open(self.log_file, "a", encoding="utf-8") as f:
                f.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')} [{tag}] {msg}\n")
        except OSError:
            pass

    def git(self, *args, timeout=120, input=None):
        return run(["git", "-C", str(self.root), "-c", "core.quotePath=false", *args], timeout=timeout, input=input)

    def review_file(self, n):
        return self.handoff / f"PR-{n}-review.md"


def run(cmd, timeout=120, input=None, cwd=None, env=None):
    """回傳 (returncode, stdout, stderr)；找不到指令 127、逾時 124。env：在目前環境上追加的變數。"""
    try:
        p = subprocess.run(cmd, capture_output=True, text=True, errors="replace", timeout=timeout,
                           input=input, cwd=cwd, check=False, env={**os.environ, **env} if env else None)
    except FileNotFoundError as e:
        return 127, "", str(e)
    except subprocess.TimeoutExpired:
        return 124, "", f"逾時 {timeout}s"
    except OSError as e:
        return 126, "", str(e)
    return p.returncode, p.stdout, p.stderr


def state_key(branch):
    """狀態檔名用：pr/<slug> 的 / 換成 _（batch-<id> 不變，沿用既有檔名）。"""
    return branch.replace("/", "_")


RECORD_BRANCH_RE = re.compile(r"^\*\*分支(?:：|:)\*\*\s*`?([^`\s]+)`?\s*$", re.M)


def task_record(ctx, branch):
    """任務分支的 PR 紀錄（task_pr.py 寫的 handoff/<ID>-merge-platform.md，沿用合併單檔名供推進器狀態機判讀）。
    先看 handoff/<task_rid>-merge-platform.md（「**分支：**」欄＝branch），再掃其他紀錄（swe-fix 以分支名為 ID 的單）；都沒有 → 預設路徑。
    fix 分支：先 handoff/<分支>-merge-platform.md，再由長到短看分支的前綴 ID（task_pr.py open <ID> 的 <ID> 可比分支短：lead 以 FIX-x 為
    Task ID 派 swe → 分支 FIX-x-swe-<n>、紀錄 FIX-x-merge-platform.md；2026-12-19 PR #364 退回檔誤寫成 <分支>-verify-fail.md，規則 10 沒開 swe）。"""
    tid = task_rid(branch)
    first = ctx.handoff / f"{tid}-merge-platform.md"
    if is_task_branch(branch):
        cands = [first] + sorted(p for p in ctx.handoff.glob(f"{tid}-*-merge-platform.md"))
    else:
        parts = branch.split("-")
        cands = [first] + [ctx.handoff / f"{'-'.join(parts[:i])}-merge-platform.md" for i in range(len(parts) - 1, 1, -1)]
    for p in cands:
        try:
            m = RECORD_BRANCH_RE.search(p.read_text(encoding="utf-8", errors="replace"))
        except OSError:
            continue
        if m and m.group(1) == branch:
            return p
    return first


# 單一 task PR 暫緩合併（2026-12-23 PR-HOLD；規則正本 reference/lifecycle.md）：PR 紀錄有「**暫緩合併：** <理由與解除條件>」行
#   → 照常 merge-guard／review／CI，但 pr_merge.py 回 PR WAIT … 暫緩合併（不合併、不推 platform）；寫入者（PM 裁決或 lead）移除該行後下一輪照常合併。
HOLD_RE = re.compile(r"(?m)^\*\*暫緩合併(?:：|:)\*\*[ \t]*(\S[^\n]*)$")


def hold_line(text):
    """文字中最後一個「**暫緩合併：**」行的內容（理由與解除條件）；沒有 → ""。"""
    ms = HOLD_RE.findall(text or "")
    return ms[-1].strip() if ms else ""


def merge_hold(ctx, branch):
    """變更分支的 PR 紀錄（task_record）是否暫緩合併 → 理由；沒有紀錄或沒有該行 → ""。"""
    try:
        return hold_line(task_record(ctx, branch).read_text(encoding="utf-8", errors="replace"))
    except OSError:
        return ""


def record_rid(ctx, branch):
    """變更分支的紀錄 ID（退回檔、收尾報告用）：task → task_rid；fix → PR 紀錄檔名的 ID（task_record，可比分支短）。"""
    return task_record(ctx, branch).name[:-len("-merge-platform.md")] if is_fix_branch(branch) else task_rid(branch)


def verify_fail_of(ctx, branch):
    """變更分支的退回檔：PR 紀錄檔名的 -merge-platform.md 換成 -verify-fail.md（swe-fix 以分支名為 ID 的紀錄也對得上）。"""
    rec = task_record(ctx, branch)
    return ctx.handoff / (rec.name[:-len("-merge-platform.md")] + "-verify-fail.md")


ROUND_MAX = 3   # 同一張 PR 退回 swe 修正的輪數上限（參考 issue-herdr：每張 PR 最多 3 輪，達上限轉人；2026-12-10 SA-200 退回 4 輪仍無限重派）
# 2026-12-16 自動續做：18 張輪數上限單 lead 有 16 張裁決「續做」，但每張等 4～16 小時（PR #108 #111 #141 #147 #150，swe 名額空著）。
# 改為：第一次達 ROUND_MAX → 寫 lead 單（知會）但自動續做，推進器照常開 swe；達 2×ROUND_MAX → 停下交 lead 裁決。
# 2026-12-16 綁 head（PR #186／#184／#150 一天各退回 5～7 次、都 CONFLICTING）：round-limit 單一個 Task ID 共用一個檔，
# lead 早先針對舊 PR／舊 head（#114、#65／#86）寫的「續做」與「本輪處理結果」重申的「續做」都被當成新裁決，上限一再提高、swe-fix 空轉。
# 現在：每次升級在檔尾追加「## 退回第 N 次（head <40 位>）」段；只有該段之後、head 與該段相同的
# 「**裁決：** <head 40 位> 續做|作廢|排除」行才有效（比照 PR-<n>-review-fail-pm.md 的 `**放行：** <head>`）；不帶 head 的舊式裁決一律不計。
ROUND_CONT_MAX = 2   # 同一張 PR 的「續做」最多有效 2 次：兩次續做（各再給 ROUND_MAX 輪）後仍退回，代表同分支修不收斂
#                      （#186／#184 衝突每輪重解又再衝突）；之後只收作廢／排除，或由 lead 關 PR、從最新 main 開新分支重派（新 PR 重新計數）。
ROUND_SEC_RE = re.compile(r"(?m)^## 退回第 (\d+) 次（head ([0-9a-f]{40})）[ \t]*$")
ROUND_VERDICT_RE = re.compile(r"(?m)^\*\*裁決(?:：|:)\*\*[ \t]*`?([0-9a-f]{40})`?[ \t]+(續做|作廢|排除)")
ROUND_STOP = "**已達輪數上限"   # 停下段的標記（自動續做段寫「**自動續做：**」）


def round_sections(text):
    """輪數上限單 → 依檔內順序的段 [{k: 當時其他 head 數, head, pr: PR 編號字串, stop: 是否停下段, start: 段首位置}]。"""
    text = text or ""
    ms = list(ROUND_SEC_RE.finditer(text))
    res = []
    for i, m in enumerate(ms):
        body = text[m.end():ms[i + 1].start() if i + 1 < len(ms) else len(text)]
        pr = re.search(r"PR #(\d+) 第 \d+ 次退回", body)
        res.append({"k": int(m.group(1)) - 1, "head": m.group(2), "pr": pr.group(1) if pr else "", "stop": ROUND_STOP in body, "start": m.start()})
    return res


def round_verdict(text, sec):
    """sec 段之後、head 與該段相同的最後一行「**裁決：** <head> 續做|作廢|排除」→ "續做"｜"作廢"｜"排除"｜None。"""
    v = None
    for m in ROUND_VERDICT_RE.finditer(text or "", sec["start"]):
        if m.group(1) == sec["head"]:
            v = m.group(2)
    return v


def round_state(text, pr):
    """輪數上限單全文＋PR 編號 →（上限：其他 head 數 ≥ 此值即停下, 有效續做次數, 是否停下等 lead）。
    只看 PR #pr 的停下段：段 head 的有效裁決「續做」（前 ROUND_CONT_MAX 次）→ 上限＝該段 k＋ROUND_MAX；
    「作廢／排除」→ 上限 ROUND_MAX（之後一律停下，lead 以 pr_close.py 關閉）；沒有有效裁決或續做已用完 → 上限不變、等 lead。
    沒有單、或只有 2026-12-16 前的舊格式段 → (2×ROUND_MAX, 0, False)。"""
    lim, conts, dead, wait = 2 * ROUND_MAX, 0, False, False
    for s in round_sections(text):
        if s["pr"] != str(pr) or not s["stop"]:
            continue
        v = round_verdict(text, s)
        if v in ("作廢", "排除"):
            dead, wait = True, False
        elif v == "續做" and conts < ROUND_CONT_MAX and not dead:
            conts, wait = conts + 1, False
            lim = max(lim, s["k"] + ROUND_MAX)
        else:
            wait = True
    return (ROUND_MAX if dead else lim), conts, wait


def round_waiting(text):
    """輪數上限單是否停下等 lead：最後一段所屬 PR 的最後一個停下段沒有有效裁決（或續做已用完）；自動續做中、已裁決 → False（lead_nudge 不列）。"""
    secs = round_sections(text)
    return bool(secs) and round_state(text, secs[-1]["pr"])[2]



def round_continued(text):
    """最後一段所屬 PR 的最後一個停下段已有有效「續做」裁決（等推進器／swe 名額）→ True；work_audit 據此排隊不升級。"""
    secs = round_sections(text)
    stops = [s for s in secs if s["stop"] and s["pr"] == secs[-1]["pr"]] if secs else []
    return bool(stops) and not round_waiting(text) and round_verdict(text, stops[-1]) == "續做"

def round_limit(ctx, vf, n, h, what, br):
    """退回檔中 PR #n 已退回過的「其他 head」數 k ≥ ROUND_MAX → 在 handoff/<ID>-round-limit-lead.md 檔尾追加（同一 head 一次）
    「## 退回第 k+1 次（head <h>）」段。k 未達 round_state 的上限 → 段內寫「自動續做」、回傳 None（呼叫端照常追加退回段，推進器規則 10 開 swe-fix）；
    k 達上限 → 段內寫「已達輪數上限」與要 lead 寫的裁決行、回傳該路徑（呼叫端不追加退回段，交 lead）。k < ROUND_MAX → None、不寫單。
    同一 head 每次評估都會呼叫：lead 在該段之後寫「**裁決：** <h> 續做」→ 上限提高、回傳 None → 呼叫端為這個 head 追加退回段（一次）。"""
    try:
        text = vf.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return None
    heads = sorted(set(re.findall(rf"PR #{n}\b[^\n]*?（head ([0-9a-f]{{40}})）", text)) - {h})
    if len(heads) < ROUND_MAX:
        return None
    rid = vf.name[:-len("-verify-fail.md")]
    p = ctx.handoff / f"{rid}-round-limit-lead.md"
    try:
        old = p.read_text(encoding="utf-8")
    except OSError:
        old = None
    k = len(heads)
    lim, conts, _ = round_state(old, n)
    stop = k >= lim
    if old is None or not any(s["head"] == h for s in round_sections(old)):
        if not stop:
            tail = [f"**自動續做：** 推進器已繼續派 swe（至多到第 {lim} 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。"]
        elif lim == ROUND_MAX:
            tail = [f"**已達輪數上限 {lim}：** lead 已對本 PR 裁決作廢／排除，推進器不開 swe 修正；請以 `python3 -I {MAIN_TREE}/scripts/py/pr_close.py {n} --reason \"<裁決理由>\"` 關閉。"]
        elif conts >= ROUND_CONT_MAX:
            tail = [f"**已達輪數上限 {lim}：** 推進器不開 swe 修正。本 PR 已有效續做 {conts} 次（上限 {ROUND_CONT_MAX}）仍退回，不再接受續做。",
                    f"**lead 要寫：** 在本段之後另起一行 `**裁決：** {h} 作廢|排除 <理由>`，並以 pr_close.py {n} 關閉；要再試 → 關 PR 後從最新 main 開新分支重派 swe（新 PR 重新計數）。"]
        else:
            tail = [f"**已達輪數上限 {lim}：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 {conts}／{ROUND_CONT_MAX} 次）。",
                    f"**lead 要寫：** 在本段之後另起一行 `**裁決：** {h} 續做|作廢|排除 <理由>`；只對 head {h[:12]} 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。"
                    f"續做 → 推進器在同一分支再開 swe、再給 {ROUND_MAX} 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。"]
        block = "\n".join([
            f"## 退回第 {k + 1} 次（head {h}）",
            f"**來源：** 推進器：分支 `{br}` 的 PR #{n} 第 {k + 1} 次退回：{safe_text(what, 200)}",
            f"**先前退回的 head：** {'、'.join(x[:12] for x in heads)}（退回紀錄 {vf}）", *tail, ""])
        if old is None:
            p.write_text("\n".join([
                f"**Task ID:** {rid}", "**From:** 推進器（輪數上限）", f"**To:** lead（{LEAD_PANE}）",
                f"**Background:** PR #{n} 退回 swe 修正已達 {ROUND_MAX} 輪仍未通過。推進器自動續做到 {2 * ROUND_MAX} 輪（lead 不必回覆即繼續）；"
                f"之後每 {ROUND_MAX} 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 {ROUND_CONT_MAX} 次（2026-12-16）。",
                "**Steps:**",
                f"1. Read {vf} 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。",
                "2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、"
                "排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、"
                f"或作廢並以 `python3 -I {MAIN_TREE}/scripts/py/pr_close.py {n} --reason \"<裁決理由>\"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。",
                "3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、"
                f"PR 紀錄 {ctx.handoff}/{rid}-merge-platform.md 移到 handoff/archive/（續做則不動）。",
                "4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；"
                "不帶 head 的「續做」、寫在舊段的裁決不算。", "", "## Reply", "", block]), encoding="utf-8")
        else:
            p.write_text(old + ("" if old.endswith("\n") else "\n") + "\n" + block, encoding="utf-8")
        ctx.log("pr", f"{br} PR #{n} 退回第 {k + 1} 次（上限 {lim}，續做 {conts}/{ROUND_CONT_MAX}）→ {p}（{'不再開 swe-fix，等 lead 對 head ' + h[:12] + ' 裁決' if stop else '自動續做'}）")
    return p if stop else None


def worktree_list(ctx):
    """[(worktree 路徑, 分支)]（detached → 分支為 ""）；pr_merge／migrate／swe_facts／work_audit 共用。"""
    res = []
    for line in ctx.git("worktree", "list", "--porcelain")[1].splitlines():
        if line.startswith("worktree "):
            res.append([line[len("worktree "):], ""])
        elif line.startswith("branch refs/heads/") and res:
            res[-1][1] = line[len("branch refs/heads/"):]
    return [tuple(x) for x in res]


def worktree_of(ctx, branch, wts=None):
    """branch 所在的 worktree 路徑（沒有 → ""）。"""
    return next((w for w, b in (worktree_list(ctx) if wts is None else wts) if b == branch), "")


RID_BRANCH_RE = re.compile(r"(?:分支|[Bb]ranch)[^\n`]*?`?([A-Z][A-Za-z0-9._-]*-[0-9A-Za-z][A-Za-z0-9._-]*)`?")


def branch_of_rid(ctx, text, rid, wt, wts):
    """合併單（或 PR 紀錄）對應的分支：worktree 的分支 → 單上「分支／Branch」欄提到、本機存在的 <rid> 或 <rid>-… →
    唯一一個 refs/heads/<rid>-*（試跑分支除外；只有試跑分支 → 回傳它，交呼叫端判試跑）。"""
    if wt:
        return next((b for w, b in wts if w == wt), "")
    for m in RID_BRANCH_RE.finditer(text):
        b = m.group(1)
        if (b == rid or b.startswith(rid + "-")) and ctx.git("rev-parse", "-q", "--verify", f"refs/heads/{b}")[0] == 0:
            return b
    refs = ctx.git("for-each-ref", "--format=%(refname:short)", f"refs/heads/{rid}-*")[1].split()
    real = [r for r in refs if not r.endswith("-swe-ommd")]
    if len(real) == 1:
        return real[0]
    return refs[0] if refs and not real else ""


def own_task_pr(p, me):
    """task_pr／pr_merge／pr_pump／work_audit 處理的 PR：本 repo 帳號（own_pr）、非 fork、base main、head 為變更分支。"""
    return own_pr(p, me) and p.get("baseRefName") == "main" and is_change_branch(p.get("headRefName"))


def parse_pr_url(text):
    """gh pr create 的輸出 → (編號字串, URL)；找不到 → None。"""
    urls = re.findall(r"https://\S+/pull/([0-9]+)", text or "")
    if not urls:
        return None
    return urls[-1], re.findall(r"https://\S+/pull/[0-9]+", text)[-1]


MAIN_TREE = "/home/ubuntu/Workspace/oh-my-moda"
TEST_ROOT_ENV = "OMMD_TEST_ROOT"   # 只給測試注入（git-guard FLAGS 擋 agent 自設）


def main_root(script):
    """task_pr.py／migrate_merge_tickets.py 的 repo 根目錄（2026-12-10 A5：不收 --root）。
    測試：環境 OMMD_TEST_ROOT。否則腳本必須是主 tree 的那一份（scripts/py/ 在主 tree 之下）：從 worktree 內的副本執行 → ValueError
    （worktree 的副本可被 swe 改寫，再以 OMMD_PR_PUSH=1 呼叫自己的 push-remote.sh）。"""
    env = os.environ.get(TEST_ROOT_ENV, "").strip()
    if env:
        return Path(env)
    here = Path(script).resolve().parent.parent.parent
    rc, o, _ = run(["git", "-C", str(here), "rev-parse", "--path-format=absolute", "--git-common-dir"], timeout=30)
    if rc or Path(o.strip()) != here / ".git":
        raise ValueError(f"須執行主 tree 的腳本 {MAIN_TREE}/scripts/py/{Path(script).name}（目前是 {Path(script).resolve()}）")
    return here


def remote_head(ctx, branch):
    """origin 上 refs/heads/<branch> 的 commit（沒有或查不到 → ""）。"""
    rc, o, _ = ctx.git("ls-remote", "origin", f"refs/heads/{branch}", timeout=60)
    return o.split("\t", 1)[0].strip() if rc == 0 else ""


def delete_remote_if(ctx, repo, branch, pred):
    """遠端分支存在且 pred(遠端 head) 為真 → gh api DELETE。→ "none"（遠端沒有）｜"keep"（pred 為假）｜"deleted"｜"fail"。"""
    rh = remote_head(ctx, branch)
    if not rh:
        return "none"
    if not pred(rh):
        return "keep"
    return "fail" if run(["gh", "api", "-X", "DELETE", f"repos/{repo}/git/refs/heads/{branch}"], timeout=60)[0] else "deleted"


def changes_requested(reviews, head):
    """Request changes 只對當時的 head 有效（2026-12-10 B1；GitHub 的 reviewDecision 跨 head 不清除）：
    reviews（gh --json reviews）中 commit.oid＝head 的審查，每位審查者取最後一筆 APPROVED／CHANGES_REQUESTED／DISMISSED，任一為 CHANGES_REQUESTED → True。"""
    last = {}
    for r in reviews if isinstance(reviews, list) else []:
        if not isinstance(r, dict) or ((r.get("commit") or {}).get("oid") or "") != head:
            continue
        st = r.get("state") or ""
        if st in ("APPROVED", "CHANGES_REQUESTED", "DISMISSED"):
            last[(r.get("author") or {}).get("login") or ""] = st
    return "CHANGES_REQUESTED" in last.values()


def pm_ticket(ctx, n):
    return ctx.handoff / f"PR-{n}-review-fail-pm.md"


def pm_override(ctx, n, head):
    """PM 對此 head 裁決放行：PR-<n>-review-fail-pm.md 的 Reply 區有「**放行：** <head 40 位>」（只對該 head 有效）。"""
    if not re.fullmatch(r"[0-9a-f]{40}", head or ""):
        return False
    return bool(re.search(rf"(?m)^\s*\*\*放行(?:：|:)\*\*\s*`?{head}`?", reply_section(pm_ticket(ctx, n)) or ""))


def pm_done(ctx, n, head):
    """PM 單對此 head 已裁決完成：Reply 區有「**裁決完成：** <head 40 位> …」。"""
    return bool(re.search(rf"(?m)^\s*\*\*裁決完成(?:：|:)\*\*.*{head}", reply_section(pm_ticket(ctx, n)) or "")) if head else False


def batch_skip_taskpr(ctx, rows):
    """batch-merge.sh 的任務表格過濾（2026-12-10 C3 互斥）：合併單欄（第 2 欄）是 task_pr.py 的 PR 紀錄（含 BODY_MARK）→ 不進批次
    （task PR 由 pr-merge.sh 合併；hold-batch 被刪也不會重複合併）。→ (保留的行, 略過的 Task ID)。"""
    keep, skip = [], []
    for line in rows:
        f = line.split("\t")
        try:   # 合併單欄通常是絕對路徑；相對路徑以 repo 根目錄為準
            text = (ctx.root / f[1]).read_text(encoding="utf-8", errors="replace") if len(f) > 1 and f[1] else ""
        except OSError:
            text = ""
        if BODY_MARK in text:
            skip.append(f[0])
        else:
            keep.append(line)
    return keep, skip


# PR 說明的 merge-guard 例外標記（task_guard.py 檢查、swe_facts.py 判「只改說明已修好」共用；2026-12-20 由 task_guard.py 搬來）
# 第一分支 \*\*\s*是：「**純文件：** 是」「**純文件:** 是（…）」（冒號後先是收尾的 **，再是「是」）；第二分支 是\s*\*\*：「**純文件： 是**」
RE_DOC_ONLY = re.compile(r"^\s*\*\*純文件[：:]\s*(?:\*\*\s*是|是\s*\*\*)", re.M)   # 也收「**純文件： 是**」（2026-12-15 #159 粗體包到「是」被判沒標記，重推同 head 卡住）
RE_CFG_ONLY = re.compile(r"^\s*\*\*純設定[：:]\s*(?:\*\*\s*是|是\s*\*\*)", re.M)   # 只改 CI／工具設定（deny.toml 等）；同 RE_DOC_ONLY 寫法（2026-12-20 #460 借用純文件）
RE_BIG_DEL = re.compile(r"^\s*\*\*大量刪除(?:：|:)\*\*\s*\S", re.M)
BODY_MARK = "<!-- task_pr.py：以下為 PR 說明 -->"   # task_pr.py 寫的 PR 紀錄標記（task_pr.BODY_MARK 引用本常數）


def _lock(path, wait):
    """flock（與 bash flock 相容）；wait 秒內拿不到 → None。"""
    f = open(path, "w")
    end = time.time() + wait
    while True:
        try:
            fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return f
        except OSError:
            if time.time() >= end:
                f.close()
                return None
            time.sleep(1)


def sync_main(ctx, target, desc, wait=600, who="pr_merge.py"):
    """本機 main 帶到含 target（pr-land.sh sync_to 的 Python 版；task PR 合入 GitHub 後由 pr_merge.py 呼叫，推進器規則 0 由 main_sync.py 呼叫）。成功 → ""；失敗 → 原因。
    who：同步 commit 訊息標註的呼叫端。
    持 .pr-land.lock（推進器規則 11 在持鎖期間不自動 commit；push-remote.sh 一般模式回 PUSH SKIP），主 tree 須在 main。
    本機 main 是 target 祖先 → ff；分岔（本機有 GitHub 沒有的 commit，推進器規則 11 常態）且 merge-tree 無衝突 → 建同步 commit
    （第一親代本機 main、第二親代 target）再 ff；不 reset、不遺失本機 commit；真衝突才失敗。"""
    ctx.coord.mkdir(parents=True, exist_ok=True)
    lk = _lock(ctx.coord / ".pr-land.lock", wait)
    if lk is None:
        return "另一個 pr-land.sh／同步執行中（.pr-land.lock），下一輪重試"
    try:
        rc, o, _ = ctx.git("symbolic-ref", "-q", "HEAD")
        if o.strip() != "refs/heads/main":
            return f"主 working tree 不在 main（{o.strip() or 'detached HEAD'}），無法同步本機 main"
        out, locks = "", 0
        for _ in range(8):
            if ctx.git("merge-base", "--is-ancestor", target, "main")[0] == 0:
                return ""
            lm = ctx.git("rev-parse", "main")[1].strip()
            if ctx.git("merge-base", "--is-ancestor", lm, target)[0] == 0:
                c = target
            else:
                rc, t, e = ctx.git("merge-tree", "--write-tree", lm, target)
                if rc:
                    return f"本機 main 與 {target[:12]}（{desc}）衝突，無法自動同步：請 coordinator 裁決處理後重跑"
                rc, c, e = ctx.git("commit-tree", t.splitlines()[0], "-p", lm, "-p", target, "-m", f"Merge {desc} into main（本機 main 同步，{who}）")
                c = c.strip()
                if rc or not c:
                    return f"建立本機 main 同步 commit 失敗：{last_line(e)[:200]}"
            rc, o, e = ctx.git("merge", "-q", "--ff-only", c)
            if rc == 0:
                return ""
            out = o + e
            if "index.lock" in out:
                locks += 1
                if locks >= 3:
                    return f"index.lock 存在（另一個 git 程序執行中或殘留）：{last_line(out)[:200]}"
                time.sleep(2)
                continue
            if "would be overwritten" in out or "untracked working tree files" in out:
                return f"主 working tree 未提交改動擋住本機 main 同步（{' '.join(out.split())[:200]}）：請 triage 清理"
            time.sleep(1)   # main 剛被推進（其他角色 commit）：重算
        return f"git merge --ff-only 失敗：{' '.join(out.split())[:200]}"
    finally:
        lk.close()


def batch_merges(ctx, ref, first_parent=False):
    """main..ref 的 merge commit：[(sha, subject)]（git 失敗 → []）。批次任務辨識（batch_tasks、pr_merge、review_start）共用。"""
    rc, out, _ = ctx.git("log", "--merges", *(["--first-parent"] if first_parent else []), "--format=%H%x09%s", f"main..{ref}")
    if rc:
        return []
    return [tuple(x.split("\t", 1)) for x in out.splitlines() if "\t" in x]


def batch_tasks(ctx, branch):
    """同 lib-roles.sh batch_tasks：批次內「Merge branch '<TaskID>-…'」的 Task ID（排序、去重，空白分隔）。"""
    ids = {m.group(1) for _, s in batch_merges(ctx, branch) if (m := re.match(rf"^Merge branch '({TASK_RE})(?=-)", s))}
    return " ".join(sorted(ids))


def ensure_commit(ctx, sha, branch=None):
    """本機有 sha 這個 commit → True；沒有且給了分支 → fetch origin refs/heads/<branch> 後再查。"""
    if ctx.git("cat-file", "-e", f"{sha}^{{commit}}")[0] == 0:
        return True
    if branch:
        ctx.git("fetch", "-q", "origin", f"refs/heads/{branch}", timeout=120)
    return ctx.git("cat-file", "-e", f"{sha}^{{commit}}")[0] == 0


def reply_section(path):
    """最後一個「## Reply」開頭的行之後的原文（同 lib-roles.sh reply_section）。"""
    try:
        text = Path(path).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return None
    buf = []
    for line in text.split("\n")[:-1] if text.endswith("\n") else text.split("\n"):
        if line.startswith("## Reply"):
            buf = []
            continue
        buf.append(line)
    return "\n".join(buf) + ("\n" if buf else "")


def review_raw(ctx, n):
    return reply_section(ctx.review_file(n))


NOTE_LINE_RE = re.compile(r"^\s*\*\*備註")


def review_body(ctx, n):
    """Reply 區去掉「**備註**」起（至 Reply 結尾）的原文；備註不判定、不算附帶條件（review_lines、review_reuse 共用）。
    備註須寫在 Head／Review 行之後（寫在前面 → 其後的判定行一併不計，fail closed）。fence 內的「**備註」不算。無 Reply → None。"""
    raw = review_raw(ctx, n)
    if raw is None:
        return None
    out, fence = [], False
    for line in raw.split("\n"):
        if re.match(r"^\s*(```|~~~)", line):
            fence = not fence
        elif not fence and NOTE_LINE_RE.match(line):
            break
        out.append(line)
    return "\n".join(out)


def review_lines(ctx, n):
    """比對用：Reply 區（不含備註）去掉 ``` / ~~~ 區塊與 > 引用行，全形「｜：」正規化為半形。"""
    raw = review_body(ctx, n)
    if raw is None:
        return []
    out, fence = [], False
    for line in raw.replace("｜", "|").replace("：", ":").splitlines():
        if re.match(r"^\s*(```|~~~)", line):
            fence = not fence
            continue
        if not fence and not re.match(r"^\s*>", line):
            out.append(line)
    return out


def read_recs(ctx):
    """審查分頁紀錄 .review-started（review_state.Rec 列表）；讀不到或格式不符 → review_state.StateError（fail closed）。"""
    return review_state.read(ctx.review_rec)


def herdr_panes():
    """herdr 的 pane 列表（list of dict）；查不到 → None。"""
    j = run_json(["herdr", "pane", "list", "--workspace", WS], timeout=30)
    ps = ((j or {}).get("result") or {}).get("panes") if isinstance(j, dict) else None
    return ps if isinstance(ps, list) else None


def verdict_file(ctx, n, head):
    return ctx.pump_dir / f"review-verdict-{n}-{head[:12]}"


def record_verdict(ctx, n, head, v):
    """判定成立時保存（每個 PR、每個 head 各一份；開工紀錄 .review-started 只有一格，下一個 review 開工就會蓋掉前一個 PR 的依據）。
    寫入者：pr_merge.py（判定成立時）、review_start.py（覆寫開工紀錄前保存前一個 PR 的判定）。內容「<PASS|FAIL> <head 40 位>」。"""
    if v not in ("PASS", "FAIL") or not re.fullmatch(r"[0-9a-f]{40}", head or ""):
        return
    f = verdict_file(ctx, n, head)
    try:
        if f.read_text(encoding="utf-8").split() == [v, head]:
            return
    except OSError:
        pass
    try:
        ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        t = f.with_name(f.name + ".tmp")
        t.write_text(f"{v} {head}\n", encoding="utf-8")
        t.replace(f)
    except OSError:
        pass


def review_verdict(ctx, n, head):
    """PASS｜FAIL｜""。review 單的判定（ticket_verdict，開工紀錄仍是這個 PR／head 時最新）優先；不成立（例：下一個 review
    開工蓋掉開工紀錄）才讀保存的判定（record_verdict）。"""
    v = ticket_verdict(ctx, n, head)
    if v:
        return v
    try:
        t = verdict_file(ctx, n, head).read_text(encoding="utf-8").split()
        if len(t) == 2 and t[0] in ("PASS", "FAIL") and t[1] == head:
            return t[0]
    except OSError:
        pass
    return ""


def ticket_verdict(ctx, n, head):
    """review 單的判定：PASS｜FAIL｜""（無對應的分頁紀錄、單早於開工、同 PR／head 的紀錄不是恰好一筆、Head 不符、重複或矛盾 → ""）。"""
    try:
        mine = [r for r in read_recs(ctx) if r.n == str(n) and r.head == head]
    except review_state.StateError:
        return ""
    if len(mine) != 1:
        return ""
    try:
        if ctx.review_file(n).stat().st_mtime < mine[0].epoch:   # 單寫於開工之前（舊判定）→ 不成立
            return ""
    except OSError:
        return ""
    h, v = ticket_head_verdict(ctx, n)
    return v if h == head else ""


def ticket_head_verdict(ctx, n):
    """review 單內的 (Head 40 位, PASS|FAIL)；格式不成立 → ("", "")。不看開工紀錄（ticket_verdict、handoff_filter 共用）。"""
    lines = review_lines(ctx, n)
    hl = [i for i, x in enumerate(lines) if re.match(r"^\s*\*\*Head:\*\*", x)]
    rl = [i for i, x in enumerate(lines) if re.match(r"^\s*\*\*Review:\*\*", x)]
    if len(hl) != 1 or len(rl) != 1 or rl[0] <= hl[0] or any(x.strip() for x in lines[hl[0] + 1:rl[0]]):
        return "", ""   # Review 須緊接 Head，中間只容許空行（2026-12-11 PR #60：審查者多空一行 → 判定不成立、review tab 卡住擋住後續審查）
    m = re.match(r"^\s*\*\*Head:\*\*\s*`?([0-9a-f]{40})`?\s*$", lines[hl[0]])
    r = re.match(r"^\s*\*\*Review:\*\*\s*`?(PASS|FAIL)`?\s*$", lines[rl[0]])
    return (m.group(1), r.group(1)) if m and r else ("", "")


def has_review_line(ctx, n):
    return any(re.match(r"^\s*\*\*Review:\*\*", x) for x in review_lines(ctx, n))


def review_running(ctx, now=None):
    """「沒有空位」：審查分頁數 ≥ REVIEW_CAP（review_state.cap），或紀錄讀不到、herdr 查不到（fail closed → True）。
    舊呼叫點（pump.sh 規則 10b 批次、pr_pump 的 PR 等審）的 `! review_running` 因此只在有空位時開下一個分頁。"""
    try:
        recs = read_recs(ctx)
    except review_state.StateError:
        return True
    panes = pane_ids()
    if panes is None:   # herdr 查不到分頁 → 不開（fail closed）
        return True
    return len(review_state.running(recs, panes, now or time.time())) >= review_state.cap()


def pane_ids():
    ps = herdr_panes()
    return None if ps is None else {p.get("pane_id") for p in ps if isinstance(p, dict)}


_CACHE = {}
AGENT_URL = "http://127.0.0.1:4000"


def is_agent_session(env=None):
    """moda／ommd-moda 工作階段（同 lib-roles.sh is_agent_session）。"""
    env = os.environ if env is None else env
    return AGENT_URL in (env.get("ANTHROPIC_BASE_URL", ""), env.get("OMMD_BASE_URL", ""))


PLATFORM_LABEL = "platform"   # platform tab 的 label（沒有 rel-* 對應角色）


def platform_pane(env=None):
    """呼叫者是 platform tab 內的 pane → True（使用者 2026-12-12：platform 負責合併）。
    HERDR_PANE_ID → herdr pane list --workspace wD 的 tab_id（有 HERDR_TAB_ID 時須一致）→ herdr tab list 的 label＝platform。
    查不到、不一致或 herdr 失敗 → False（fail-closed）。只防出錯的 agent：git-guard 以 hook 程序自己的環境判斷，指令前綴改 HERDR_* 騙不過 hook。"""
    env = os.environ if env is None else env
    pane, tab = env.get("HERDR_PANE_ID", ""), env.get("HERDR_TAB_ID", "")
    if not pane:
        return False
    try:
        panes = (run_json(["herdr", "pane", "list", "--workspace", WS], timeout=30) or {})["result"]["panes"]
        pt = next(p.get("tab_id") for p in panes if isinstance(p, dict) and p.get("pane_id") == pane)
        if not pt or (tab and tab != pt):
            return False
        tabs = (run_json(["herdr", "tab", "list", "--workspace", WS], timeout=30) or {})["result"]["tabs"]
        return any(isinstance(t, dict) and t.get("tab_id") == pt and t.get("label") == PLATFORM_LABEL for t in tabs)
    except (KeyError, TypeError, StopIteration, AttributeError):
        return False


def review_merge_denied(env=None):
    """review PASS 合併（pr-merge.sh 一般模式的 task／fix 合併與收尾、pr/* 的 PRLAND_REVIEW=1）放行：platform tab 的 pane（platform_pane；
    使用者 2026-12-12 改由 platform 合併）、推進器的背景程序（沒有 pane 變數、非 agent 工作階段；已合併 PR 的收尾）。
    其他 agent 工作階段或在其他 herdr pane 內 → 原因；放行 → ""。"""
    env = os.environ if env is None else env
    if env.get("HERDR_PANE_ID") and platform_pane(env):
        return ""
    if is_agent_session(env):
        return "偵測到 platform 以外的 moda agent 工作階段"
    if env.get("HERDR_PANE_ID"):
        return f"在 platform 以外的 herdr pane {env.get('HERDR_PANE_ID')[:40]} 內執行"
    return ""


def gh_login():
    """本 repo 帳號（gh 登入帳號）；環境 PR_GH_LOGIN 優先（推進器 worker 查一次往下傳），同一程序只查一次。查不到 → ""。"""
    if "login" not in _CACHE:
        v = os.environ.get("PR_GH_LOGIN", "").strip()
        if not v:
            rc, o, _ = run(["gh", "api", "user", "-q", ".login"], timeout=60)
            v = o.strip() if rc == 0 else ""
        _CACHE["login"] = v
    return _CACHE["login"]


def gh_repo():
    """owner/name；環境 PRLAND_REPO 優先，同一程序只查一次。查不到 → ""。"""
    if "repo" not in _CACHE:
        v = os.environ.get("PRLAND_REPO", "").strip()
        if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", v):
            rc, o, _ = run(["gh", "repo", "view", "--json", "nameWithOwner", "-q", ".nameWithOwner"], timeout=60)
            v = o.strip() if rc == 0 and re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", o.strip()) else ""
        _CACHE["repo"] = v
    return _CACHE["repo"]


def own_pr(p, me):
    """本 repo（非 fork）且作者＝本 repo 帳號 me 的 PR（me 為空 → False，fail-closed）。"""
    return isinstance(p, dict) and p.get("isCrossRepository") is False and bool(me) and (p.get("author") or {}).get("login") == me


def valid_head(ctx, head, sha):
    return (ctx.git("cat-file", "-e", f"{head}^{{commit}}")[0] == 0
            and ctx.git("merge-base", "--is-ancestor", head, sha)[0] == 0)


def pick_batch(ctx, prs, sha, me=None):
    """有效批次 PR：本 repo 帳號的非 fork PR（own_pr；fork 或他人開的同名分支 PR 不算），且 head 是本機批次 commit 的祖先；
    OPEN 優先，其次編號最大。me 省略 → gh_login()。"""
    me = gh_login() if me is None else me
    ok = [p for p in prs if own_pr(p, me) and isinstance(p.get("headRefOid"), str) and valid_head(ctx, p["headRefOid"], sha)]
    ok.sort(key=lambda p: (p.get("state") != "OPEN", -int(p.get("number", 0))))
    return ok[0] if ok else None


def pick_pr(prs):
    """pr/*：本 repo（非 fork）、base main；OPEN 優先，其次編號最大。"""
    ok = [p for p in prs if p.get("isCrossRepository") is False and p.get("baseRefName") == "main"]
    ok.sort(key=lambda p: (p.get("state") != "OPEN", -int(p.get("number", 0))))
    return ok[0] if ok else None


def state_cleanup(ctx, n, branch):
    """PR 合入或撤下後清除狀態檔（同 lib-roles.sh 舊 pr_state_cleanup）。"""
    k = state_key(branch)
    for p in (ctx.coord / f".pr-fail-{k}", ctx.coord / f".pr-transient-{k}", ctx.coord / f".pr-label-{n}", ctx.coord / f".pr-label-{n}-merge-fail"):
        p.unlink(missing_ok=True)
    for d, pat in ((ctx.coord, f".pr-comment-{n}-*"), (ctx.pump_dir, f"review-try-{n}-*"), (ctx.pump_dir, f"review-wait-{n}-*"), (ctx.pump_dir, f"review-verdict-{n}-*"),
                   (ctx.pump_dir, f"task-guard-{n}-*"), (ctx.pump_dir, f"task-cifail-{n}-*"),
                   (ctx.pump_dir, f"merge-check-{n}-*")):
        for p in d.glob(pat):
            p.unlink(missing_ok=True)


def legacy_registry(ctx, apd, n):
    """舊 pr-approve.sh 登記檔（已停用）：存在就忽略，同一內容只記一行 log；不刪使用者的資料。"""
    f = Path(apd) / str(n)
    try:
        first = f.read_text(encoding="utf-8", errors="replace").split("\n")[0][:40]
    except OSError:
        return
    mark = ctx.coord / f".pr-land-legacy-approval-{n}"
    try:
        if mark.read_text(encoding="utf-8").strip() == first:
            return
    except OSError:
        pass
    ctx.log("pr", f"pr-land #{n} 忽略舊核准登記 {f}（head {first[:12]}）：pr-approve 已停用（2026-12-09），核准只認推進器背景的 review PASS＋auto")
    try:
        ctx.coord.mkdir(parents=True, exist_ok=True)
        mark.write_text(first + "\n", encoding="utf-8")
    except OSError:
        pass


def approval(ctx, apd, n, head, requ, use_review, mb="", write=False):
    """pr-land.sh 判定第 5 項「核准」（2026-12-09 coordinator 裁決：作者、審查者、合併者分開）。
    唯一來源：use_review（只有 pr-merge.sh 以 PRLAND_REVIEW=1 呼叫；推進器規則 10d 的 --scan 不帶）且 review 判定
    （review_verdict：保存的判定或 review 單）對此 head 為 PASS，且 PR diff（mb..head）依 pr_policy.py 分級為 auto。
    敏感路徑（REQUIRES-USER 或敏感清單）→ WAIT user-merge：只等使用者在 GitHub 按 Merge（PR 變 MERGED 後 pr-land.sh 只做同步）。
    已移除：pr-approve.sh 登記（舊登記檔一律忽略；write＝一般模式時同一內容只記一行 log，--check／--scan 不寫標記）、
    使用者 GitHub Approve（repo 只有作者一個 collaborator，GitHub 不允許作者 Approve 自己的 PR，且不檢查 approver 身分）。"""
    req = f" REQUIRES-USER {requ}" if requ else ""
    if write:
        legacy_registry(ctx, apd, n)
    why = use_review and review_merge_denied()
    if why:
        return f"WAIT PRLAND_REVIEW 只放行 platform 與推進器背景程序（{why}），不核准"
    if not use_review and review_verdict(ctx, n, head) == "PASS":   # 規則 10d 掃描：review 已 PASS，只是本模式不核准（原印「未核准」誤導，2026-12-14 #115）
        return f"WAIT review PASS（核准與合併只在 platform 執行 pr-merge.sh 時判定，本掃描不核准）{req}"
    if not (use_review and review_verdict(ctx, n, head) == "PASS"):
        return f"WAIT 未核准（review tab 尚未判定 PASS；敏感路徑等使用者在 GitHub 按 Merge）{req}"
    if requ:
        return f"WAIT user-merge：review 通過，但改到敏感路徑（{requ}），等使用者在 GitHub 按 Merge"
    import pr_policy  # noqa: E402（避免 pr_policy 被所有 pr_lib 呼叫端載入）
    try:
        cls, hits = pr_policy.classify(str(ctx.root), mb or pr_policy.diff_base(lambda *a: ctx.git(*a)[0] == 0), head, "pr", ctx.rs)
    except pr_policy.PolicyError as e:
        return f"WAIT 敏感路徑分級失敗：{e}"
    if cls != "auto":
        return f"WAIT user-merge：review 通過，但改到敏感路徑（{pr_policy.summary(hits)}），等使用者在 GitHub 按 Merge"
    return "OK review"


def safe_text(s, k=400):
    """同 lib-roles.sh safe_text：去控制字元、取前 k 個字元（Python 字串以字元計，不會切壞 UTF-8）。"""
    return "".join(ch for ch in (s or "") if ch.isprintable())[:k]


def last_line(text):
    return ((text or "").strip().splitlines() or [""])[-1]


def run_json(cmd, timeout=60, cwd=None):
    """執行並解析 stdout 的 JSON；失敗 → None。"""
    rc, o, _ = run(cmd, timeout=timeout, cwd=cwd)
    if rc:
        return None
    try:
        return json.loads(o)
    except ValueError:
        return None


def land_fail_msg(ctx, n, head, why):
    """pr-land.sh 的 FAIL 通知（2026-12-09 由 bash fail_msg 搬入）。"""
    return (f"【回覆 coordinator】pr-land.sh：PR #{n}（head {head[:12]}）不合併：{safe_text(why, 400)}。"
            f"請在 pr/ 分支修正、commit 後執行 bash {ctx.root}/scripts/pr-open.sh 重推，review tab 會重新審查新 head（PASS＋auto 由推進器以 pr-merge.sh 合併）。"
            + main_broken_hint(ctx, n, head))


def main_broken_hint(ctx, n, head):
    """此 head 先前因 main 壞掉而 WAIT（main_broken.py）→ 附「併最新 main 重推」提示；否則 ""。"""
    import main_broken   # 延遲載入：main_broken 匯入本檔
    h = main_broken.green_hint(ctx, n, head)
    return f"（{h}）" if h else ""


def premerge(ctx, n, head, apd, requ, use_review, mb, mode, ap):
    """pr-land.sh 合併前重新驗證（2026-12-09 由 bash 的 jq 重驗行搬入）：重讀 PR（OPEN、base main、head＝判定的 head）且核准結果不變。
    → "OK" | "WAIT <原因>" | "ERROR <原因>"。"""
    j = run_json(["gh", "pr", "view", str(n), "--json", "state,baseRefName,headRefOid"], cwd=str(ctx.root))
    if not isinstance(j, dict):
        return "ERROR 合併前重讀 PR 失敗"
    st, base, h = (safe_text(str(j.get(k) or ""), 60) for k in ("state", "baseRefName", "headRefOid"))
    apr = approval(ctx, apd, n, head, requ, use_review, mb, mode == "run")
    if (st, base, h) == ("OPEN", "main", head) and apr == ap:
        return "OK"
    return f"WAIT 合併前重新驗證不符（{st} base={base} head={h[:12]}；判定 head＝{head[:12]}；核准：{safe_text(apr, 120)}），未合併"


def handoff_filter(ctx, paths):
    """推進器規則 11 自動 commit 的過濾：handoff/PR-<n>-review.md 只在開工紀錄是這個 PR、且單內含紀錄的 head 時保留，
    或單內 Head 與判定都和已保存的判定（record_verdict 的 review-verdict-<n>-<head12>）相符時保留（審查收尾快速路徑關 tab 後
    立即開下一張、開工紀錄已被覆寫，PR #657 review 2026-12-23）；其他路徑原樣保留。"""
    try:
        recs = read_recs(ctx)
    except review_state.StateError:
        recs = []
    out = []
    for p in paths:
        m = re.fullmatch(r"handoff/PR-([0-9]+)-review\.md", p)
        if m:
            try:
                text = (ctx.root / p).read_text(encoding="utf-8", errors="replace")
                ok = any(r.n == m.group(1) and r.head in text for r in recs)
            except OSError:
                ok = False
            if not ok:
                h, v = ticket_head_verdict(ctx, m.group(1))
                try:
                    ok = bool(v) and verdict_file(ctx, m.group(1), h).read_text(encoding="utf-8").split() == [v, h]
                except OSError:
                    ok = False
            if not ok:
                continue
        out.append(p)
    return out


def main(argv):
    if len(argv) == 2 and argv[0] == "push-kind":
        print(push_kind(argv[1]))
        return 0
    if argv == ["is-platform"]:   # git-guard 規則 d：呼叫者（hook 程序的環境）是 platform tab → exit 0
        return 0 if platform_pane() else 1
    if len(argv) < 3 or argv[0] != "--root":
        print("用法：pr_lib.py --root <repo> verdict|lines|pick|cleanup|review-running …", file=sys.stderr)
        return 2
    ctx, cmd, a = Ctx(argv[1]), argv[2], argv[3:]
    if cmd == "verdict" and len(a) == 2:
        v = review_verdict(ctx, a[0], a[1])
        if v:
            print(v)
        return 0
    if cmd == "lines" and len(a) == 1:
        for x in review_lines(ctx, a[0]):
            print(x)
        return 0
    if cmd == "pick" and len(a) == 2:
        try:
            prs = json.loads(a[0] or "[]")
        except ValueError:
            return 0
        p = pick_batch(ctx, prs if isinstance(prs, list) else [], a[1])
        if p:
            print(json.dumps(p, ensure_ascii=False, separators=(",", ":")))
        return 0
    if cmd == "cleanup" and len(a) == 2:
        state_cleanup(ctx, a[0], a[1])
        return 0
    if cmd == "approval" and len(a) in (6, 7):
        print(approval(ctx, a[0], a[1], a[2], a[3], a[4] == "1", a[5], len(a) == 7 and a[6] == "run"))
        return 0
    if cmd == "persist" and len(a) == 2:   # 測試與 pr_merge 共用：review 單的判定成立 → 保存並印出
        v = review_verdict(ctx, a[0], a[1])
        record_verdict(ctx, a[0], a[1], v)
        print(v)
        return 0
    if cmd == "land-fail-msg" and len(a) == 3:
        print(land_fail_msg(ctx, *a))
        return 0
    if cmd == "premerge" and len(a) == 8:
        r = premerge(ctx, a[0], a[1], a[2], a[3], a[4] == "1", a[5], a[6], a[7])
        print(r)
        return 0 if r == "OK" else 1
    if cmd == "batch-skip-taskpr" and not a:   # stdin：batch_table 的列（Task ID<TAB>合併單<TAB>分支…）
        keep, skip = batch_skip_taskpr(ctx, [x for x in sys.stdin.read().splitlines() if x])
        for x in skip:
            print(f"SKIP {x} task PR 紀錄（task_pr.py），由 pr-merge.sh 合併，不進批次", file=sys.stderr)
        for x in keep:
            print(x)
        return 0
    if cmd == "handoff-filter":
        for p in handoff_filter(ctx, a):
            print(p)
        return 0
    if cmd == "review-running" and not a:   # exit 0＝沒有空位（或狀態不明）；exit 1＝還有空位
        return 0 if review_running(ctx) else 1
    print(f"pr_lib.py：未知子命令或參數數目不符：{cmd}", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
