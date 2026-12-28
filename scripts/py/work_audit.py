#!/usr/bin/env -S python3 -I
"""工作歸屬稽核（使用者 2026-12-09：「怎麼加上確認：各項工作都有角色去確認是否有工作要做」）。

起因：coordinator 21:44 開 handoff/PR-PER-TASK-design-lead.md、22:34 開 handoff/PROMOTE-STALE-VERDICT-lead.md，到 23:36 lead 已閒置、
兩張單都沒有派出 swe 單，推進器沒有發現（既有規則只看「agent 有沒有反應」，不看「工作有沒有進展」）；hold-batch 存在時合併單沒有任何角色負責。

只依事實推導，不新增人工維護的登記表。每個「未結的工作項」標出：類型、負責角色、開立時間、最後進展時間、進展證據、狀態。
工作項類型與判定（沿用既有腳本的判定，出處寫在各函式註解）：
  handoff  交接單 handoff/*-<角色>.md（角色依檔名尾碼，ROLE_PANES／EPHEMERAL_ROLES；tests/test_work_audit.py 與 reference/roles.md 交叉測試）。
           範圍：建立（git 首次加入 main 與 mtime 取較早者，同 lib-roles.sh blk_created）在 HANDOFF_WINDOW_S 內。
           未結：Reply 區（「## Reply」到下一個「## 」標題，同 pump.sh is_reply_done）沒有結案標記（close_marker.CLOSE_RE：blk_closed 的 Done／結案／作廢／取消／不需修／完成〔只認 **完成：**／**完成**，**完成度：** 等不算〕，
           規則 1e 的規劃完成、10b 的裁決完成、needs_clarify 的釐清完成），也沒有引用其他交接單的絕對路徑（已派出／轉交，同 is_reply_done）。
           Reply 區之後若最後一段是輪數上限單檔尾追加的「## 退回第 N 次…」段，該段內的結案標記同樣算（round_tail）；
           *-round-limit-lead.md 另認：pr_lib.round_waiting 為 False 且 main 有該 Task ID 的程式碼 commit（同 code_landed）。
           *-triage.md 只用 is_reply_done（規則 3c）。*-exclude-pm.md 另認 PLAN OK（roles.md pm 一節）。
           *-swe-N.md（派工單）另認：已交合併單、PR 紀錄（進行中或 archive/ 已歸檔）的分支欄＝派工單檔名主幹或 Task ID 欄原文（record_branches）、main 有該 ID 的程式碼 commit（同 blk_closed）、backlog 狀態不是 In Progress、同一 Task ID 有較新的派工單、
           backport 單（blocker_backport.py：提到的 backport 分支已封存且 head＝tip，或同分支有較新派工單；同 blk_closed）。
           BATCH-<id>-platform.md：main 有 docs/batches/<id>.md 即結（同 batch_open）；沒有但 batch-<id> 分支已不在 → 過期。
           進展證據：單本身的更新（mtime）、衍生單（其他交接單提到本單主幹）、相關 PR（標題／分支含主幹）、相關 commit（任一分支，標題含主幹）。
  blocker  出版阻斷單：release-status.sh 列出的 RELEASE-fail-*-triage.md、REGRESS-*-triage.md，加上規則 3d 的 BLOCKER 集合
           （RELEASE-fail／INTEGRATE-fail／DEVELOP-TEST-fail 各取最新、BATCH-*-test-fail-triage 與 INTEGRATE-*-deploy-fail 取 7 天內）。
           負責 triage；RELEASE-fail-*／REGRESS-* 負責 rel-triage（出版專用臨時角色，2026-12-10）。未結＝is_reply_done 不成立。
  merge    合併單 handoff/*-merge-platform.md：分支（**Branch:**／分支欄 → **Worktree:** 欄的 worktree 分支 → <TaskID>-* worktree，同 mr_wt）
           存在且不是 main 祖先 → 未結；分支已合入或不存在 → 過期（只列可清理清單，不刪）；swe-ommd 試跑分支 → 過期（成果不進系統）。
           有對應 task PR（PR-PER-TASK：task_pr.py 寫的 PR 紀錄沿用本檔名；本 repo 帳號、非 fork、base main 的 OPEN PR，head＝該分支）
           → 不論分支是否還在本機，一律歸該 PR 的負責方（同 pr 項：review／推進器／使用者／swe 解衝突…），狀態 QUEUED（由 pr 項追蹤與推送，不重複推）。
           task_pr.py 的 PR 紀錄（含 BODY_MARK）但本輪沒有 gh PR 資料（帳號查不到／gh pr list 失敗且無快取）→ QUEUED、本輪不稽核（不進 hold／platform 分支，PR-706）。
           沒有 task PR：verify-fail 比合併單新 → triage（推進器規則 10 以 swe-fix-start.sh 開 swe）；
           docs/coordination/.pump/hold-batch 存在（批次停用、task PR 流程上線）→ ORPHAN（應以 migrate_merge_tickets.py 轉 task PR 或交 lead）；
           否則平常 platform（規則 10 批次，回退用）。
  pr       開著的 PR（gh pr list）：batch-* → 推進器規則 10b（狀態讀 .pump/prstate-<id>）；pr/* 與 swe 的 task PR（<TaskID>-…／出版線修正分支，pr_lib.own_task_pr；
           本 repo 帳號、非 fork、base main）→ 規則 10b-pr（狀態讀 .pump/prq-scan）。task PR 的 `PR WAIT … conflict` → swe（無 swe tab 時 lead）在原 worktree 解衝突。依狀態定負責方：WAIT 無判定 → review tab（或推進器開 review）；user-merge → 使用者；APPROVED／MERGED → 推進器；
           REJECTED → 交接單的角色（-coordinator／-pm；輪數上限 `（輪數上限：交 lead` → lead，NEXT pr-round-limit）；FAIL → triage。其他 head 或外部帳號 → ORPHAN（沒有負責機制）。
           等 review（純 PR WAIT、無判定）且 statusCheckRollup 全部跑完（同一次 gh pr list 多取此欄）、review 佇列 REVIEW_MAX_AGE（2700 秒）內有動靜
           （.review-started 開工、review-verdict-* 判定、patrol.log 的 [review] start／review tab close，或 review tab 正在審）→ QUEUED，備註佇列位置
           （review_queue.py；2026-12-20 #426～#428 依序等審被判 STALE）；佇列超過該時間沒動 → 照常 STALE。
           `PR WAIT … 暫緩合併（` → QUEUED（PR 紀錄「**暫緩合併：**」行，2026-12-23 PR-HOLD；寫入者解除前不催，NEXT pr-hold）。正在審的 PR 以開工時間算進展。
           被取代：task PR 的 Task ID 另有編號較大的本 repo 帳號 OPEN task PR → lead（NEXT pr-superseded：以 scripts/py/pr_close.py --superseded-by 關閉；
           使用者 2026-12-13「非資源/決策的 PR ，自動請 sa/pm/lead 安排人員關」），優先於上列狀態。
  backlog  backlog Pending／Redo 且沒有 swe 在做（swe tab 的最新派工單、<ID>-* worktree 未合入、未合入的合併單分支、OPEN PR head <ID>-*、
           Redo 的 .redo-<ID> 開工紀錄晚於驗收檔，同 redo_handled）→ 負責 lead（Redo 需求待釐清 → pm，同 needs_clarify；釐清完成註明不需重派、或 backlog 列含 [no-redo-dispatch]（redo_hold.py）→ 結）。
           名額（CAP 2，Redo 保留 1，同規則 3；CAP 2 時有 Redo 則 Pending 最多 1）已滿 → QUEUED（排隊，不算逾時）；有空位時依 backlog 順序取前幾項為「待派工」，
           最後進展＝最近一次派工（*-swe-<n>.md）或交合併單（名額空出）的時間。
狀態：OK（未結、門檻內有進展）／QUEUED（依設計排隊；backlog 名額已滿，或合併單已交給 task PR 追蹤）／STALE（超過門檻沒有進展）／ORPHAN（沒有對應角色、角色的 tab 不存在、負責機制被暫停）／
      EXPIRED（過期，只列清單）。rel-swe 單 tab 不存在、沒有 swe 在做，但活著的 rel-swe-* tab ≥ REL_CAP → QUEUED（rel-triage 排隊；有空位仍 ORPHAN）。herdr 查不到時不判 tab 不存在（不當成 ORPHAN），在備註註明。
      swe／rel-swe 單的 tab 已關，但另一個活著的 swe 依 blocker_worked.worker（派工單分支／worktree 欄、Task ID、pane cwd）在做 → 歸該 swe，不判 ORPHAN。
門檻（STALE_MIN，分鐘）：預設 60——各角色一輪工作（讀單、裁決、派工）在 1 小時內應有可見產出，且長於推進器既有催促冷卻（600～1800 秒），
  避免與規則 3／3c 的催促重疊；出版阻斷 30——同規則 3d／3e 的 1800 秒催促與「出版阻斷優先」；使用者合併（user-merge）1440——等使用者在
  GitHub 按 Merge，使用者不在場時不應每小時催，一天提醒 coordinator 一次。
推進器規則（pump.sh 一行呼叫 `pump` 子命令，push 由 bash 端既有 push() 執行，冷卻沿用 push 的 key 檔）：
  STALE → 推負責角色（每個角色一則彙整訊息，key workaudit-<角色>，冷卻＝該角色項目的最小門檻）；
  已推過（key 檔時間晚於「最後進展＋門檻」）仍 STALE 且逾時 ≥ 門檻×ESCALATE_X（2）→ 【回覆 coordinator】交 coordinator；
  逾時 ≥ 門檻×FORCE_ESCALATE_X（4）一律交 coordinator（負責角色一直忙碌、push 送不出時，同規則 3e「一律上報」）；
  負責方不是 pane（使用者、推進器）→ STALE 直接交 coordinator；ORPHAN → 直接交 coordinator（key workaudit-coordinator，冷卻 COORD_COOLDOWN_S）。
  觸發：推進器每輪（事件＋600 秒備援）；本子命令自帶 POLL_S（300 秒）節流（門檻以 30 分鐘起跳，5 分鐘粒度足夠）。gh 結果快取 GH_TTL_S（600 秒）。
用法：work_audit.py --root R [report]   人讀報告；最後一行 `WORKAUDIT OK <未結數>` | `WORKAUDIT STALE <k> ORPHAN <j> OPEN <n> EXPIRED <m>`
      work_audit.py --root R pump       推進器：每行 `<key>\\t<冷卻秒>\\t<pane>\\t<訊息>`（沒有動作不印）
      work_audit.py --root R jsonl      dashboard：每項一行 JSON（只讀 gh 快取，不連網、不寫檔）
結束碼：0（含有 STALE／ORPHAN）；2 參數錯誤。唯讀：只讀 git／檔案／herdr list／gh；pump 子命令只寫 .pump/workaudit-* 狀態檔與 patrol.log。
"""
import calendar
import glob
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

