#!/usr/bin/env -S python3 -I
"""swe-N 的階段判定（lib-roles.sh swe_facts 的實作；2026-12-10 由 bash 搬入以新增 conflict 階段，bash 端只留一行呼叫）。

2026-12-05 起：dev-N 改 code＋本機 cargo check／test（2026-12-14；2026-12-10～13 不在本機編譯）＋commit→ 開 task PR（task_pr.py；PR 紀錄沿用合併單檔名 handoff/<ID>-merge-platform.md）→
  等 review／CI／合併（wait）→ FAIL 退回本人修（fix）／衝突（conflict）／合入（done）後由 lead 派下一個任務或關 tab。
用法：swe_facts.py --root R <label> [<pane cwd>…]   輸出一行「<階段>\\t<Task ID>\\t<事實與下一步>」
階段：start（沒有 worktree）｜dev（未 commit 改動或尚無 commit）｜decide（尚無 commit、無未提交改動，且派工單 ## Reply 寫「請 lead 裁決／無變更」：交 lead 結案或重派，2026-12-14）｜handoff（有 commit、還沒開 task PR）｜wait（已開 PR／已合入等收尾）｜
      fix（退回檔比 PR 紀錄新）｜conflict（退回檔最新一段是衝突退回：「**退回原因：** 衝突」，pr_pump.py 寫；2026-12-10 B2）｜
      held（lead 派出單內寫 **停放（lead 裁決）：**：不催 swe，關 tab 釋放名額，worktree 保留，2026-12-26 SWE-hold）｜
      done（已合入 main、worktree 已清理；backport 派工單的分支已封存且 head＝tip，2026-12-20）｜
      done「待拆除」（沒有派工單、由 worktree 推得任務，分支相對 main 0 個 commit、工作樹乾淨〔含未追蹤檔〕，且該任務已有合入 main 的 PR：
        PR 紀錄〔含 handoff/archive/〕有「**已合入：**」或 main 有「Merge pull request #N from …/<TaskID>-…」合併 commit → 推進器規則 2 關 tab、wt-cleanup 回收 worktree，
        worktree 建立〔<wt>/.git mtime〕滿 SWE_TEARDOWN_GRACE 秒〔預設 900；lead 先建 tab 再寫派工單的空窗〕、git rev-list／status 成功才算，
        不再催「尚無 commit」；2026-12-22 SWE-SLOT-D-067：swe-20262175 佔名額。有派工單〔含 Redo 任務有舊的已合入 PR〕仍照常 dev）｜unknown（推不出 Task ID）｜
      seal（backport 分支 <TaskID|sha12>-backport-v<X.Y.Z> 有自有 commit〔從基底 rc／正式版 tag 算，backport_own〕、未封存、派工單 ## Reply 尚未在最後一個 commit 之後寫：寫 Reply、通知派工者
        〔rel-triage／triage〕核對並 backport-register.sh --seal；backport 不開 task PR。Reply 已寫 → wait；分支已封存〔登記 head＝tip〕且乾淨 → done。
        2026-12-22 BACKPORT-pump-task-pr：rel-swe-20262212 在 D-100-backport-v0.10.0 被推「還沒開 task PR，執行 task_pr.py open」）｜
      prep（worktree 在出版準備分支 prep/*：不開 task PR〔task_pr.py 拒絕〕；0 個自有 commit〔從出版線基底算，prep_own〕、有未提交改動〔含未追蹤檔〕或派工單 ## Reply
        尚未在最後一個 commit 之後寫 → prep〔推進器推本人寫 Reply、通知派工者〕；有自有 commit、乾淨且 Reply 已寫 → wait〔hook 放行關 tab、規則 2 關 tab 釋放名額〕。
        2026-12-23 REGRESS-verdict-gate 第 9 點、PR-664 review）
      PR 紀錄屬本分支且有「**暫緩合併：**」行（2026-12-23 PR-HOLD）、無未提交改動、已交出 → wait（附暫緩理由；退回 fix／conflict 仍優先），不判 handoff。
規則順序（2026-12-20 SWEFACTS-desc-only-fix）：PR 紀錄屬本分支（**分支：**／**Worktree:**）且有「**已合入：**」→ wait（沒有 worktree 時含 handoff/archive/ 的紀錄 → done，不判 start）
  ＞ PR 紀錄 **Head：** ＝分支 HEAD、無未提交改動 → wait（不看派工單 mtime：swe 追加 ## Reply 不退回 handoff；退回檔比紀錄新、或 HEAD＝退回 head 且非「只改說明已修好」→ 仍 fix／conflict）
  ＞ 退回 head／mtime 判斷。「只改說明已修好」：退回檔最後一段是 merge-guard 退回且原因全屬「純文件／大量刪除」標記類，紀錄比退回檔新且說明含對應標記（「純文件」退回收「**純文件：** 是」或「**純設定：** 是」；task_guard.py 同一 regex，正本 pr_lib.py）。
Task ID：最新的派工單 handoff/*-<label>.md 的「Task ID:」欄（swe-fix 的 <分支名 ID>-<label>.md 有對應單據時以分支名 ID 為準）；
  沒有派工單 → worktree <TaskID>-<label>；worktree 也清掉了 → 最新一張指向 *-<label> worktree 的合併單；
  都沒有 → pane cwd 退路（2026-12-12，swe-1352 在 SA-016-swe-1092 worktree 工作、label 對不上任何單據而被判 unknown）：
  pump 傳入 herdr pane 的 cwd／foreground_cwd，落在 <root>-wt/<TaskID>-… worktree 內 → 以該 worktree 為準、Task ID 取目錄名前綴；
  PR 紀錄 <TaskID>-merge-platform.md 的 **Worktree:**／**分支：** 指向該 worktree → 視為已開 task PR（wait，推進器規則 2 關 tab），
  否則依分支 commit 推本人（handoff 階段提示以 task_pr.py 開 PR）。
worktree：pane cwd 所在、屬本任務（或派工單指定）的 worktree → 派工單「分支／Worktree」欄（**Worktree:**／**分支：**／**分支／worktree（…）：**／「（分支 X」）
  指向的既有 worktree → /<ID>-<label> → /<ID>-* → 合併單 **Worktree:** 欄（mr_wt）；修正單沿用他人命名的 worktree 時，**Worktree:** 欄指向它且較新的合併單視同本任務的合併單。
  （2026-12-20 SWEFACTS-stale-worktree：同 Task ID 多個 worktree 時 /<ID>-* 取 git worktree list 先出現的作廢舊分支，
   swe-20261955／67／68 被推「SA-104-swe-20261622 未開 PR」等錯誤分支；hooks、patrol 只傳 label 不傳 cwd，故派工單欄位排在 cwd 之後。）
另一用法：swe_facts.py --root R --wt <label> → 印該 label 最新派工單指定的既有 worktree（沒有印空行）；lib-roles.sh swe_wt 一行呼叫，同一順序。
"""
import glob
import os
import re
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import blocker_backport as BB  # noqa: E402
import pr_lib as L  # noqa: E402