sys.dont_write_bytecode = True   # 唯讀承諾（report／jsonl）：import pr_lib／pr_pump 不在 scripts/py 留 __pycache__（dashboard 沙盒的 git status 會變）
sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402
from close_marker import CLOSE_RE  # noqa: E402,F401  單一定義（含 **完成：**，2026-12-20）
import blocker_backport as BB  # noqa: E402
import blocker_worked as BW  # noqa: E402  swe 單的 tab 已關但另有 swe 在做（同推進器規則 3e，2026-12-21 D-060-backport）
import redo_hold  # noqa: E402  backlog 列含 [no-redo-dispatch] → Redo 不催（2026-12-20 REDO-hold-SA-058）
import redo_stale  # noqa: E402
import swe_cap as SC  # noqa: E402
import pr_pump as P  # noqa: E402
import park_wait as PW  # noqa: E402  等前置 PR 停放的 swe 單（2026-12-24 PROC-park-waiting-swe）
import swe_facts as SF  # noqa: E402  lead 裁決停放（held，2026-12-26 SWE-hold）：tab 已關不算 ORPHAN
import review_queue as RQ  # noqa: E402  等 review 的 PR：佇列在動 → QUEUED（2026-12-20 #426～#428）
import review_state as RS  # noqa: E402  審查分頁紀錄（多分頁：每個 PR 各自判斷，2026-12-24）

STALE_MIN = {"handoff": 60, "swe": 60, "merge": 60, "pr": 60, "backlog": 60, "batch": 60, "blocker": 30, "pr-user": 1440}
ESCALATE_X = 2
FORCE_ESCALATE_X = 4
HANDOFF_WINDOW_S = 72 * 3600      # 同規則 3c 的 72 小時
BLOCKER_WINDOW_S = 7 * 86400      # 同 lib-roles.sh BLOCKER_WINDOW_S
POLL_S = 300
GH_TTL_S = 600
COORD_COOLDOWN_S = 3600
MSG_MAX_ITEMS = 8
CAP = 2                           # 同 lib-roles.sh CAP 預設；main() 依 swe_cap.py 設定檔覆寫（使用者 2026-12-13 動態調整）
REL_CAP = L.REL_CAP               # 同 lib-roles.sh REL_CAP（rel-swe-<n>，不計入 CAP）

# 常駐角色 → pane（正本 reference/roles.md「Pane ID」表；lib-roles.sh RESIDENT／COORD_PANE／PLAT_PANE；測試交叉比對）
ROLE_PANES = {"coordinator": L.COORD_PANE, "lead": "wD:pT", "pm": L.PM_PANE, "sa": L.SA_PANE, "platform": "wD:pZ", "triage": L.TRIAGE_PANE, "architect": "wD:p3BK"}
# 臨時角色：以 tab label 辨識（qa：tab qa；review：開工紀錄的 pane；swe-N：tab swe-<N>；出版專用 rel-triage／rel-pm／rel-swe-N，2026-12-10）
#   rel-triage／rel-pm 用完即關：pane 欄填 label（推進器 push 遇 rel-* 改由 rel_start.py 找 tab 或開 tab），tab 不在不算 ORPHAN
EPHEMERAL_ROLES = ("qa", "review", "swe-N", "rel-triage", "rel-pm", "rel-swe-N")
REL_ROLES = (L.REL_TRIAGE, L.REL_PM)
# 尾碼比對取最左邊的「-」：X-rel-pm.md → rel-pm（不是 pm）、X-rel-swe-3.md → rel-swe-3（不是 swe-3）
SUFFIX_RE = re.compile(r"-(rel-triage|rel-pm|rel-swe-[0-9]+|lead|architect|pm|sa|triage|platform|coordinator|qa|swe-[0-9]+)\.md$")
REL_BLOCKER_RE = re.compile(r"^(RELEASE-fail-|REGRESS-)")   # 出版線阻斷單 → rel-triage
SKIP_RE = re.compile(r"(-merge-platform|-swe-ommd|-verify-fail|-deploy-fail)\.md$|^PR-[0-9]+-review\.md$|procedure|template", re.I)
NOFIX_RE = re.compile(r"\*\*不需修[：:](\*\*|[^*\n]+\*\*)")   # **不需修：** 理由，或粗體包整句 **不需修：理由**（2026-12-19 triage 寫法）
TASK_ID_RE = re.compile(r"Task ID(?::|：)\**\s*`?([A-Z]+-[0-9]+[a-z]?)")                  # 同 lib-roles.sh TASK_RE（backlog ID）
SWE_TID_RE = re.compile(r"(?m)^\*\*Task ID(?::|：)\*\*\s*`?([A-Za-z0-9][A-Za-z0-9._-]{0,63})")  # 同 blk_tid：派工單 Task ID 可為非 backlog ID（DEVELOP-REGRESS-37237a7-mainfix）
BRANCH_RE = re.compile(r"^\s*(?:[-*]\s*)?\**(?:Branch(?: name)?|分支)\**\s*(?::|：)\s*\**\s*`?([A-Za-z0-9][A-Za-z0-9._/-]*)", re.M)
WT_RE = re.compile(r"^\s*(?:[-*]\s*)?\**Worktree(?: path)?\**\s*(?::|：)\s*\**\s*`?(/[^`\s（(]+)", re.M)
BLOCKER_LATEST = ("RELEASE-fail-*-triage.md", "INTEGRATE-fail-*.md", "DEVELOP-TEST-fail-*-triage.md")   # 同 BLOCKER_LATEST_GLOBS
BLOCKER_WINDOW = ("BATCH-*-test-fail-triage.md", "INTEGRATE-*-deploy-fail.md")                           # 同 BLOCKER_WINDOW_GLOBS（3d 只取 INTEGRATE-*）
BLOCKER_STATUS = ("RELEASE-fail-*-triage.md", "REGRESS-*-triage.md")                                    # release-status.sh 列出的
NEXT = {
    "handoff": "Read 該單，依單上要求裁決／派工／執行；完成在 Reply 寫結案（**Done：**…）或派出的交接單絕對路徑",
    "swe": "依派工單繼續：改 code → commit → task_pr.py 開 PR（build／test 由 CI 判定）",
    "handoff-triage": "Read 該單，依單上要求裁決／派工；完成在 Reply 寫「**不需修：** <理由>」或派出的修正單絕對路徑（triage 單只認這兩種，**Done** 不算結案）",
    "blocker": "依 TRIAGE-procedure.md 處理，在該單 Reply 寫派出的修正單絕對路徑或「**不需修：** <理由>」（**Done** 不算結案）",
    "merge": "platform 下一輪批次會收；若批次卡住請查 BATCH 單",
    "merge-hold": "批次已停用（hold-batch）、task PR 流程已上線，但此合併單沒有 task PR：coordinator 執行 scripts/py/migrate_merge_tickets.py 轉成 task PR，或交 lead 裁決（作廢／派 swe 以 task_pr.py 開 PR）",
    "merge-pr": "由對應的 task PR 負責（見同分支的 pr 項）；推送與逾時以 pr 項為準",
    "pr-conflict": "task PR 與 main 衝突：推進器推負責該分支的 swe tab；沒有 → 寫衝突退回單，規則 10 以 swe-fix-start.sh 開 swe 在原 worktree git merge main、解衝突、task_pr.py 重推；不得代解",
    "pr-merged-unsynced": "task PR 已在 GitHub 合併、本機尚未收尾：推進器 worker（land_merged_tasks）每輪自動以 pr-merge.sh 收尾；持續失敗 → platform 依 patrol.log 的 [pr] FAIL 行處理、必要時交 triage",
    "pr-closed": "task PR 已關閉（未合併），也沒有新的 OPEN PR：lead 裁決——續做（派 swe 在原 worktree 以 task_pr.py open 重開）或撤下（backlog 寫理由、PR 紀錄移 handoff/archive/）",
    "batch": "依批次單從尚未完成的步驟繼續",
    "backlog": "依 backlog 順序派工（next_n swe 開 swe tab＋派工單）",
    "backlog-clarify": "依 CLARIFY-procedure-pm.md 釐清，Reply 寫 **釐清完成：**",
    "pr-review": "review tab 依 PR-<n>-review.md 寫判定（推進器規則 10b／10b-pr 會開 review tab）",
    "pr-user": "等使用者在 GitHub 按 Merge；必要時以【上報使用者】提醒",
    "pr-hold": "PR 紀錄有「**暫緩合併：**」行（審查與 CI 照常、不合併）：解除條件成立時由寫入者（PM 裁決或 lead）移除該行，下一輪照常合併",
    "pr-pump": "推進器規則 10b／10b-pr 應已自動處理，請查 patrol.log 與 .pump/prq-scan",
    "pr-superseded": "已被 PR #{m} 取代（同一 Task ID 有較新的 OPEN task PR）：lead 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py {n} "
                     "--superseded-by {m} --reason \"由 #{m} 取代\"` 關閉（不需使用者；使用者 2026-12-13）",
    "pr-round-limit": "退回已達輪數上限：lead Read handoff/<ID>-round-limit-lead.md 檔尾最新「## 退回第 N 次（head …）」段，在其後寫 `**裁決：** <該 head 40 位> 續做|作廢|排除 <理由>`"
                      "（只對該 head 有效；同一 PR 續做最多有效 2 次）；作廢／排除 → 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py "
                      "{n} --reason \"<裁決理由>\"` 關閉（不需使用者；使用者 2026-12-13），續做 → 推進器在同一分支再開 swe；"
                      "backlog 狀態、後續單、PR 紀錄封存依 roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表（延期≠作廢）",
    "pr-orphan": "此 PR 的 head 不是 batch-*／pr/*（或非本 repo 帳號），沒有推進器規則處理：決定由誰審查合併或關閉",
}