CONFLICT_MARK = "**退回原因：** 衝突"
# swe 回報「無變更，請 lead 裁決」（2026-12-14 swe-20261316／SA-216：功能已在 main、分支 0 commit，推進器卻依 dev「尚無 commit」每 10 分鐘催 swe 改程式碼，
#   名額一直被佔、lead 沒被推）：派工單 ## Reply 有下列標記且分支 0 commit、無未提交改動 → decide（推進器規則 2 改推 lead 結案或重派、關 tab）
DECIDE_RE = re.compile(r"請\s*[Ll]ead\s*裁決|無(額外|任何)?(程式碼)?變更|無分支差異|已在 main\S{0,6}實作")
MERGED_RE = re.compile(r"(?m)^\*\*已合入：\*\*\s*(\S.*)$")   # pr_merge.py 合入後追加在 PR 紀錄末行
HEAD_RE = re.compile(r"(?m)^\*\*Head(?:：|:)\*\*\s*`?([0-9a-f]{40})")   # task_pr.py 寫的 PR 紀錄欄位
# merge-guard 只靠 PR 說明標記就能修的退回原因（task_pr.py 同 head 只改說明重推的放行條件）→ 對應標記
# 「純文件」退回（訊息同列兩種標記）補「**純文件：** 是」或「**純設定：** 是」皆算（2026-12-20 純設定標記）
LABEL_FIX = (("純文件", (L.RE_DOC_ONLY, L.RE_CFG_ONLY)), ("大量刪除", (L.RE_BIG_DEL,)))   # 與 task_guard.py 同一 regex（正本 pr_lib）


def read(p):
    try:
        return Path(p).read_text(encoding="utf-8", errors="replace")
    except (OSError, TypeError):
        return ""


def merged_line(rec):
    """PR 紀錄的「**已合入：**」內容（pr_merge.py 合入後追加）；沒有 → ""。"""
    m = MERGED_RE.search(read(rec))
    return m.group(1).strip() if m else ""


def record_head(rec):
    m = HEAD_RE.search(read(rec))
    return m.group(1) if m else ""


def label_fixed(vf, rec):
    """退回檔最後一段是 merge-guard 退回、原因全屬「純文件／大量刪除」標記類，PR 紀錄比退回檔新且說明含對應標記 → True
    （swe 依 task_pr.py 允許的方式同 head 只改說明重推；2026-12-20 D-031 PR #420 已 GUARD PASS 仍被判 fix）。"""
    tv, tr = mtime(vf), mtime(rec)
    if tv is None or tr is None or tr <= tv:
        return False
    lines = read(vf).splitlines()
    idx = [i for i, x in enumerate(lines) if "（head " in x]
    if not idx or "merge-guard" not in lines[idx[-1]]:
        return False
    why = [x for x in lines[idx[-1] + 1:] if x.startswith(">")]
    body = read(rec)
    need = [rxs for k, rxs in LABEL_FIX if any(k in x for x in why)]
    return bool(why) and all(any(k in x for k, _ in LABEL_FIX) for x in why) and all(any(rx.search(body) for rx in rxs) for rxs in need)


# 2026-12-26 SWE-hold：lead 已裁決停放（不開 PR、不派 swe 改 code）→ 派工單內寫 **停放（lead 裁決）：**（lead 寫）→ held：
#   推進器不再每 10 分鐘催 swe 改 code（SA-172、D-199、D-187 同一指令重送 10 次以上，名額被佔），改為關 tab 釋放名額，worktree 與未提交改動保留
HOLD_RE = re.compile(r"(?m)^\*\*停放（lead 裁決）(：|:)\*\*")

def held_by_lead(h):
    """派工單 h 有 **停放（lead 裁決）：** 行 → True（``` 區塊與 > 引用行不算，同 park_wait；只看最新派工單，lead 派新單後自然失效）。"""
    fence, body = None, []
    for line in read(h).splitlines():
        if re.match(r"\s*(```|~~~)", line):
            fence = None if fence else line.strip()[:3]
            continue
        if fence is None and not line.lstrip().startswith(">"):
            body.append(line)
    return bool(HOLD_RE.search("\n".join(body)))


TASK_LBL_RE = re.compile(r"(?:rel-)?swe-[0-9]+")   # 同 park_wait.TASK_LBL_RE（不 import park_wait：它已 import 本模組）


def task_held(ctx, tid):
    """Task ID 最新 swe 派工單（handoff/<TaskID>-(rel-)swe-<n>.md，編號最大，不比 mtime；backport 等其他標籤不算）有停放標記 → True。"""
    best = None
    for p in ctx.handoff.glob(f"{glob.escape(tid)}-*swe-*.md"):
        lbl = p.name[len(tid) + 1:-3]
        if TASK_LBL_RE.fullmatch(lbl):
            n = int(re.search(r"([0-9]+)$", lbl).group(1))
            if best is None or n > best[0]:
                best = (n, p)
    return bool(best) and held_by_lead(best[1])


def asks_lead(h):
    """派工單 h 的 ## Reply 區有「請 lead 裁決／無變更」結論 → True。"""
    return bool(h) and bool(DECIDE_RE.search(L.reply_section(h) or ""))


def task_merged(ctx, tid, mr):
    """任務已有合入 main 的 PR（只查本機，不呼叫 gh）→ 證據字串；沒有 → ""。
    PR 紀錄（handoff/ 或 handoff/archive/）有「**已合入：**」，或 main 有 GitHub 合併 commit「Merge pull request #N from <owner>/<tid>-…」。"""
    for rec in (mr, ctx.handoff / "archive" / f"{tid}-merge-platform.md"):
        line = merged_line(rec)
        if line:
            return f"{rec}：**已合入：** {line}"
    pat = rf"^Merge pull request #[0-9]+ from [^ /]+/{re.escape(tid)}-"
    o = ctx.git("log", "-1", "main", "--merges", "-E", "--grep", pat, "--format=%h %s")[1].strip()
    return f"main 合併 commit {o}" if o else ""


def mtime(p):
    try:
        return int(os.stat(p).st_mtime)
    except (OSError, TypeError):
        return None


def mr_wt(ctx, mr, rid, wts):
    """同 lib-roles.sh mr_wt：合併單 **Worktree:** 欄（實際存在者）→ <ID>-*（swe-ommd 試跑排最後）。"""
    paths = [w for w, _ in wts]
    try:
        text = Path(mr).read_text(encoding="utf-8", errors="replace")
    except OSError:
        text = ""
    m = re.search(r"(?m)^\*\*Worktree( path)?(：|:)\*\*\s*`?([^`\s]+)", text)
    if m:
        w = m.group(3).rstrip("/")
        w = w[:-len("/oh-my-moda")] if w.endswith("/oh-my-moda") else w
        if w in paths:
            return w
    c = [w for w in paths if re.search(rf"/{re.escape(rid)}-[^/]+$", w)]
    c.sort(key=lambda w: w.endswith("-swe-ommd"))
    return c[0] if c else ""


def last_section_conflict(vf):
    try:
        text = Path(vf).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return False
    return CONFLICT_MARK in text.rsplit("**來源：**", 1)[-1]


def rejected_head(vf):
    """退回檔最後一個「（head <40 碼>）」＝上次被退回的 PR head；沒有 → None（2026-12-16 #184：swe 沒改就重推同一 head，被判 wait 關 tab）。"""
    try:
        hs = re.findall(r"（head ([0-9a-f]{40})）", vf.read_text(encoding="utf-8", errors="replace"))
    except OSError:
        return None
    return hs[-1] if hs else None


def backport_sealed(ctx, h, wts):
    """backport 派工單（檔名 <TaskID|sha12>-backport-vX.Y.Z-<label>.md）的分支全都已封存（登記 head＝分支 tip，blocker_backport.sealed）
    且分支 worktree 無未提交改動 → 理由；否則 ""（backport 依規定不開 task PR，封存即完工；2026-12-20 swe-20261908／SA-103-backport-v0.8.0 被判 handoff）。"""
    brs = BB.BRANCH_RE.findall(h.name) if h else []
    if not brs or not all(BB.sealed(str(ctx.root), BB.default_reg(), b) for b in brs):
        return ""
    for b in brs:
        w = L.worktree_of(ctx, b, wts)
        if w and L.run(["git", "-C", w, "status", "--porcelain", "-uno"], timeout=60)[1].strip():
            return ""
    return "、".join(brs)


def backport_own(wt, br, n):
    """backport 分支的自有 commit 數：從基底算，不從 main 算（2026-12-22 PR-606 review：基底是 rc tag 時，rc 上 release.sh 的 cherry-pick 不在 main，
    swe 尚未 commit 就 n>0 → 誤判 seal／wait 而關 tab）。基底與 backport-register.sh base_of 同源：待正式線＝該線 rc tag、hotfix 線＝該系列正式版 tag，
    取 HEAD 可達最近的一個（git describe；之後出的 rc 是分支的後代，不影響）；都不可達＝基底是切點 main commit，main..HEAD（n）已正確。"""
    v = br.rsplit("-backport-v", 1)[1]
    rc, o, _ = L.run(["git", "-C", wt, "describe", "--tags", "--abbrev=0", "--match", f"v{v}-rc.*",
                      "--match", f"v{v.rsplit('.', 1)[0]}.[0-9]*", "HEAD"], timeout=30)
    if rc != 0 or not o.strip():
        return n
    rc, o, _ = L.run(["git", "-C", wt, "rev-list", "--count", "HEAD", "--not", "main", f"refs/tags/{o.strip()}"], timeout=30)
    return int(o.strip()) if rc == 0 and o.strip().isdigit() else n