def now_ts():
    v = os.environ.get("WORKAUDIT_NOW", "").strip()
    return float(v) if re.fullmatch(r"[0-9]+(\.[0-9]+)?", v) else time.time()


def mtime(p):
    try:
        return Path(p).stat().st_mtime
    except OSError:
        return 0.0


def read(p):
    try:
        return Path(p).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""


def reply_region(text):
    """同 pump.sh is_reply_done 的 awk：「## Reply」開頭的行之後、到下一個「## 」標題之前（可有多段）。"""
    out, on = [], False
    for line in text.splitlines():
        if line.startswith("## Reply"):
            on = True
            continue
        if line.startswith("## "):
            on = False
            continue
        if on:
            out.append(line)
    return out


def reply_done_triage(text, hdir):
    """規則 3c／3d is_reply_done：Reply 區有交接單絕對路徑或 **不需修：**／**不需修：<理由>**（冒號全形／半形皆可，同 pump.sh is_reply_done）。"""
    return any(hdir in ln or NOFIX_RE.search(ln) for ln in reply_region(text))


ROUND_TAIL_RE = re.compile(r"^## 退回第 \d+ 次")   # pr_lib.round_limit 追加在 ## Reply 之後的段


def round_tail(text):
    """最後一個「## 」段是 pr_lib.round_limit 追加的「## 退回第 N 次…」段 → 該段內容（lead 依 NEXT pr-round-limit 在其後寫裁決／結案）；否則 []。
    2026-12-18 SA-096-round-limit-lead.md：Done 寫在檔尾退回段之後，reply_region 看不到 → 永遠 STALE。"""
    lines = text.splitlines()
    heads = [i for i, ln in enumerate(lines) if ln.startswith("## ")]
    return lines[heads[-1] + 1:] if heads and ROUND_TAIL_RE.match(lines[heads[-1]]) else []


def reply_closed(text, hdir, self_path, name=""):
    """一般交接單：Reply 區（含檔尾追加的退回段，round_tail）有結案標記（CLOSE_RE），或引用其他交接單的絕對路徑（已派出／轉交）。"""
    for ln in reply_region(text) + round_tail(text):
        if CLOSE_RE.match(ln):
            return True
        if hdir in ln and ln.replace(self_path, "").find(hdir) >= 0:
            return True
        if name.endswith("-exclude-pm.md") and "PLAN OK" in ln:
            return True
    return False


def role_of(name):
    """交接單檔名 → 負責角色（swe-<N> 原樣回傳）；不是工作單（合併單、試跑、退回檔、review 單、程序與範本）或尾碼不對 → None。"""
    if SKIP_RE.search(name):
        return None
    m = SUFFIX_RE.search(name)
    return m.group(1) if m else None


def swe_tid(text, name):
    """派工單 → Task ID（同 lib-roles.sh blk_tid：**Task ID:** 欄；沒有則檔名去掉 -swe-<n>）。"""
    m = SWE_TID_RE.search(text)
    # **Task ID:** 欄誤寫成分支名（SA-208-swe-20261249）時也去掉 -swe-<n>，否則查不到 backlog 狀態（2026-12-13 作廢任務被判 ORPHAN）
    return re.sub(r"-(rel-)?swe-[0-9]+$", "", m.group(1)) if m else re.sub(r"-(rel-)?swe-[0-9]+\.md$", "", name)


def word_re(token):
    return re.compile(r"(?<![A-Za-z0-9_-])" + re.escape(token) + r"(?![A-Za-z0-9_])")


def fmt_t(t, now):
    if not t:
        return "—"
    return f"{time.strftime('%m-%d %H:%M', time.localtime(t))}（{int((now - t) // 60)} 分前）"