def backport_stage(ctx, tid, br, wt, h, hs):
    """backport 分支（有 commit、無未提交改動）的階段：已封存（登記 head＝tip）→ done；派工單 ## Reply 在最後一個 commit 之後寫過 → wait
    （等派工者核對並 seal，規則 2 關 tab）；否則 seal（寫 Reply、通知派工者）。不提 task_pr.py：照做會把出版線修正推成 main 的 PR。"""
    if BB.sealed(str(ctx.root), BB.default_reg(), br):
        return ("done", tid, f"backport 分支 {br} 已封存（登記 head＝分支 tip；backport 不開 task PR，封存即完工）；不要再 commit、不要開 task PR。")
    rc, o, _ = L.run(["git", "-C", wt, "log", "-1", "--format=%ct"], timeout=30)
    ct = int(o.strip()) if rc == 0 and o.strip().isdigit() else 0
    if h and re.search(r"(?m)^## Reply", read(h)) and (L.reply_section(h) or "").strip() and (mtime(h) or 0) >= ct:
        return ("wait", tid, f"backport 分支 {br} 已 commit，派工單 {h} 已寫 Reply；等派工者（rel-triage／triage）核對並 backport-register.sh --seal {br}。"
                "不開 task PR、不 push、不合併；這段時間不要改分支。")
    return ("seal", tid, f"backport 分支 {br}（{wt}）已有 commit、尚未封存。backport 不開 task PR、不 push、不合併。下一步：在派工單 {hs} 的 ## Reply 寫結果"
            f"（commit hash、驗收輸出），再依派工單指示通知派工者（rel-triage／triage）核對並執行 backport-register.sh --seal {br}。")


PREP_LINE_REFS = ("--glob=refs/heads/release/*", "--glob=refs/remotes/origin/release/*", "--glob=refs/heads/hotfix/*",
                  "--glob=refs/remotes/origin/hotfix/*", "--tags=v*")


def prep_own(wt):
    """prep/* 分支的自有 commit 數：HEAD 可達、但 main 與出版線（release/*、hotfix/* 分支、v* tag）都不可達者（PR-664 review 第 2 輪：
    prep/* 從出版線開，main..HEAD 含出版線上 release.sh 的 cherry-pick，0 個自有 commit 也會 >0；同 backport_own 的 PR-606 缺陷）。
    git 失敗或逾時 → None（呼叫端視同 0，不判完工）。"""
    rc, o, _ = L.run(["git", "-C", wt, "rev-list", "--count", "HEAD", "--not", "main", *PREP_LINE_REFS], timeout=30)
    return int(o.strip()) if rc == 0 and o.strip().isdigit() else None


def prep_stage(tid, br, wt, h, hs):
    """出版準備分支 prep/*（基底為出版線，task_pr.py 拒絕）的階段：有自有 commit（prep_own ≥ 1）、無未提交改動〔含未追蹤檔〕、
    派工單 ## Reply 在最後一個 commit 之後寫過 → wait（完工出口：hook 放行關 tab、推進器規則 2 關 tab 釋放 rel-swe 名額；PR-664 review）；
    否則 prep（寫 Reply、通知派工者，不開 task PR）。0 個自有 commit、git status／rev-list／log 失敗或逾時 → prep（不判完工；PR-664 review 第 2 輪）。
    比照 backport_stage 的 seal → wait。"""
    own = prep_own(wt) or 0
    rs, so, _ = L.run(["git", "-C", wt, "status", "--porcelain"], timeout=60)
    rc, o, _ = L.run(["git", "-C", wt, "log", "-1", "--format=%ct"], timeout=30)
    ct = int(o.strip()) if rc == 0 and o.strip().isdigit() else None
    if (own > 0 and rs == 0 and not so.strip() and ct is not None and h and re.search(r"(?m)^## Reply", read(h))
            and (L.reply_section(h) or "").strip() and (mtime(h) or 0) >= ct):
        return ("wait", tid, f"出版準備分支 {br} 有 {own} 個自有 commit（從出版線基底算）、無未提交改動，派工單 {h} 已在最後一個 commit 之後寫 Reply；"
                "等派工者依出版線流程接手。不開 task PR、不 push、不合併；這段時間不要改分支。")
    state = ("尚無自有 commit（從出版線基底算）" if own == 0 else
             f"有 {own} 個自有 commit，但" + ("有未提交改動（含未追蹤檔）" if rs != 0 or so.strip() else "派工單 ## Reply 尚未在最後一個 commit 之後寫"))
    return ("prep", tid, f"{wt} 在出版準備分支 {br}（基底為出版線），{state}：不開 task PR（task_pr.py 拒絕 prep/*，開了會把出版線內容帶進 main）。"
            f"下一步：依派工單 {hs} 走出版線流程，改動全部 commit 後在派工單 ## Reply 寫結果（commit hash、驗收輸出），再依派工單指示通知派工者。")


def cwd_worktree(ctx, cwds, paths):
    """pane cwd 所在的任務 worktree（<root>-wt/<TaskID>-…，取最長前綴）與 Task ID；找不到 → ("", "")。"""
    base = f"{ctx.root}-wt/"
    for c in cwds:
        c = c.rstrip("/")
        hit = max((w for w in paths if w.startswith(base) and (c == w or c.startswith(w + "/"))), key=len, default="")
        t = L.task_id(Path(hit).name) if hit else ""
        if t:
            return hit, t
    return "", ""


TICKET_FIELD_RE = re.compile(r"(?m)^\*\*[^*\n]*(?:[Ww]orktree|分支)[^*\n]*\*\*(.*)$")   # 派工單的分支／worktree 欄位行
TICKET_PAREN_RE = re.compile(r"（分支\s*`?([A-Za-z0-9._/-]+)")


def ticket_worktree(root, text, wts):
    """派工單指定的既有任務 worktree（<root>-wt/ 下）：欄位行（**Worktree:**／**分支：**／**分支／worktree（…）：**）提到的路徑或分支，
    其次內文「（分支 X」；沒有 → ""。"""
    base = f"{root}-wt/"
    paths = {w for w, _ in wts if w.startswith(base)}
    by_br = {b: w for w, b in wts if b and w in paths}

    def pick(tok):
        tok = tok.strip("`*").rstrip("/")
        tok = tok[:-len("/oh-my-moda")] if tok.endswith("/oh-my-moda") else tok
        return tok if tok in paths else by_br.get(tok, "")
    toks = [t for m in TICKET_FIELD_RE.finditer(text) for t in re.split(r"[\s／，、；（）()]+", m.group(1)) if t]
    toks += [m.group(1) for m in TICKET_PAREN_RE.finditer(text)]
    return next((w for w in map(pick, toks) if w), "")


def session_task(ctx):
    """swe-ommd 的 session 檔（docs/coordination/.swe-ommd-session）task= 欄；沒有 → ""。
    2026-12-24 SWE-OMMD-reload-busy-task：swe-ommd 只做一個任務，以 session 任務為準（不看交接單修改時間）。"""
    try:
        text = (ctx.coord / ".swe-ommd-session").read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""
    m = re.search(r"(?m)^task=(\S+)", text)
    return m.group(1) if m else ""


def latest_ticket(hd, lbl, prefer=""):
    """派工單：prefer（任務名，可含 -<lbl> 後綴）的檔存在 → 它；否則修改時間最新者。"""
    if prefer:
        if lbl == "swe-ommd" and re.search(r"-swe-\d+$", prefer) and (hd / f"{prefer}.md").is_file():
            return hd / f"{prefer}.md"   # ommd 的正式任務（使用者 2026-12-27）：單名即 <TaskID>-swe-<n>.md
        base = prefer[:-len(f"-{lbl}")] if prefer.endswith(f"-{lbl}") else prefer
        cand = hd / f"{base}-{lbl}.md"   # 只認 <任務>-<lbl>.md，不認裸的 <任務>.md（可能是別的角色的單）
        if cand.is_file():
            return cand
    tickets = sorted((p for p in hd.glob(f"*-{lbl}.md") if p.is_file() and not p.name.endswith(f"-rel-{lbl}.md")), key=lambda p: p.stat().st_mtime, reverse=True)
    return tickets[0] if tickets else None


def same_task(name, tid):
    """worktree 目錄名是否屬 Task ID tid（<tid>、<tid>-…，或兩者去掉結尾 swe 段後相同）。"""
    return name == tid or name.startswith(tid + "-") or (L.task_id(name) or name) == (L.task_id(tid) or tid)


def record_points_to(mr, wt, br):
    """PR 紀錄（合併單）的 **Worktree:** 或 **分支：** 是否指向此 worktree／分支。"""
    try:
        text = Path(mr).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return False
    w = re.search(r"(?m)^\*\*Worktree( path)?(：|:)\*\*\s*`?([^`\s]+)", text)
    b = re.search(r"(?m)^\*\*分支(：|:)\*\*\s*`?([^`\s]+)", text)
    w = w.group(3).rstrip("/") if w else ""
    w = w[:-len("/oh-my-moda")] if w.endswith("/oh-my-moda") else w
    return (bool(w) and w == wt) or (bool(br) and b is not None and b.group(2) == br)