class Item:
    __slots__ = ("kind", "id", "owner", "pane", "opened", "progress", "evidence", "status", "note", "thr", "next", "path")

    def __init__(self, kind, id_, owner, pane, opened, progress, evidence, thr, next_, note="", path=""):
        self.kind, self.id, self.owner, self.pane = kind, id_, owner, pane
        self.opened, self.progress, self.evidence = opened, progress, evidence
        self.thr, self.next, self.note, self.path = thr, next_, note, path
        self.status = "OK"

    def age_min(self, now):
        return int((now - self.progress) // 60)


class Facts:
    """一次收集本輪需要的事實（git／檔案／herdr／gh），各類型判定共用。"""

    def __init__(self, root, now, gh_mode="live"):
        self.ctx = L.Ctx(root)
        self.root, self.now = Path(root), now
        self.hdir = str(self.ctx.handoff) + "/"
        self.notes = []
        self.rs = self.ctx.rs
        self._herdr()
        self._git()
        self._gh(gh_mode)
        self.backlog = self._backlog()
        self.hold = (self.ctx.pump_dir / "hold-batch").exists()
        self._slots = None

    # ── herdr ──
    def _herdr(self):
        tabs = L.run_json(["herdr", "tab", "list", "--workspace", L.WS], timeout=30)
        panes = L.run_json(["herdr", "pane", "list", "--workspace", L.WS], timeout=30)
        try:
            self.tabs = {t["label"]: t["tab_id"] for t in tabs["result"]["tabs"]}
            self.panes = {p["pane_id"] for p in panes["result"]["panes"]}
            self.herdr_raw = (tabs["result"], panes["result"])
        except (TypeError, KeyError):
            self.tabs = self.panes = self.herdr_raw = None
            self.notes.append("herdr tab／pane list 失敗：本輪不判定 tab 是否存在")

    def tab_exists(self, label):
        return None if self.tabs is None else label in self.tabs

    def pane_exists(self, pane):
        return None if self.panes is None else pane in self.panes

    def swe_slots(self):
        """同 lib-roles.sh swe_slots 的第 1 欄（活著的 (rel-)swe-* tab，swe-ommd 除外）與第 8 欄（最新派工單）；其餘欄填 -。"""
        if self._slots is None:
            rows = []
            for lbl in sorted(self.tabs or {}):
                if not re.fullmatch(r"(rel-)?swe-.+", lbl) or lbl == "swe-ommd":
                    continue
                hs = sorted((q for q in self.ctx.handoff.glob(f"*-{glob.escape(lbl)}.md") if role_of(q.name) == lbl), key=mtime)   # *-swe-N.md 不含 *-rel-swe-N.md
                rows.append("\t".join([lbl] + ["-"] * 6 + [str(hs[-1]) if hs else "-"]))
            self._slots = "\n".join(rows)
        return self._slots

    def worked_by(self, path):
        """swe 單的 tab 已關：另一個活著的 swe 依 blocker_worked 判定（分支／worktree 欄、Task ID、pane cwd）在做 → (label, 理由)｜None。"""
        if self.tabs is None:
            return None
        return BW.worker(str(self.root).rstrip("/"), str(path), self.swe_slots(), self.herdr_raw)

    # ── git ──
    def _git(self):
        g = self.ctx.git
        self.has_main = g("rev-parse", "-q", "--verify", "refs/heads/main")[0] == 0
        rc, out, _ = g("worktree", "list", "--porcelain")
        self.wts, cur = {}, None
        for ln in out.splitlines() if rc == 0 else []:
            if ln.startswith("worktree "):
                cur = ln[9:]
                self.wts[cur] = ""
            elif ln.startswith("branch refs/heads/") and cur:
                self.wts[cur] = ln[18:]
        rc, out, _ = g("for-each-ref", "refs/heads", "--format=%(refname:short)%09%(committerdate:unix)")
        self.branches = {}
        for ln in out.splitlines() if rc == 0 else []:
            b, _, t = ln.partition("\t")
            self.branches[b] = float(t or 0)
        rc, out, _ = g("branch", "--merged", "main", "--format=%(refname:short)") if self.has_main else (1, "", "")
        self.merged = set(out.split()) if rc == 0 else set()
        lim = int(self.now - BLOCKER_WINDOW_S - 3600)
        rc, out, _ = g("log", "main", f"--since=@{lim}", "--format=%ct%x09%s", "--", f"{self.rs}/crates") if self.has_main else (1, "", "")
        self.code_commits = [(float(a), s) for a, _, s in (ln.partition("\t") for ln in out.splitlines())] if rc == 0 else []
        rc, out, _ = g("log", "--all", f"--since=@{int(self.now - HANDOFF_WINDOW_S - 3600)}", "--format=%ct%x09%h%x09%s")
        self.all_commits = []
        for ln in out.splitlines() if rc == 0 else []:
            f = ln.split("\t", 2)
            if len(f) == 3:
                self.all_commits.append((float(f[0]), f[1], f[2]))
        rc, out, _ = g("log", "main", "--diff-filter=A", f"--since=@{lim}", "--name-only", "--format=@%ct", "--", "handoff") if self.has_main else (1, "", "")
        self.added, t = {}, 0.0
        for ln in out.splitlines() if rc == 0 else []:
            if ln.startswith("@"):
                t = float(ln[1:])
            elif ln.startswith("handoff/"):
                n = ln[8:]
                self.added[n] = min(self.added.get(n, t), t)
        rc, out, _ = g("ls-tree", "--name-only", "main", "handoff/") if self.has_main else (1, "", "")
        self.on_main = {x[8:] for x in out.split("\n") if x.startswith("handoff/")} if rc == 0 else set()
        rc, out, _ = g("ls-tree", "--name-only", "main", "docs/batches/") if self.has_main else (1, "", "")
        self.batch_reports = {Path(x).stem for x in out.split("\n") if x} if rc == 0 else set()

    def created(self, path):
        """同 lib-roles.sh blk_created：git 首次加入 main 與 mtime 取較早者；在 main 上但視窗內沒有加入紀錄 → 0（早於視窗）。"""
        name, m = Path(path).name, mtime(path)
        g = self.added.get(name)
        if g is None:
            return 0.0 if name in self.on_main else m
        return min(g, m)

    def branch_open(self, b):
        """分支存在且不是 main 的祖先。"""
        return b in self.branches and b not in self.merged

    def code_landed(self, id_, since):
        """同 blk_closed：main 在 since−3600 之後有標題含該 ID（整詞）的程式碼 commit。"""
        r = word_re(id_)
        return any(t >= since - 3600 and r.search(s) for t, s in self.code_commits)

    # ── gh ──
    def _gh(self, mode):
        cache = self.ctx.pump_dir / "workaudit-gh.json"
        data = None
        try:
            data = json.loads(cache.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            data = None
        fresh = data is not None and self.now - mtime(cache) < GH_TTL_S
        if mode == "live" or (mode == "cache-refresh" and not fresh):
            prs = L.run_json(["gh", "pr", "list", "--state", "open", "--limit", "100", "--json",
                              "number,title,headRefName,headRefOid,author,isCrossRepository,baseRefName,updatedAt,statusCheckRollup"], timeout=60, cwd=str(self.root))
            login = L.gh_login() if isinstance(prs, list) else ""
            if isinstance(prs, list) and not login:
                # AUDIT-empty-login：帳號查不到 → own_pr 全 False、task PR 全空，會把開著的 PR 誤判已關閉；不寫快取
                self.notes.append("gh 帳號（gh api user）查不到：本輪不稽核 PR")
                data = None
            elif isinstance(prs, list):
                data = {"login": login, "prs": prs}
                if mode == "cache-refresh":
                    try:
                        cache.parent.mkdir(parents=True, exist_ok=True)
                        tmp = cache.with_suffix(".tmp")
                        tmp.write_text(json.dumps(data, ensure_ascii=False), encoding="utf-8")
                        os.replace(tmp, cache)
                    except OSError:
                        pass
            elif data is not None:
                self.notes.append("gh pr list 失敗：沿用上一輪快取")
        if not isinstance(data, dict) or not isinstance(data.get("prs"), list) or not data.get("login"):
            self.prs, self.login = None, ""
            self.notes.append("沒有 gh PR 資料：本輪不稽核 PR")
        else:
            self.prs, self.login = data["prs"], data.get("login") or ""

    def pr_time(self, p):
        try:
            return float(calendar.timegm(time.strptime(p.get("updatedAt") or "", "%Y-%m-%dT%H:%M:%SZ")))
        except (ValueError, TypeError):
            return 0.0

    # ── backlog ──
    def _backlog(self):
        """[(ID, Status, 順序)]：依表頭找 Status 欄（找不到退回 lib-roles.sh backlog_status 的寫法：ID 後 1～2 欄）。"""
        rows, col = [], None
        for ln in read(self.root / self.rs / "docs" / "requirements" / "backlog.md").splitlines():
            if not ln.startswith("|"):
                continue
            cells = [c.strip() for c in ln.strip().strip("|").split("|")]
            if cells and cells[0] == "ID" and "Status" in cells:
                col = cells.index("Status")
                continue
            if not cells or not re.fullmatch(r"[A-Za-z]+-[0-9A-Za-z-]+", cells[0]):
                continue
            st = cells[col] if col is not None and col < len(cells) else next(
                (c for c in cells[2:4] if c in ("Pending-Impact", "Pending", "In Progress", "Deployed", "Done", "Redo", "Verified")), "")
            rows.append((cells[0], st, len(rows)))
        return rows

    def backlog_status(self, id_):
        return next((s for i, s, _ in self.backlog if i == id_), None)


# ── 各類型 ─────────────────────────────────────────────────────────────

def handoff_files(f):
    try:
        return sorted(p for p in f.ctx.handoff.iterdir() if p.is_file() and p.suffix == ".md")
    except OSError:
        return []


def merge_branch(f, path, id_):
    """合併單的分支：**Branch:**／分支欄 → **Worktree:** 欄的 worktree 分支 → <TaskID>-* worktree（同 mr_wt，swe-ommd 排最後）。"""
    text = read(path)
    m = BRANCH_RE.search(text)
    if m:
        return m.group(1)
    m = WT_RE.search(text)
    if m:
        w = m.group(1).rstrip("/")
        w = w[: -len("/" + f.rs)] if w.endswith("/" + f.rs) else w
        if w in f.wts:
            return f.wts[w]
    c = sorted((w for w in f.wts if Path(w).name.startswith(id_ + "-")), key=lambda w: w.endswith("-swe-ommd"))
    return f.wts[c[0]] if c else ""


def task_prs(f):
    """本 repo 帳號、非 fork、base main 的 OPEN 變更分支 PR（task／fix）：head 分支 → PR（同 pr_pump.worker 的候選條件 pr_lib.own_task_pr）。"""
    return {p.get("headRefName"): p for p in (f.prs or []) if L.own_task_pr(p, f.login)}


RECORD_PR_RE = re.compile(r"^\*\*PR(?::|：)\*\*\s*#([0-9]+)", re.M)


def task_record_item(f, path, id_, prq):
    """task_pr.py 的 PR 紀錄、但分支沒有 OPEN PR（2026-12-10 B5）→ Item 或 None（已收尾 → None，由呼叫端列 EXPIRED）。
    依推進器 worker 的結果（prq-scan）與收尾標記判斷，不另查 GitHub：
      .pump/task-landed-<n> 存在 → 已合入並收尾；prq-scan 有「PR MERGED（未收尾）」→ 已合併未同步，交推進器／platform；
      其他（PR 已關閉、或合併超過 7 天仍未收尾）→ 交 lead 裁決。"""
    m = RECORD_PR_RE.search(read(path))
    n = m.group(1) if m else ""
    if n and (f.ctx.pump_dir / f"task-landed-{n}").exists():
        return None
    r = prq.get(n)
    if r and r[3].startswith("PR MERGED"):
        return Item("merge", id_, "推進器（無法收尾時 platform）", ROLE_PANES["platform"], mtime(path), mtime(path),
                    f"task PR #{n} 已在 GitHub 合併、本機未收尾", STALE_MIN["merge"], NEXT["pr-merged-unsynced"], path=str(path))
    return Item("merge", id_, "lead", ROLE_PANES["lead"], mtime(path), mtime(path),
                f"task PR #{n or '?'} 沒有 OPEN PR（已關閉，或合併後超過 7 天未收尾）", STALE_MIN["merge"], NEXT["pr-closed"], path=str(path))


def audit_merges(f, items, expired):
    open_heads = {p.get("headRefName") for p in (f.prs or [])}
    tprs = task_prs(f)
    prq = {r[0]: r for r in (P.read_results(f.ctx) or [])}
    for path in handoff_files(f):
        if not path.name.endswith("-merge-platform.md"):
            continue
        id_ = path.name[: -len("-merge-platform.md")]
        b = merge_branch(f, path, id_)
        p = tprs.get(b)
        if p:   # 有對應 task PR：歸 PR 的負責方，不判 ORPHAN／EXPIRED（分支已不在本機也一樣）
            n = str(p.get("number"))
            r = prq.get(n)
            who, _, _, _ = pr_owner(f, (r[4] or r[3]) if r else "", n, p.get("headRefOid") or "")
            it = Item("merge", id_, f"{who}（task PR #{n}）", None, mtime(path), max(mtime(path), f.pr_time(p)),
                      f"task PR #{n}（head {b}）", STALE_MIN["merge"], NEXT["merge-pr"], path=str(path))
            it.status, it.note = "QUEUED", f"由 task PR #{n} 負責（見 PR #{n} 項）"
            items.append(it)
            continue
        if L.BODY_MARK in read(path) and f.prs is None:   # task PR 紀錄、本輪沒有 gh PR 資料：不得落入 hold／platform 分支誤判 ORPHAN（PR-706 review）
            it = Item("merge", id_, "task PR（gh 資料不可用）", None, mtime(path), mtime(path),
                      f"task PR 紀錄（head {b or '?'}）", STALE_MIN["merge"], NEXT["merge-pr"], path=str(path))
            it.status, it.note = "QUEUED", "沒有 gh PR 資料：本輪不稽核此 task PR 紀錄"
            items.append(it)
            continue
        if L.BODY_MARK in read(path):   # task PR 紀錄、沒有 OPEN PR：已合併未同步／已關閉（不叫人跑 migrate）
            it = task_record_item(f, path, id_, prq)
            if it is None:
                expired.append((path, f"task PR 已合入並收尾（{b or '分支已刪'}）"))
            else:
                items.append(it)
            continue
        if b.endswith("-swe-ommd"):
            expired.append((path, f"swe-ommd 試跑分支 {b}（成果不進系統）"))
            continue
        if not b or b not in f.branches:
            expired.append((path, f"分支 {b or '（查不到）'} 不存在"))
            continue
        if not f.branch_open(b):
            expired.append((path, f"分支 {b} 已合入 main"))
            continue
        vf = f.ctx.handoff / f"{id_}-verify-fail.md"
        prog = max(mtime(path), f.branches.get(b, 0), mtime(vf))
        ev = f"分支 {b} 最新 commit／合併單更新"
        if mtime(vf) > mtime(path):
            items.append(Item("merge", id_, "triage", ROLE_PANES["triage"], mtime(path), prog, ev + "；verify-fail 待修",
                              STALE_MIN["merge"], "推進器規則 10 應以 swe-fix-start.sh 開 dev-N；未開成請派 swe 接續同一分支", path=str(path)))
        elif f.hold:
            if b in open_heads:   # 有 OPEN PR 但不是 task PR 的候選（外部帳號、fork、base 不是 main）：由該 PR 項判定
                it = Item("merge", id_, "PR 流程", None, mtime(path), prog, ev + "；分支有 OPEN PR", STALE_MIN["merge"], NEXT["merge"], path=str(path))
                it.note = "hold-batch：由該分支的 PR 負責（見 pr 項）"
                items.append(it)
                continue
            it = Item("merge", id_, "新流程（PR-PER-TASK）", None, mtime(path), prog, ev, STALE_MIN["merge"], NEXT["merge-hold"], path=str(path))
            it.status = "ORPHAN"
            it.note = "批次已停用（hold-batch），此合併單沒有 task PR：跑 migrate_merge_tickets.py 或交 lead"
            items.append(it)
        else:
            items.append(Item("merge", id_, "platform", ROLE_PANES["platform"], mtime(path), prog, ev, STALE_MIN["merge"], NEXT["merge"], path=str(path)))


def record_branches(f):
    """PR 紀錄（handoff/*-merge-platform.md 與 handoff/archive/*-merge-platform*.md）的分支欄集合。
    派工單以 Task ID 推不出紀錄檔名時，改以分支對上（2026-12-19 兩例被判 ORPHAN、coordinator 手補 Done：PARITY-swe-20261809.md 的紀錄是
    PARITY-swe-merge-platform.md（task_pr.py open 以分支推得 ID）；RELEASE-v0.7.0-swe-20261811-swe-20261816.md 的 Task ID 本身是 fix 分支名，
    swe_tid 去掉 -swe-<n> 後成 RELEASE-v0.7.0，查不到已歸檔的 PR #379 紀錄）。"""
    out = set()
    for p in list(f.ctx.handoff.glob("*-merge-platform.md")) + list((f.ctx.handoff / "archive").glob("*-merge-platform*.md")):
        m = BRANCH_RE.search(read(p))
        if m:
            out.add(m.group(1))
    return out


def blocker_set(f):
    """出版阻斷單路徑集合：規則 3d（最新／視窗）＋ release-status.sh 列出的。"""
    files = handoff_files(f)
    out = set()
    lim = f.now - BLOCKER_WINDOW_S
    for g in BLOCKER_LATEST:
        c = [p for p in files if Path(p).match(g)]
        if c:
            out.add(max(c, key=mtime))
    for g in BLOCKER_WINDOW:
        out |= {p for p in files if Path(p).match(g) and mtime(p) >= lim}
    for g in BLOCKER_STATUS:
        out |= {p for p in files if Path(p).match(g)}
    return out


def evidence(f, path, stem, created, texts):
    """最後進展與證據：單本身更新、衍生單、相關 PR、相關 commit。"""
    best = (mtime(path), "單本身更新")
    r = word_re(stem)
    derived_swe = []
    for p, (t, txt) in texts.items():
        if p == path or t < created or not r.search(txt):
            continue
        lab = "衍生 swe 單" if re.search(r"-swe-[0-9]+\.md$", p.name) else "衍生單"
        if lab == "衍生 swe 單":
            derived_swe.append(p.name)
        if t > best[0]:
            best = (t, f"{lab} {p.name}")
    for p in f.prs or []:
        if stem.lower() in ((p.get("title") or "") + " " + (p.get("headRefName") or "")).lower():
            t = f.pr_time(p)
            if t > best[0]:
                best = (t, f"PR #{p.get('number')}")
    for t, h, s in f.all_commits:
        if t >= created and r.search(s) and t > best[0]:
            best = (t, f"commit {h} {L.safe_text(s, 40)}")
    return best[0], best[1] + (f"（已有 swe 單：{', '.join(derived_swe[:3])}）" if derived_swe else "")


def audit_handoffs(f, items, expired, blockers):
    files = handoff_files(f)
    lim = f.now - HANDOFF_WINDOW_S
    texts = {}
    for p in files:
        t = mtime(p)
        if t >= lim:
            texts[p] = (t, read(p))
    merged_tids = set()   # 合併單的 **Task ID:** 欄（合併單另名時，如 SA-205-merge-platform.md 交的是 SA-205-…-defect，同 lib-roles.sh 以合併單欄位認任務）
    for p in f.ctx.handoff.glob("*-merge-platform.md"):
        m = SWE_TID_RE.search(read(p))
        if m:
            merged_tids.add(m.group(1))
    rec_branches = record_branches(f)
    by_task = {}
    for p in files:
        if re.search(r"-(rel-)?swe-[0-9]+\.md$", p.name) and p in texts:
            by_task.setdefault(swe_tid(texts[p][1], p.name), []).append(p)
    for path in files:
        name = path.name
        if path in blockers:
            continue
        role = role_of(name)
        if not role:
            continue
        c = f.created(path)
        if c < lim:
            continue
        text = texts.get(path, (0, read(path)))[1]
        stem = name[: -len(f"-{role}.md")]
        kind = "handoff"
        if role == "platform" and re.fullmatch(r"BATCH-[0-9]{8}-[0-9]{4}", stem):
            bid = stem[6:]
            if bid in f.batch_reports:
                continue
            if f"batch-{bid}" not in f.branches:
                expired.append((path, f"批次 {bid} 沒有報告且 batch-{bid} 分支已不在（已撤下）"))
                continue
            kind = "batch"
        if role in ("triage", L.REL_TRIAGE):
            if reply_done_triage(text, f.hdir):
                continue
        elif reply_closed(text, f.hdir, str(path), name):
            continue
        elif name.endswith("-round-limit-lead.md") and not L.round_waiting(text) and f.code_landed(name[:-len("-round-limit-lead.md")], c):
            continue   # 不在等 lead 裁決（自動續做／已裁決）且 main 已有該任務的程式碼 commit（task PR 已合併）→ 已結
        if role.startswith(("swe-", "rel-swe-")):
            tid = swe_tid(text, name)
            if tid in merged_tids or (f.ctx.handoff / f"{tid}-merge-platform.md").exists() or (f.ctx.handoff / f"{stem}-merge-platform.md").exists():
                continue
            if any((f.ctx.handoff / "archive").glob(f"{glob.escape(tid)}-merge-platform*.md")):   # PR 紀錄已歸檔＝已結案或已作廢（2026-12-17 MAIN-CI-fail-41b923d90cb2：PR #236 只帶筆記、lead 歸檔，swe 單被判 ORPHAN）
                continue
            if f.code_landed(tid, c):
                continue
            m = SWE_TID_RE.search(text)
            if rec_branches & {name[:-3], m.group(1) if m else ""}:   # PR 紀錄（進行中或已歸檔）的分支＝派工單分支（檔名主幹或 Task ID 欄原文）
                continue
            st = f.backlog_status(tid)
            if st is not None and st != "In Progress":
                continue
            if any(mtime(q) > mtime(path) for q in by_task.get(tid, []) if q != path):
                continue
            if BB.done(str(f.root), BB.default_reg(), str(path), c):   # backport 分支已封存（head＝tip）或同分支有較新派工單（同 pump 規則 3e blk_closed，2026-12-18 SA-070）
                continue
            kind = "swe"
            stem = tid
        prog, ev = evidence(f, path, stem, c, texts)
        if kind == "batch":
            bid = stem[6:]
            prog = max(prog, f.branches.get(f"batch-{bid}", 0), mtime(f.ctx.coord / f".batch-done-{bid}.log"))
        if role == "triage" and REL_BLOCKER_RE.match(name):   # 較舊的 RELEASE-fail／REGRESS 單（不在 blocker 集合）也歸 rel-triage
            role = L.REL_TRIAGE
        elif role == "pm" and name.startswith("RELEASE-PLAN-v"):   # 規則 1e 規劃單（檔名沿用 -pm）由 rel-pm 處理
            role = L.REL_PM
        pane = role if role in REL_ROLES else ROLE_PANES.get(role)
        nx = "handoff-triage" if kind == "handoff" and role in ("triage", L.REL_TRIAGE) else kind
        it = Item(kind, name[:-3], role, pane, c, max(prog, c), ev, STALE_MIN[kind], NEXT[nx], path=str(path))
        if role.startswith("rel-swe-"):   # rel-swe：tab 在 → 逾時交 rel-triage 督導（roles.md rel-swe-N）
            ex = f.tab_exists(role)
            it.pane, it.owner = L.REL_TRIAGE, f"{role}（rel-triage 督導）"
            if ex is False:
                orphan_or_worked(f, it, role, path)
                rel_queued(f, it)
            elif ex is None:
                it.note = "herdr 查不到 tab"
        elif role.startswith("swe-") or role == "qa":   # 臨時角色：tab 在 → 逾時交 lead 督導（handoff.md「swe-N 卡住：Lead 處理」；qa 由 lead 以 qa-start.sh 開）
            ex = f.tab_exists(role)
            it.pane, it.owner = ROLE_PANES["lead"], f"{role}（lead 督導）"
            if ex is False and role != "qa":
                orphan_or_worked(f, it, role, path)
            elif ex is False:
                it.status, it.note = "ORPHAN", f"{role} tab 不存在"
            elif ex is None:
                it.note = "herdr 查不到 tab"
        items.append(it)
    return texts


def rel_queued(f, it):
    """rel-swe 單 tab 不存在、也沒有別的 swe 在做，但活著的 rel-swe-* tab 已達 REL_CAP → QUEUED（rel-triage 依設計排隊，名額釋出後開 tab；
    規則 3e blocker_idle_msg 會提醒「名額一釋出立即派」）。有空位仍 ORPHAN（2026-12-21 SA-111-backport-v0.8.0-rel-swe-20262150：rel-swe 2/2 排隊被報 ORPHAN）。"""
    if it.status != "ORPHAN":
        return
    n = sum(1 for r in f.swe_slots().splitlines() if r.startswith("rel-swe-"))
    if n >= REL_CAP:
        it.status, it.note = "QUEUED", f"排隊：rel-swe 名額已滿（{n}/{REL_CAP}）；{it.note}"


RULED_MAX_MIN = 1440   # 裁決排隊的單超過此分鐘未更新 → 不再視為排隊（回到 ORPHAN，交 coordinator；2026-12-26 PR #847 review）


def ruled_queued(text, age_min):
    """交接單結案段（`### 結案…` 到下一個 1～3 級標題前，``` 區塊外）的裁決行含「裁決」與「排隊／排入」，且不是否定句（不排入、未排隊…）→ True。
    單超過 RULED_MAX_MIN 未更新 → False。2026-12-26 REGRESS-e2786c91f-rel-swe-20262455：lead 已結案排隊、rel-swe tab 依設計關閉，仍被報 ORPHAN。"""
    if age_min > RULED_MAX_MIN:
        return False
    fence, in_sec = False, False
    for ln in text.splitlines():
        if ln.startswith("```"):
            fence = not fence
            continue
        if fence:
            continue
        if re.match(r"#{1,3} ", ln):
            if in_sec:
                break
            in_sec = ln.startswith("### 結案")
            continue
        if in_sec and "裁決" in ln and re.search(r"排[隊入]", ln) and not re.search(r"(不|未|無|沒有|不需)[^。\n]{0,6}排[隊入]", ln):
            return True
    return False


def orphan_or_worked(f, it, role, path):
    """swe／rel-swe 單的 tab 已關：另有活著的 swe 在做（blocker_worked：分支／worktree 欄、Task ID、pane cwd）→ 歸該 swe（督導同其角色），
    否則 ORPHAN（2026-12-21 D-060-backport-v0.8.0-swe-20262062：swe-20262091 依 D-060-swe-20262091.md 在同一分支做，仍被報 ORPHAN）。"""
    if SF.session_task(f.ctx) == Path(path).stem and f.tab_exists("swe-ommd"):   # swe-ommd 的正式任務（2026-12-27）：號碼沒有自己的 tab
        it.owner = "swe-ommd（lead 督導）"
        return
    w = f.worked_by(path)
    n = PW.marker(read(path)) if not w and f.prs is not None else None   # 等前置 PR 停放（PROC-park-waiting-swe）：tab 已關、worktree 保留
    if n is not None and any(p.get("number") == n for p in f.prs):
        it.status, it.note = "QUEUED", f"等前置 PR #{n}（OPEN）：{role} tab 已關、worktree 保留；合入後推進器通知 lead 派工接續"
        return
    if n is not None:
        it.pane, it.owner, it.note = ROLE_PANES["lead"], f"lead（{role} 等的前置 PR #{n} 已不是 OPEN）", f"{role} tab 已關；前置 PR #{n} 已合入或關閉，推進器 2b 已通知 lead 派工接續或裁決"
        return
    if not w and SF.held_by_lead(path):
        it.status, it.note = "QUEUED", f"{role} 已由 lead 裁決停放（派工單 **停放（lead 裁決）：**）：tab 已關、worktree 保留；lead 派新單後接續"
        return
    if not w and ruled_queued(read(path), (time.time() - os.path.getmtime(path)) / 60):
        it.status, it.note = "QUEUED", f"{role} 已結案並裁決排隊（結案段「排隊／排入」）：tab 已關、worktree 保留；待 lead 依裁決重派"
        return
    if not w:
        it.status, it.note = "ORPHAN", f"{role} tab 不存在"
        return
    lbl, why = w
    rel = lbl.startswith("rel-")
    it.pane = L.REL_TRIAGE if rel else ROLE_PANES["lead"]
    it.owner = f"{lbl}（{'rel-triage' if rel else 'lead'} 督導；接手 {role} 單）"
    it.note = f"{role} tab 已關；{L.safe_text(why, 160)}"


def audit_blockers(f, items, blockers, texts):
    for path in sorted(blockers):
        text = read(path)
        if reply_done_triage(text, f.hdir):
            continue
        c = f.created(path) or mtime(path)
        stem = path.name[:-3]
        stem = stem[: -len("-triage")] if stem.endswith("-triage") else stem
        prog, ev = evidence(f, path, stem, c, texts)
        who = L.REL_TRIAGE if REL_BLOCKER_RE.match(path.name) else "triage"
        items.append(Item("blocker", path.name[:-3], who, ROLE_PANES.get(who, who), c, max(prog, c), ev, STALE_MIN["blocker"], NEXT["blocker"], path=str(path)))


def pr_owner(f, kind_state, n, head):
    """PR 狀態行 → (負責方, pane, 下一步 key, 門檻 key)。"""
    s = kind_state or ""
    if s.startswith("PR WAIT") and "user-merge" in s:
        return "使用者", None, "pr-user", "pr-user"
    if s.startswith("PR WAIT") and " 暫緩合併（" in s:   # PR 紀錄「**暫緩合併：**」（2026-12-23 PR-HOLD）：等解除條件，不催（QUEUED）
        return "暫緩合併（寫入者 PM／lead 於解除條件成立時移除）", None, "pr-hold", "pr"
    if s.startswith("PR WAIT") and " conflict（" in s:
        return "swe（無 tab 時 lead）解衝突", ROLE_PANES["lead"], "pr-conflict", "pr"   # 逾時推 lead 派 swe（原 None → 每輪直接報 coordinator，2026-12-13 #37）
    if s.startswith("PR WAIT") or not s:
        if head and L.review_verdict(f.ctx, n, head):
            return "推進器", None, "pr-pump", "pr"
        mine = [r for r in review_recs(f) if r.n == str(n) and r.pane != "-" and f.pane_exists(r.pane)]   # 這個 PR 的分頁還在
        if mine:
            return "review", mine[0].pane, "pr-review", "pr"
        return "推進器（開 review tab）", None, "pr-review", "pr"
    if s.startswith("PR REJECTED"):
        if "（輪數上限：交 lead" in s:   # pr_merge.py：退回達 ROUND_MAX 輪 → handoff/<ID>-round-limit-lead.md（使用者 2026-12-13：關 PR 交 lead）
            return "lead", ROLE_PANES["lead"], "pr-round-limit", "pr"
        if s.endswith("-coordinator.md"):
            return "coordinator", ROLE_PANES["coordinator"], "pr-pump", "pr"
        if s.endswith("-pm.md"):
            return "pm", ROLE_PANES["pm"], "pr-pump", "pr"
        return "推進器", None, "pr-pump", "pr"
    if s.startswith("PR FAIL"):
        return "triage", ROLE_PANES["triage"], "pr-pump", "pr"
    return "推進器", None, "pr-pump", "pr"


def audit_prs(f, items):
    if f.prs is None:
        return
    prq = {r[0]: r for r in (P.read_results(f.ctx) or [])}
    newest = {}   # Task ID → 本 repo 帳號 OPEN task PR 的最大編號（被取代判定；使用者 2026-12-13）
    for p in f.prs:
        if L.own_task_pr(p, f.login) and L.is_task_branch(p.get("headRefName")):
            t, num = L.task_id(p.get("headRefName")), int(p.get("number") or 0)
            newest[t] = max(newest.get(t, 0), num)
    for p in f.prs:
        n, head, ref = str(p.get("number")), p.get("headRefOid") or "", p.get("headRefName") or ""
        prog = max(f.pr_time(p), mtime(f.ctx.review_file(n)))
        sup = 0
        if L.BATCH_RE.match(ref):
            st = read(f.ctx.pump_dir / f"prstate-{ref[6:]}").strip()
            who, pane, nx, tk = pr_owner(f, st, n, head)
            ev = f"PR 更新／review 單；規則 10b 狀態 {st[:60] or '未查'}"
        elif (L.PR_RE.match(ref) and p.get("baseRefName") == "main" and L.own_pr(p, f.login)) or L.own_task_pr(p, f.login):
            r = prq.get(n)
            st = (r[4] or r[3]) if r else ""
            who, pane, nx, tk = pr_owner(f, st, n, head)
            sup = newest.get(L.task_id(ref), 0) if L.is_task_branch(ref) else 0
            if sup > int(n):   # 同一 Task ID 有較新的 OPEN task PR → lead 以 pr_close.py 關閉（不再等使用者手動關）
                who, pane, nx, tk = "lead", ROLE_PANES["lead"], "pr-superseded", "pr"
            if L.is_rel_branch(ref) and who in ("triage", "pm"):   # 出版線修正分支的退回／失敗 → rel-triage／rel-pm（同 pr_pump.py scan）
                who = pane = L.REL_TRIAGE if who == "triage" else L.REL_PM
            ev = f"PR 更新／review 單；規則 10b-pr 狀態 {st[:60] or '未掃描'}"
        else:
            it = Item("pr", f"PR #{n}", "（無）", None, f.pr_time(p), prog, f"head {ref}", STALE_MIN["pr"], NEXT["pr-orphan"])
            it.status, it.note = "ORPHAN", "沒有負責機制（head 不是 batch-*／pr/*／<TaskID>-…、非本 repo 帳號、fork 或 base 不是 main）"
            items.append(it)
            continue
        nxt = NEXT[nx].format(n=n, m=sup) if nx in ("pr-superseded", "pr-round-limit") else NEXT[nx]
        if nx == "pr-superseded":
            ev += f"；已被 PR #{sup} 取代"
        it = Item("pr", f"PR #{n}", who, pane, f.pr_time(p), prog, ev, STALE_MIN[tk], nxt, note=L.safe_text(p.get("title"), 60))
        q = pr_slot_wait(f, nx, ref, st if who == "推進器" else "")
        if not q and who == "推進器（開 review tab）":   # 審查分頁已達上限（REVIEW_CAP）→ 排隊（2026-12-14 #112；2026-12-24 多分頁）
            busy = [r for r in review_recs(f) if r.pane != "-" and f.pane_exists(r.pane)]
            if len(busy) >= RS.cap():
                q = f"排隊：review 分頁已滿（{len(busy)}／{RS.cap()}，正在審 " + "、".join(f"PR #{r.n}" for r in busy) + "）"
        if not q and who == "推進器（開 review tab）" and P.RE_WAIT.match(st or ""):
            q = review_queued(f, p, n)
        if who == "review" and pane:   # 正在審它：開工時間算進展（卡住由 review_stuck 在 REVIEW_MAX_AGE 回收；逐分頁）
            it.progress = max(it.progress, max((r.epoch for r in review_recs(f) if r.n == str(n) and r.pane == pane), default=0))
        if not q and nx == "pr-hold":
            q = f"暫緩合併中：{L.safe_text(st.split(' 暫緩合併（', 1)[-1], 160)}"
        if q:   # 已裁決續做／待解衝突、但 swe 名額已滿 → 排隊，不算逾時（2026-12-13 #66／#37 每輪被升級）
            it.status, it.note = "QUEUED", q
        items.append(it)


def review_recs(f):
    """審查分頁紀錄；讀不到 → []（不判定占用，視同沒有分頁；開新分頁由 review_slots fail closed 擋）。"""
    try:
        return L.read_recs(f.ctx)
    except RS.StateError:
        return []


def review_queued(f, p, n):
    """純 PR WAIT（只差 review）、CI 已跑完、review 佇列 REVIEW_MAX_AGE 內有動靜 → 排隊說明（含佇列位置）；否則 ""（照常判逾時）。"""
    if not RQ.ci_done(p):
        return ""
    mv = RQ.moving(f.ctx, f.now, lambda x: bool(f.pane_exists(x)))
    if not RQ.active(mv, f.now):
        return ""
    pos = RQ.position(f.ctx, P.read_results(f.ctx) or [], n, f.now)
    where = f"第 {pos[0]}／{pos[1]} 位" if pos else "位置不明"
    return f"排隊等 review：{where}（CI 已完成；佇列 {max(0, int((f.now - mv[0]) // 60))} 分前有動靜：{mv[1]}）"


def pr_slot_wait(f, nx, ref, st=""):
    """已有 swe 在修同一 Task ID → 交給 swe 派工單項；輪數上限已由 lead 對目前 head 裁決續做（pr_lib.round_continued）、待解衝突、或推進器待開 swe 修退回（PR REJECTED）的 task PR，swe 名額已滿 → 排隊說明；否則 ""。"""
    rej = nx == "pr-pump" and st.startswith("PR REJECTED")   # verify-fail SWE-FIX SKIP 名額滿（2026-12-13 #93）
    if (nx not in ("pr-round-limit", "pr-conflict") and not rej) or f.tabs is None:
        return ""
    tid = L.task_id(ref)
    for lab in f.tabs:   # 已有 swe 在修這個 Task ID（推進器 SWE-FIX STARTED／lead 派工）→ 逾時由該 swe 派工單項負責（2026-12-13 #93）
        if tid and re.fullmatch(r"(rel-)?swe-[0-9]+", lab) and (f.ctx.handoff / f"{tid}-{lab}.md").exists():
            return f"由 {lab} 修正中（handoff/{tid}-{lab}.md；逾時見該派工單項）"
    if sum(1 for lab in f.tabs if re.fullmatch(r"swe-.+", lab) and lab != "swe-ommd") < CAP:
        return ""
    if nx == "pr-conflict":
        return f"排隊：swe 名額已滿（CAP {CAP}），名額空出後開 swe 解衝突"
    if rej:
        return f"排隊：swe 名額已滿（CAP {CAP}），名額空出後推進器開 swe 修退回"
    rl = f.ctx.handoff / f"{L.task_id(ref)}-round-limit-lead.md"
    if L.task_id(ref) and rl.exists() and L.round_continued(read(rl)):   # 只認綁 head 的有效續做（2026-12-16：舊 head 的「裁決完成」不算）
        return f"排隊：lead 已對目前 head 裁決續做（{rl.name}），swe 名額已滿（CAP {CAP}），名額空出後重派"
    return ""


def acc_text(f, id_):
    for d in (f.root, f.root / f.rs):
        p = d / "docs" / "acceptance" / f"{id_}.md"
        if p.exists():
            return p, read(p)
    return None, ""


def acc_latest(text):
    """同 lib-roles.sh acc_latest：最後一個「## 重驗」起的內容（沒有就全文）。"""
    m = None
    for m in re.finditer(r"(?m)^## 重驗", text):
        pass
    return text[m.start():] if m else text


def audit_backlog(f, items):
    tab_tasks = set()
    for lab in (f.tabs or {}):
        if re.fullmatch(r"swe-.+", lab) and lab != "swe-ommd":
            c = sorted(f.ctx.handoff.glob(f"*-{lab}.md"), key=mtime)
            if c:
                m = TASK_ID_RE.search(read(c[-1]))
                tab_tasks.add(m.group(1) if m else c[-1].name[: -len(f"-{lab}.md")])
            for w, b in f.wts.items():
                if Path(w).name.endswith("-" + lab):
                    tab_tasks.add(Path(w).name[: -len("-" + lab)])
    heads = {p.get("headRefName") or "" for p in f.prs or []}

    def dispatched(id_):
        if id_ in tab_tasks:
            return True
        if any(Path(w).name.startswith(id_ + "-") and not w.endswith("-swe-ommd") and f.branch_open(b) for w, b in f.wts.items()):
            return True
        if any(h.startswith(id_ + "-") for h in heads):
            return True
        return False

    def redo_handled(id_):
        mk = f.ctx.coord / f".redo-{id_}"
        try:
            t = float(mk.read_text().strip() or 0)
        except (OSError, ValueError):
            return False
        if redo_stale.archived_after(f.root, id_, t):   # 開工後 PR 紀錄已歸檔（lead 作廢 task PR）→ 未處理
            return False
        return not any(mtime(d / "docs" / sub / f"{id_}.md") > t for d in (f.root, f.root / f.rs) for sub in ("acceptance", "qa/audit"))

    swe_n = None if f.tabs is None else sum(1 for lab in f.tabs if re.fullmatch(r"swe-.+", lab) and lab != "swe-ommd")
    last = max([mtime(p) for p in f.ctx.handoff.glob("*-swe-*.md") if re.search(r"-swe-[0-9]+\.md$", p.name)]
               + [mtime(p) for p in f.ctx.handoff.glob("*-merge-platform.md")] + [0.0])
    redo, pend = [], []
    held = redo_hold.load(f.root / f.rs / "docs" / "requirements" / "backlog.md")
    for id_, st, _ in f.backlog:
        if st not in ("Pending", "Redo") or dispatched(id_):
            continue
        if st == "Redo":
            if id_ in held:   # PM 標 [no-redo-dispatch]：維持 Redo、不派不催（同 lib-roles.sh redo_next）
                continue
            ap, at = acc_text(f, id_)
            lat = acc_latest(at)
            if re.search(r"^\s*\*\*釐清完成：\*\*.*不需重派", lat, re.M):
                continue
            if re.search(r"^\s*\*\*分類：\*\*\s*需求待釐清", lat, re.M) and not re.search(r"^\s*\*\*釐清完成：\*\*", lat, re.M):
                items.append(Item("backlog", id_, "pm", ROLE_PANES["pm"], mtime(ap), mtime(ap), f"驗收檔 {ap.name if ap else '?'}（需求待釐清）",
                                  STALE_MIN["backlog"], NEXT["backlog-clarify"]))
                continue
            if redo_handled(id_):
                continue
            redo.append(id_)
        else:
            pend.append(id_)
    reserve = 1 if redo else 0
    free_redo = 0 if swe_n is None else (1 if redo and swe_n < CAP else 0)
    free = 0 if swe_n is None else max(0, CAP - reserve - swe_n)
    ev = f"最近一次派工或交合併單（名額空出）；swe {swe_n if swe_n is not None else '?'}/{CAP}"
    for i, id_ in enumerate(redo):
        it = Item("backlog", id_, "lead", ROLE_PANES["lead"], last, last, ev + "（Redo）", STALE_MIN["backlog"], NEXT["backlog"])
        if i >= free_redo:
            it.status, it.note = "QUEUED", "Redo 排隊（保留名額已在使用或 swe 已滿）" if swe_n is not None else "herdr 查不到 tab，不判定名額"
        items.append(it)
    throttled = subprocess.run(
        ["python3", "-I", str(Path(__file__).resolve().parent / "swe_cap.py"), "throttle-check", str(CAP)],
        capture_output=True,
    ).returncode == 0
    for i, id_ in enumerate(pend):
        it = Item("backlog", id_, "lead", ROLE_PANES["lead"], last, last, ev, STALE_MIN["backlog"], NEXT["backlog"])
        if throttled:
            it.status, it.note = "QUEUED", "限流中，依使用者 2026-12-27 決定不派新 swe 單"
        elif i >= free:
            it.status, it.note = "QUEUED", "排隊：swe 名額已滿或排在後面" if swe_n is not None else "herdr 查不到 tab，不判定名額"
        items.append(it)


def judge(f, items):
    """門檻與 ORPHAN（tab 不存在）判定；已是 ORPHAN／QUEUED 的不變。"""
    for it in items:
        if it.status in ("ORPHAN", "QUEUED"):
            continue
        role = it.owner
        if role in ROLE_PANES and f.pane_exists(ROLE_PANES[role]) is False:
            it.status, it.note = "ORPHAN", f"{role} 的 pane {ROLE_PANES[role]} 不存在"
            continue
        if f.now - it.progress >= it.thr * 60:
            it.status = "STALE"


def collect(root, now, gh_mode):
    f = Facts(root, now, gh_mode)
    items, expired = [], []
    blockers = blocker_set(f)
    texts = audit_handoffs(f, items, expired, blockers)
    audit_blockers(f, items, blockers, texts)
    audit_merges(f, items, expired)
    audit_prs(f, items)
    audit_backlog(f, items)
    judge(f, items)
    return f, items, expired


def open_handoffs(root, now, role):
    """交給 role 的未結交接單 → [Item]（同 audit_handoffs 的範圍與結案判定；gh 只讀快取、不寫檔）。
    qa_busy.py import：qa 有未結單、最後進展未超過門檻×ESCALATE_X → qa_gate.py 不關 qa tab（2026-12-23 QA-GATE-background-close）。"""
    f = Facts(root, now, "cache")
    items = []
    audit_handoffs(f, items, [], blocker_set(f))
    return [i for i in items if role_of(Path(i.path).name) == role]


def summary(items, expired):
    k = sum(1 for i in items if i.status == "STALE")
    j = sum(1 for i in items if i.status == "ORPHAN")
    if k == 0 and j == 0:
        return f"WORKAUDIT OK {len(items)}"
    return f"WORKAUDIT STALE {k} ORPHAN {j} OPEN {len(items)} EXPIRED {len(expired)}"


def report(f, items, expired):
    order = {"ORPHAN": 0, "STALE": 1, "OK": 2, "QUEUED": 3}
    q = [i for i in items if i.status == "QUEUED" and i.kind == "backlog"]   # 排隊的 backlog 彙整一行；交給 task PR 的合併單（merge QUEUED）逐行列出
    for it in sorted((i for i in items if i not in q), key=lambda i: (order[i.status], i.kind, i.progress)):
        print("\t".join([it.status, it.kind, it.id, it.owner, f"開立 {fmt_t(it.opened, f.now)}", f"最後進展 {fmt_t(it.progress, f.now)}",
                         f"證據：{it.evidence}", f"門檻 {it.thr} 分", it.note]).rstrip("\t"))
    if q:
        print(f"QUEUED\tbacklog\t{len(q)} 項排隊（{' '.join(i.id for i in q[:15])}{' …' if len(q) > 15 else ''}）")
    for p, why in expired:
        print(f"EXPIRED\tmerge\t{Path(p).name}\t{why}")
    if expired:
        print(f"# 過期可清理（只列出、不刪）{len(expired)} 張：handoff/ 下上列 EXPIRED 檔")
    for n in f.notes:
        print(f"# {n}")
    print(summary(items, expired))


def line(it, now):
    return f"{it.kind} {it.id}（{it.owner}；最後進展 {it.age_min(now)} 分前：{L.safe_text(it.evidence, 80)}；門檻 {it.thr} 分）→ {it.next}"


def actions(f, items):
    """推進器動作：[(key, 冷卻秒, pane, 訊息)]。每個 pane 一則（push 同一輪同一 pane 只送一次）。"""
    now, cd = f.now, f.ctx.pump_dir
    by_role, coord = {}, []
    for it in items:
        if it.status == "ORPHAN":
            coord.append(("ORPHAN", it))
        elif it.status == "STALE":
            over = now - it.progress
            if it.pane is None or it.owner == "coordinator":
                coord.append(("STALE", it))
                continue
            key_role = next((r for r, p in ROLE_PANES.items() if p == it.pane), it.owner)
            by_role.setdefault((key_role, it.pane), []).append(it)
            pushed = cd / f"workaudit-{key_role}"
            if over >= it.thr * 60 * FORCE_ESCALATE_X or (over >= it.thr * 60 * ESCALATE_X and mtime(pushed) >= it.progress + it.thr * 60):
                coord.append(("升級", it))
    out = []
    for (role, pane), its in sorted(by_role.items()):
        its.sort(key=lambda i: -i.opened)   # 新開的在前：最近才逾時的最可能還能推進（舊單由升級交 coordinator）
        body = "；".join(f"{n + 1}. {line(i, now)}" for n, i in enumerate(its[:MSG_MAX_ITEMS]))
        more = f"；另有 {len(its) - MSG_MAX_ITEMS} 項" if len(its) > MSG_MAX_ITEMS else ""
        msg = (f"推進器（工作歸屬稽核，事實核對）：下列 {len(its)} 項工作超過門檻沒有進展：{body}{more}。"
               f"請逐項處理並在原單 Reply 寫結果（或派出的交接單絕對路徑）；完整清單 Bash `python3 -I {f.root}/scripts/py/work_audit.py --root {f.root} report`。"
               f"超過門檻 {ESCALATE_X} 倍仍無進展會交 coordinator。")
        out.append((f"workaudit-{role}", min(i.thr for i in its) * 60, pane, L.safe_text(msg, 1800)))
    if coord:
        coord.sort(key=lambda x: ({"ORPHAN": 0, "升級": 1, "STALE": 2}[x[0]], -x[1].opened))
        body = "；".join(f"{n + 1}. [{tag}] {line(i, now)}{('（' + i.note + '）') if i.note else ''}" for n, (tag, i) in enumerate(coord[:MSG_MAX_ITEMS]))
        more = f"；另有 {len(coord) - MSG_MAX_ITEMS} 項" if len(coord) > MSG_MAX_ITEMS else ""
        cnt = {t: sum(1 for x, _ in coord if x == t) for t in ("ORPHAN", "升級", "STALE")}
        msg = (f"【回覆 coordinator】推進器（工作歸屬稽核）：ORPHAN {cnt['ORPHAN']}、逾時升級 {cnt['升級']}、需 coordinator 處理的逾時 {cnt['STALE']}：{body}{more}。"
               f"完整清單 Bash `python3 -I {f.root}/scripts/py/work_audit.py --root {f.root} report`。")
        out.append(("workaudit-coordinator", COORD_COOLDOWN_S, ROLE_PANES["coordinator"], L.safe_text(msg, 1800)))
    return out


def pump(root, now):
    ctx = L.Ctx(root)
    poll = ctx.pump_dir / "workaudit-poll"
    if now - mtime(poll) < int(os.environ.get("WORKAUDIT_POLL") or POLL_S):
        return 0
    try:
        ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        poll.touch()
        os.utime(poll, (now, now))
    except OSError:
        return 0
    f, items, expired = collect(root, now, "cache-refresh")
    s = summary(items, expired)
    last = ctx.pump_dir / "workaudit-last"
    if read(last).strip() != s:
        ctx.log("pump", f"工作歸屬稽核：{s}")
        try:
            last.write_text(s + "\n", encoding="utf-8")
        except OSError:
            pass
    for k, c, p, m in actions(f, items):
        print(f"{k}\t{c}\t{p}\t{m}")
    return 0


def jsonl(root, now):
    f, items, expired = collect(root, now, "cache")
    for it in items:
        print(json.dumps({"status": it.status, "kind": it.kind, "id": it.id, "owner": it.owner, "opened": fmt_t(it.opened, now),
                          "progress": fmt_t(it.progress, now), "evidence": it.evidence, "threshold_min": it.thr, "next": it.next,
                          "note": it.note}, ensure_ascii=False))
    for p, why in expired:
        print(json.dumps({"status": "EXPIRED", "kind": "merge", "id": Path(p).name[:-3], "owner": "", "opened": "", "progress": "",
                          "evidence": why, "threshold_min": 0, "next": "可清理（只列出）", "note": ""}, ensure_ascii=False))
    return 0


def main(argv):
    if len(argv) < 2 or argv[0] != "--root":
        print("用法：work_audit.py --root R [report|pump|jsonl]", file=sys.stderr)
        return 2
    root, cmd = argv[1], (argv[2] if len(argv) > 2 else "report")
    if len(argv) > 3 or cmd not in ("report", "pump", "jsonl"):
        print(f"work_audit.py：未知子命令或參數不符：{' '.join(argv[2:])}", file=sys.stderr)
        return 2
    global CAP
    CAP = SC.read_cap(root)[0]
    now = now_ts()
    if cmd == "pump":
        return pump(root, now)
    if cmd == "jsonl":
        return jsonl(root, now)
    f, items, expired = collect(root, now, "live")
    report(f, items, expired)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