def facts(ctx, lbl, cwds=()):
    root, rs, hd = ctx.root, ctx.rs, ctx.handoff
    TASKPR = root / "scripts" / "py" / "task_pr.py"
    wts = L.worktree_list(ctx)
    paths = [w for w, _ in wts]
    h = latest_ticket(hd, lbl, session_task(ctx) if lbl == "swe-ommd" else "")
    cwt = tw = ""
    if h:
        text = h.read_text(encoding="utf-8", errors="replace")
        m = re.search(rf"Task ID:\**\s*({L.TASK_RE}(?:-[A-Za-z0-9._]+)*)", text)
        full = h.name[:-len(".md")]
        full = full[:-len(f"-{lbl}")] if full.endswith(f"-{lbl}") else full
        tid = L.SWE_SUFFIX_RE.sub("", m.group(1)) if m else full   # 欄位寫成分支名（SA-208-swe-20261249）→ 去結尾 swe 段
        if full != tid and ((hd / f"{full}-merge-platform.md").exists() or (hd / f"{full}-verify-fail.md").exists()):
            tid = full
        ht, hs = mtime(h), str(h)
        tw = ticket_worktree(root, text, wts)
        sealed = backport_sealed(ctx, h, wts)
        if sealed:
            return ("done", tid, f"backport 分支 {sealed} 已封存（登記 head＝分支 tip；backport 不開 task PR，封存即完工，派工單 {hs}）；不要再 commit、不要開 task PR。")
    else:
        wt = next((w for w in paths if re.search(rf"/{L.TASK_RE}[A-Za-z0-9._-]*-{re.escape(lbl)}$", w)), "")
        if wt:
            tid = Path(wt).name[:-len(f"-{lbl}")]
            hs = f"（無派工單，由 worktree {wt} 推得）"
            rc, o, _ = L.run(["git", "-C", wt, "log", "-1", "--format=%ct"], timeout=30)
            ht = int(o.strip()) if rc == 0 and o.strip().isdigit() else 0
        else:
            pat = re.compile(rf"oh-my-moda-wt/{L.TASK_RE}[A-Za-z0-9._-]*-{re.escape(lbl)}\b")
            ms = sorted((p for p in hd.glob("*-merge-platform.md") if pat.search(p.read_text(encoding="utf-8", errors="replace"))),
                        key=lambda p: p.stat().st_mtime, reverse=True)
            cwt, ctid = cwd_worktree(ctx, cwds, paths) if not ms else ("", "")
            if ms:
                tid = ms[0].name[:-len("-merge-platform.md")]
                hs, ht = f"（無派工單，由合併單 {ms[0]} 推得）", 0
            elif cwt:
                tid, hs = ctid, f"（無派工單，由 pane cwd 所在 worktree {cwt} 推得）"
                br = dict(wts).get(cwt, "")
                # PR 紀錄指向這個分支 → 已開 task PR（推 PR 後 swe 再 commit 同步紀錄也算）；沒有或屬別的分支 → 本分支尚未開 PR
                ht = 0 if record_points_to(hd / f"{tid}-merge-platform.md", cwt, br) else float("inf")
            else:
                return ("unknown", "?", f"找不到交接單 {hd}/*-{lbl}.md，也沒有 *-{lbl} worktree、合併單或 pane cwd 所在的任務 worktree"
                        f"（cwd：{'、'.join(c for c in cwds if c) or '無'}）")
    mr, vf = hd / f"{tid}-merge-platform.md", hd / f"{tid}-verify-fail.md"

    def newer(a, b):
        ta, tb = mtime(a), mtime(b)
        return ta is not None and tb is not None and ta > tb

    def handed():
        t = mtime(mr)
        return t is not None and t > (ht or 0)

    def landed(since=None):
        args = ["log", "-1", "main", "--grep", tid, "--format=%h", *([f"--since=@{since}"] if since is not None else []), "--", f"{rs}/crates"]
        return bool(ctx.git(*args)[1].strip())

    # 同 Task ID 多個 worktree：pane cwd（屬本任務或即派工單指定者）＞ 派工單分支／Worktree 欄 ＞ 名稱規則（2026-12-20 SWEFACTS-stale-worktree）
    pw = cwd_worktree(ctx, cwds, paths)[0] if cwds and not cwt else ""
    pw = pw if pw and (pw == tw or same_task(Path(pw).name, tid)) else ""
    wt = cwt or pw or tw or next((w for w in paths if re.search(rf"/{re.escape(tid)}-{re.escape(lbl)}(/[^/]+)?$", w)), "") \
        or next((w for w in paths if w.endswith(f"/{tid}")), "") \
        or next((w for w in paths if re.search(rf"/{re.escape(tid)}-[^/]+(/[^/]+)?$", w)), "")
    wt = wt or mr_wt(ctx, mr, tid, wts)   # 修正單沿用他人命名的 worktree（如 SA-204b → SA-204-swe-1082）
    if wt and not handed():
        pat = re.compile(rf"(?m)^\*\*Worktree:\*\*\s*{re.escape(wt.rstrip('/'))}/?\s*$")
        alts = sorted((p for p in hd.glob("*-merge-platform.md") if pat.search(p.read_text(encoding="utf-8", errors="replace"))),
                      key=lambda p: p.stat().st_mtime, reverse=True)
        if alts and (mtime(alts[0]) or 0) > (ht or 0):
            mr = alts[0]
            tid = mr.name[:-len("-merge-platform.md")]
            vf = hd / f"{tid}-verify-fail.md"
    hmt0 = mtime(hs)   # 派工單最後修改時間（租約起算；swe 改 Reply 也會延長）
    if wt:
        br = L.run(["git", "-C", wt, "branch", "--show-current"], timeout=30)[1].strip()
        if br.startswith("prep/"):   # 出版準備分支：基底是出版線，task_pr.py open 會拒絕；不催開 PR（REGRESS-verdict-gate 第 9 點）
            return prep_stage(tid, br, wt, h, hs)
        rc, o, _ = L.run(["git", "-C", wt, "rev-list", "--count", "main..HEAD"], timeout=30)
        n = int(o.strip()) if rc == 0 and o.strip().isdigit() else 0
        n = backport_own(wt, br, n) if BB.BRANCH_RE.fullmatch(br or "") else n   # backport：自有 commit 從基底（rc／正式版 tag）算，0 → 走 dev／decide
        dirty = len([x for x in L.run(["git", "-C", wt, "status", "--porcelain", "-uno"], timeout=60)[1].splitlines() if x])
        head = L.run(["git", "-C", wt, "rev-parse", "HEAD"], timeout=30)[1].strip()
        # 規則順序（2026-12-20 SWEFACTS-desc-only-fix）：已合入 > PR 紀錄屬本分支且 head 一致 > 退回 head／mtime 判斷
        own = record_points_to(mr, wt, br)
        merged = merged_line(mr) if own else ""
        if merged and (n == 0 or record_head(mr) == head):
            return ("wait", tid, f"PR 已合入（{mr}：**已合入：** {merged}），等收尾與出版；這段時間不要改分支、不要再 commit。")
        hold = L.hold_line(read(mr)) if own else ""   # 暫緩合併（2026-12-23 PR-HOLD）：PR 已開、等解除條件 → wait，推進器照常關 tab 釋放名額
        # 待拆除（2026-12-22 SWE-SLOT-D-067）：沒有派工單、分支 0 commit、工作樹全乾淨、任務已有合入 main 的 PR → done（規則 2 關 tab），不再催 commit。
        #   有派工單（剛開工、或 Redo 任務有舊的已合入 PR）不走這條，仍照常 dev。
        #   寬限（PR #602 review）：lead 先建 worktree／tab 再寫派工單，空窗期也是無派工單、0 commit、乾淨 → worktree 建立
        #   （<wt>/.git 的 mtime，不用 HEAD commit 時間）未滿 SWE_TEARDOWN_GRACE（預設 900 秒，比照 SWE_UNKNOWN_GRACE）仍判 dev。
        #   git rev-list／status 失敗或逾時 → 不判 done（失敗會被當成 0 commit／乾淨）。
        tg = int(os.environ.get("SWE_TEARDOWN_GRACE") or 900)
        wct = mtime(Path(wt) / ".git")
        if h is None and rc == 0 and n == 0 and dirty == 0 and wct is not None and time.time() - wct >= tg:
            src, so, _ = L.run(["git", "-C", wt, "status", "--porcelain"], timeout=60)
            ev = task_merged(ctx, tid, mr) if src == 0 and not so.strip() else ""
            if ev:
                return ("done", tid, f"待拆除：{hs}，分支 {br} 相對 main 0 個 commit、工作樹乾淨，任務已有合入 main 的 PR（{ev}）；"
                        "沒有工作，關 tab 釋放 swe 名額（worktree 由 wt-cleanup 回收）；不要再 commit、不要開 task PR。")
        opened = own and dirty == 0 and bool(head) and record_head(mr) == head   # 派工單之後被追加 Reply 也不退回 handoff
        rejected = bool(head) and rejected_head(vf) == head and not label_fixed(vf, mr)   # 退回後才寫入／移除暫緩行（紀錄較新）仍待修（PR-HOLD 審查）
        if opened and not newer(vf, mr) and not rejected:
            return ("wait", tid, f"已開 task PR（紀錄 {mr}，head {head[:12]} 與分支一致），等 review／CI／合併；這段時間不要改分支（衝突或退回時推進器另行通知）。"
                    + (f"暫緩合併中（**暫緩合併：** {hold}）：通過後也不合併，解除後推進器照常合併。" if hold else ""))
        if held_by_lead(h) and not handed():   # SWE-hold（2026-12-26 review）：退回／衝突也不催，先於 conflict／fix 判斷（PR #827 review）
            return ("held", tid, f"lead 已裁決停放（{hs} 內有 **停放（lead 裁決）：**）：不催 swe 改 code／commit；{wt}（分支 {br}）的 {n} 個 commit、{dirty} 個未提交改動保留，worktree 不動。推進器關 tab 釋放 swe 名額；恢復時 lead 派新單。")
        if (handed() or opened) and (newer(vf, mr) or rejected) and last_section_conflict(vf):
            return ("conflict", tid, f"task PR 與 main 衝突（衝突退回單 {vf}），GitHub 無法合併。下一步：先在 worktree 併 main：`git -C {wt} merge main`（不要 rebase／force），"
                    f"解衝突（Edit 工具改檔，保留 main 既有程式碼）→ `git -C {wt} commit`（訊息含 {tid}）→ "
                    f"在 {wt} 內執行 python3 -I {TASKPR} open {tid} 重推（同一張 PR 更新），看最後一行 TASKPR OPEN；PR 更新後重新 review。")
        if (handed() or opened) and newer(vf, mr):
            return ("fix", tid, f"PR 檢查 FAIL（merge-guard／CI／review）：{vf}。下一步：Read 該檔 → 在 {wt} 修正，commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）（訊息含 {tid}）→ "
                    f"在 {wt} 內執行 python3 -I {TASKPR} open {tid} 重推（沿用 PR 紀錄 {mr} 的標題與說明；要改說明加 --body-file - 從 stdin 餵），看最後一行 TASKPR OPEN；PR 更新後重新 review。")
        if (handed() or opened) and rejected:
            return ("fix", tid, f"分支 HEAD 與上次被退回的 head 相同（{vf} 最後一段）：沒有修正就重推，會以同一理由再被退回。下一步：Read {vf} 最後一段 → 在 {wt} 修正"
                    f"（task PR 不得改 handoff/：`git -C {wt} checkout main -- <列出的 handoff 檔>`，main 沒有的檔 `git -C {wt} rm`）→ commit（訊息含 {tid}）→ 在 {wt} 內執行 python3 -I {TASKPR} open {tid} 重推。")
        if hold and dirty == 0 and (opened or handed()):
            return ("wait", tid, f"已開 task PR 且暫緩合併（紀錄 {mr}：**暫緩合併：** {hold}）；審查與 CI 照常，解除前不合併。"
                    "這段時間不要改分支；tab 可關，解除後由推進器照常合併（退回時另行通知）。")
        if dirty > 0:
            return ("dev", tid, f"{wt} 有 {dirty} 個未 commit 的改動。下一步：改完後 git -C {wt} commit（訊息含 {tid}），commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）。")
        if n == 0 and handed():
            return ("wait", tid, f"分支已合入 main（PR 已合併，紀錄 {mr}），等收尾與出版；這段時間不要改分支。")
        lease = int(os.environ.get("SWE_LEASE") or 5400)   # 租約：派工後這麼久仍 0 commit、無未提交改動 → 交 lead（2026-12-16 swe-20261448／49 派到已合入的 D-020／D-022，回「事實不變」不符 DECIDE_RE，佔名額 16 小時）
        if (n == 0 and not asks_lead(h) and hmt0 is not None and time.time() - hmt0 >= lease
                and not L.run(["git", "-C", wt, "status", "--porcelain"], timeout=60)[1].strip()):   # 含未追蹤檔：新檔也算在開發
            return ("decide", tid, f"租約到期：派工 {int((time.time() - hmt0) // 60)} 分鐘仍無任何 commit／未提交改動（分支 {br} 相對 main 0 個 commit；任務可能已在 main 或卡住）；停止催 swe，交 lead 結案或重派並關 tab 釋放名額。")
        if n == 0 and asks_lead(h):
            return ("decide", tid, f"swe 回報無變更、請 lead 裁決（{hs} 的 ## Reply），分支 {br} 相對 main 0 個 commit、無未提交改動；停止催 swe，交 lead 結案或重派並關 tab 釋放名額。")
        if n == 0:
            return ("dev", tid, f"{wt}（分支 {br}）尚無 commit。下一步：依交接單 {hs} 改程式碼，commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）（訊息含 {tid}）。")
        if BB.BRANCH_RE.fullmatch(br or ""):   # backport 分支只 commit＋--seal，不開 task PR（2026-12-22 BACKPORT-pump-task-pr）
            return backport_stage(ctx, tid, br, wt, h, hs)
        if handed():
            return ("wait", tid, f"已開 task PR（紀錄 {mr}），等 review／CI／合併；這段時間不要改分支（衝突或退回時推進器另行通知）。")
        return ("handoff", tid, f"分支 {br} 已有 {n} 個 commit，但還沒開 task PR（沒有比交接單新的 PR 紀錄 {mr}）。下一步（commit 前本機 cargo check／test 應已通過）："
                f"在 {wt} 內執行 python3 -I {TASKPR} open {tid} --title \"<一句摘要>\" --body-file -，PR 說明從 stdin 餵（heredoc，結束標記加引號；內容：Task ID、分支、worktree、"
                "交接單路徑、git log --oneline main..HEAD、改了哪些檔與原因、驗收條件；純文件任務加「**純文件：** 是」（純設定任務加「**純設定：** 是」），crates 淨刪超過 150 行加「**大量刪除：** <理由>」），"
                "看最後一行 TASKPR OPEN。不直接執行 gh、不 prompt platform、不合併、不移除 worktree。")
    # worktree／分支已被合入收尾清掉：PR 紀錄（含已封存到 handoff/archive/）有「**已合入：**」且屬本 swe → done，不叫 swe 重建 worktree（2026-12-20 D-031）
    for rec in (mr, hd / "archive" / f"{tid}-merge-platform.md"):
        merged = merged_line(rec)
        if merged and (record_points_to(rec, f"{root}-wt/{tid}-{lbl}", f"{tid}-{lbl}") or (rec == mr and handed())):
            return ("done", tid, f"PR 已合入（{rec}：**已合入：** {merged}），worktree／分支已清理；不要重建 worktree、不要重工。")
    hmt = mtime(hs)
    if landed() and (handed() or (hmt is not None and landed(hmt))):
        return ("done", tid, "PR 已合入 main、worktree 已清理。")
    return ("start", tid, f"沒有 {tid} 的 worktree。下一步：git -C {root} worktree add -b {tid}-{lbl} {root}-wt/{tid}-{lbl} main，貼輸出後依交接單 {hs} 開發（之後一律用該 worktree 的絕對路徑）。")


def main(argv):
    if len(argv) < 3 or argv[0] != "--root":
        print("unknown\t?\t用法：swe_facts.py --root <repo> <label> [<pane cwd>…]｜--root <repo> --wt <label>")
        return 2
    if argv[2] == "held" and len(argv) > 3:   # swe-fix-start.sh：該任務最新 swe 派工單是否有停放標記（退出碼 0＝停放）
        return 0 if task_held(L.Ctx(argv[1]), argv[3]) else 1
    if argv[2] == "--wt":   # lib-roles.sh swe_wt：最新派工單指定的既有 worktree
        ctx = L.Ctx(argv[1])
        h = latest_ticket(ctx.handoff, argv[3], session_task(ctx) if argv[3] == "swe-ommd" else "") if len(argv) > 3 else None
        print(ticket_worktree(ctx.root, h.read_text(encoding="utf-8", errors="replace"), L.worktree_list(ctx)) if h else "")
        return 0
    print("\t".join(facts(L.Ctx(argv[1]), argv[2], tuple(c for c in argv[3:] if c))))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
