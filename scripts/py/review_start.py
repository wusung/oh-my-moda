#!/usr/bin/env -S python3 -I
"""開 review tab 審查 PR（scripts/review-start.sh 的實作；2026-12-09 由 bash 改寫並支援 pr/*）。

非常駐、同時最多 REVIEW_CAP 個（review_slots.py，預設 3，每 PR head 一個）、不佔 swe 名額；判定寫回後由推進器規則 10c 關 tab，不重啟。由推進器規則 10b 在 PR 為 WAIT、且目前 PR head 沒有成立的判定時呼叫
（批次 PR 與 coordinator 的 pr/* PR 共用同一個 review tab；兩者都在等時批次優先，見 pr_pump.py）。
用法：review-start.sh <batch id（YYYYMMDD-HHMM）| pr/<slug> | <TaskID>-… | 出版線修正分支（RELEASE-v*／REGRESS-*／INTEGRATE-*／FIX-*／DEVELOP-*）> <PR 編號> <PR head 40 位>
  task PR（<TaskID>-…，PR-PER-TASK 2026-12-09）與 fix PR（出版線修正分支，2026-12-10）：審查資料同 pr/*（PR.diff＝merge-base(origin/main, head)..head），review 單另列該任務的
  PR 紀錄（handoff/<ID>-merge-platform.md，含驗收條件）；判定格式同批次（FAIL 清單以 Task ID 開頭，pr_merge.py 據此寫 verify-fail）。
做法：
  ① 開工紀錄 REVIEW_REC（<n> <head> <pane|-> <epoch> <batch id|pr/<slug>>）在建立 tab 之前寫入；判定只在 review 單比紀錄新、且 n／head 相符時成立
  ② 產生審查資料到中立目錄 $COORD/.review/PR-<n>/：files.txt（改動檔案）、checks.md（自動檢查，含敏感路徑分級 pr_policy.py）；
     批次：<TaskID>.diff（任務完整 diff，含 crates 以外）；pr/*：PR.diff（PR 完整 diff＝merge-base(origin/main, head)..head）；
     超過 REVIEW_SPLIT（預設 1500）行切成 <名稱>.part-NN.diff；重產 review 單 handoff/PR-<n>-review.md（格式兩者相同；pr/* 的任務欄為「—」）
     pr/* 的 head 不在本機 → 先 git fetch origin refs/heads/<分支>（作者自己推的分支）。
  ③ 以中立目錄為 cwd 開 tab（不載入 PR 分支的 .claude／CLAUDE.md），啟動
     `env OMMD_AGENT_ROLE=review CLAUDE_MODA_MODEL=<審查模型> moda --setting-sources user --permission-mode dontAsk --settings <審查目錄>/review-settings.json --disallowedTools …`：
     沒有 Bash；hooks 在使用者設定，照常生效；
     dontAsk（2026-12-18 #312 review tab blocked 2 小時 40 分）：不跳任何權限詢問，未列入 allow 的工具呼叫直接拒絕；moda 包裝見到 --permission-mode
     就不加 --dangerously-skip-permissions。review-settings.json（每次重產）只允許 Read／Grep／Glob 與 Edit 本 PR 的 review 單（絕對路徑），
     deny Write／NotebookEdit 與憑證路徑；AskUserQuestion／EnterPlanMode／ExitPlanMode 列入 disallowedTools（會開對話框等人回答）。
     同一 head 的 review tab 卡住被推進器回收 2 次（review_stuck.gated，規則 10c）→ REVIEW SKIP，已交 coordinator。
     環境變數 OMMD_AGENT_ROLE=review 供 git-guard／path-typo-guard 辨識角色（review 判定只寫開工紀錄那個 PR 的 review 單；edit-guard 2026-12-10 移除後，寫檔範圍只靠工具組與提示約束）
--reserved --tok=<token>：review_next.py（review_slots.dispatch）已在鎖內預留分頁名額（紀錄帶 token），這裡不再預留；建置期間以 keep_alive 續約；
  失敗的預留只移除自己 token 的那一筆；bind 失敗（token 紀錄已逾時失效）→ 關閉剛建的 tab、不補寫（fail closed，2026-12-25 #803 退回 (b)）。
最後一行：REVIEW STARTED <pane> PR #<n> | REVIEW REUSED PR #<n> 沿用 <舊> → <新> | REVIEW SKIP <原因>
"""
import json
import os
import re
import shutil
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402
import pr_policy  # noqa: E402
import review_reuse  # noqa: E402
import review_slots  # noqa: E402
import review_stuck  # noqa: E402

SECRET_RULES = (
    ("openai-key", r"sk-[A-Za-z0-9_-]{20,}"),
    ("github-token", r"(ghp_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,})"),
    ("aws-key", r"AKIA[0-9A-Z]{16}"),
    ("private-key", r"BEGIN [A-Z ]*PRIVATE KEY"),
    ("moda-master-key", r"master_key"),
)
DISALLOWED = "Bash,NotebookEdit,WebFetch,WebSearch,Agent,Task,AskUserQuestion,EnterPlanMode,ExitPlanMode"
CRED_DENY = ("Read(~/.config/litellm-moda/**)", "Read(~/.config/claude-oauth/**)", "Read(~/.config/gh/**)", "Read(~/.config/nvidia/**)",
             "Read(~/.claude/.credentials.json)", "Read(**/.env)", "Read(**/.env.*)")


def review_settings(review_file):
    """review tab 的 --settings（dontAsk）：只讀工具＋Edit 本 PR 的 review 單；其餘一律拒絕、不詢問。
    權限規則的絕對路徑寫成 //<path>（Claude Code 語法：單一 / 是相對於設定檔目錄）。"""
    return {"permissions": {"defaultMode": "dontAsk",
                            "allow": ["Read", "Grep", "Glob", f"Edit(/{review_file})"],
                            "deny": ["Write", "NotebookEdit", *CRED_DENY]}}


REVIEW_MODEL_DEFAULT = "nim/nemotron-3.5-super-120b"   # 只影響 review 分頁（使用者 2026-12-27：review 改用 NIM；之前 claude-sonnet-5-6）；覆寫：環境變數 OMMD_REVIEW_MODEL
MODEL_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._:/-]*$")   # 會進 shell 指令（pane run），只允許安全字元


def agent_model_flag():
    """~/.local/state/oh-my-moda/agent-model 內的 Claude 模型（moda 包裝同一個旗標檔）；沒有或不是 claude-* → 空字串。"""
    try:
        with open(os.path.expanduser("~/.local/state/oh-my-moda/agent-model"), encoding="utf-8") as f:
            m = f.read().strip()
    except OSError:
        return ""
    return m if m.startswith("claude-") else ""


def review_model():
    """review 分頁的模型：OMMD_REVIEW_MODEL（非空）優先，其次 agent-model 旗標檔，否則 REVIEW_MODEL_DEFAULT。格式不合 → ValueError（不開分頁）。"""
    m = (os.environ.get("OMMD_REVIEW_MODEL") or "").strip() or agent_model_flag() or REVIEW_MODEL_DEFAULT
    if not MODEL_RE.fullmatch(m):
        raise ValueError(f"OMMD_REVIEW_MODEL 格式不合：{m[:40]!r}")
    return m


def launch_cmd(settings_file, model=None):
    # --model 在 moda 包裝的 "$@" 內，排在包裝自己的 --model 之後；重複旗標以最後一個為準，所以 agent-model（包裝的預設）蓋不掉本參數
    # 非 Claude 模型另設 CLAUDE_MODA_MODEL：moda 才會固定走 litellm-moda，不因 agent-model／opus-until 改走 Claude 登入（那邊沒有 NIM 模型）
    model = model or review_model()
    route = "" if model.startswith("claude-") else f"CLAUDE_MODA_MODEL={model} "
    return (f"env OMMD_AGENT_ROLE=review {route}moda --setting-sources user --permission-mode dontAsk "
            f"--settings '{settings_file}' --model {model} --disallowedTools '{DISALLOWED}'")


class Skip(Exception):
    def __init__(self, msg, code):
        super().__init__(msg)
        self.msg, self.code = msg, code


def flag(name, items, k=40):
    if items:
        return [f"- **{name}**：", *[f"  - {x}" for x in items[:k]]]
    return [f"- {name}：無"]


def must(ctx, *args):
    """git 指令的 stdout；失敗 → Skip（審查資料不完整就不開 review，避免以空 diff 審查）。"""
    rc, o, e = ctx.git(*args)
    if rc:
        raise Skip(f"git {' '.join(args[:2])} 失敗：{(e.strip().splitlines() or [''])[-1][:200]}", 1)
    return o


def write_split(path_stem, text, limit):
    """寫 <stem>.diff；超過 limit 行切成 <stem>.part-NN.diff（同 split -l -d -a 2）。回傳檔案清單。"""
    lines = text.splitlines(keepends=True)
    if len(lines) <= limit:
        p = Path(f"{path_stem}.diff")
        p.write_text(text, encoding="utf-8")
        return [p]
    out = []
    for i in range(0, len(lines), limit):
        p = Path(f"{path_stem}.part-{i // limit:02d}.diff")
        p.write_text("".join(lines[i:i + limit]), encoding="utf-8")
        out.append(p)
    return out


def numstat(ctx, a, b):
    add = dele = 0
    for row in must(ctx, "diff", "--numstat", a, b).splitlines():
        f = row.split("\t")
        if len(f) >= 3:
            add += int(f[0]) if f[0].isdigit() else 0
            dele += int(f[1]) if f[1].isdigit() else 0
    return f"{add}／{dele}"


def git_grep(ctx, pat, head, paths, extra=()):
    if not paths:
        return []
    rc, out, _ = L.run(["git", "-C", str(ctx.root), "--literal-pathspecs", "grep", *extra, "-nE", pat, head, "--", *paths], timeout=120)
    res = []
    for line in out.splitlines():   # <head>:<path>:<行>:<內容>
        f = line.split(":", 3)
        if len(f) >= 3:
            res.append((f[1], f[2]))
    return res


def build(ctx, kind, B, n, H):
    RD = ctx.coord / ".review" / f"PR-{n}"
    shutil.rmtree(RD, ignore_errors=True)
    RD.mkdir(parents=True)
    split = int(os.environ.get("REVIEW_SPLIT") or 1500)
    base = pr_policy.diff_base(lambda *a: ctx.git(*a)[0] == 0) if kind != "batch" else "main"
    rng = f"{base}...{H}"
    try:   # 改動清單只算一次（pr_policy.diff_entries：NUL 分隔、含符號連結）；git 失敗 → Skip（不當成空清單，fail-closed）
        entries = pr_policy.diff_entries(str(ctx.root), base, H)
    except pr_policy.PolicyError as e:
        raise Skip(f"取 PR diff 失敗：{e}", 1) from e
    ALL = [p for p, _, _ in entries]
    EXIST = [p for p, st, _ in entries if st != "D"]
    files = [f"# PR #{n}（{B}，head {H}）改動檔案", "", must(ctx, "diff", "--stat=200", rng).rstrip("\n"), ""]
    rows = []
    if kind == "batch":
        files.append("## 逐任務")
        merges = []
        for sha, subj in L.batch_merges(ctx, H, first_parent=True):
            m = re.match(rf"^Merge branch '({L.TASK_RE})-", subj)
            if m:
                merges.append((sha, m.group(1)))
        for M, tid in merges:
            files += ["", f"### {tid}", must(ctx, "diff", "--name-status", f"{M}^1", M).rstrip("\n")]
            parts = write_split(RD / tid, must(ctx, "diff", f"{M}^1", M), split)
            rows.append(f"| {tid} | {ctx.handoff}/{tid}-merge-platform.md | {' '.join(str(p) for p in parts)} | {numstat(ctx, f'{M}^1', M)} |")
    else:
        files += ["## commit（PR 的改動目的以 commit 訊息為準）", ctx.git("log", "--no-merges", "--format=%h %s", f"{base}..{H}")[1].rstrip("\n")]
        mb = must(ctx, "merge-base", base, H).strip()
        parts = write_split(RD / "PR", must(ctx, "diff", mb, H), split)
        if kind == "task":
            rows.append(f"| {L.task_rid(B)} | {L.task_record(ctx, B)} | {' '.join(str(p) for p in parts)} | {numstat(ctx, mb, H)} |")
        else:
            rows.append(f"| —（pr/* 沒有任務） | — | {' '.join(str(p) for p in parts)} | {numstat(ctx, mb, H)} |")
    (RD / "files.txt").write_text("\n".join(files) + "\n", encoding="utf-8")

    links = {p for p, _, lk in entries if lk}
    _, hits = pr_policy.classify_paths(ALL, kind, ctx.rs, links)
    pol = [f"{p}（{pr_policy.sensitive_reason(p, kind, ctx.rs, p in links)}）" for p in hits]
    secrets = []
    for rule, pat in SECRET_RULES:
        secrets += [f"{p}:{ln}（{rule}）" for p, ln in git_grep(ctx, pat, H, EXIST, ("-I",))]
    conflicts = [f"{p}:{ln}" for p, ln in git_grep(ctx, r"^(<<<<<<< |>>>>>>> |=======$)", H, EXIST)][:20]
    checks = ["# 自動檢查（review-start.sh 實測，供參考；仍需判斷是否屬於問題與歸屬哪個任務）", ""]
    checks += flag("crates/ 以外的檔案（.rs 不會被編譯；其他檔案確認是否與任務相關）",
                   [p for p in ALL if not p.startswith(f"{ctx.rs}/crates/") and not re.match(r"^docs/(test-reports|qa)/", p)])
    checks += flag("重複巢狀目錄（例：oh-my-moda/oh-my-moda/）", [p for p in ALL if re.search(r"(^|/)([^/]+)/\2/", p)])
    checks += flag("備份／暫存檔", [p for p in ALL if re.search(r"(\.(backup|bak|orig|rej|tmp|swp|current|fixed)[0-9]*$|~$|(^|/)tmp/)", p)])
    checks += flag("衝突標記（檔案:行）", conflicts)
    checks += flag("改到 scripts／hooks／.claude／.github／AGENTS.md", [p for p in ALL if re.match(r"^(scripts/|\.claude/|\.github/|AGENTS\.md$|.*/hooks/)", p)])
    checks += flag("資源類／策略面路徑（scripts/py/pr_policy.py；PASS 後不自動合併，改由使用者在 GitHub 合併）", pol)
    checks += flag("疑似憑證（只列檔案:行與規則）", secrets[:20])
    checks.append("- 預期會出現、不算問題：docs/test-reports/<TaskID>.md、docs/qa/<TaskID>.md（platform 寫的測試與 QA 報告）")
    (RD / "checks.md").write_text("\n".join(checks) + "\n", encoding="utf-8")
    return RD, rows


def ticket(ctx, kind, B, n, H, RD, rows):
    F = ctx.review_file(n)
    if kind == "batch":
        bg = (f"批次 `{B}` 已在批次 worktree 通過 build＋test＋驗收，開了 GitHub PR #{n} 等 review。你的判定決定是否合入 main："
              "PASS → 腳本以 merge commit 合併（碰敏感路徑則改由使用者在 GitHub 合併）；FAIL → 你列出的任務退回原分支修正，本批撤下。")
        step2 = (f"2. 對上表每個任務：Read 它的合併單，記下驗收條件與 REQ 編號；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path {ctx.sa_dir}，"
                 "files_with_matches）找到檔案後 Read 其功能描述與驗收條件。")
        step4 = ("4. 逐任務核對：自動檢查的項目是否屬於該任務；改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、"
                 "錯誤被吞掉）、刪掉既有行為、與任務無關的改動、任務分支改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。"
                 "不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。"
                 "以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。")
        fmt = L.review_fmt("batch")
    elif kind == "task":
        bg = (f"任務 {L.task_id(B)} 的 PR #{n}（swe 分支 `{B}`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。"
              "CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併"
              "（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。")
        step2 = (f"2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path {ctx.sa_dir}，"
                 "files_with_matches）找到檔案後 Read 其功能描述與驗收條件。")
        step4 = ("4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、"
                 "與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。"
                 "以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。")
        fmt = L.review_fmt("task")
    else:
        bg = (f"coordinator 的基礎設施 PR #{n}（分支 `{B}`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。"
              "你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。")
        step2 = f"2. Read {RD}/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（{ctx.root}/.claude/skills/oh-my-moda-workflow/reference/）。"
        step4 = ("4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、"
                 "繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。"
                 "不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。"
                 "以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。")
        fmt = L.review_fmt("pr")
    text = [f"**Task ID:** PR-{n}-review", "**From:** 推進器（review-start.sh，自動）", "**To:** review（非常駐 tab）",
            f"**Background:** {bg}", f"**PR head：** {H}",
            f"**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 {RD}/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。",
            "", "## 本批任務", "| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |", "|---|---|---|---|", *rows,
            "", "**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）",
            f"1. Read {RD}/checks.md 與 {RD}/files.txt：記下自動檢查列出的項目與改了哪些檔。", step2,
            "3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。", step4,
            f"5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：{fmt}。Head 照抄 `{H}`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。",
            f"6. Read {F}（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。",
            "", "## Reply（review 判定寫在此行之後）", ""]
    F.write_text("\n".join(text), encoding="utf-8")
    return F


def herdr_json(*args):
    return L.run_json(["herdr", *args], timeout=60)


def close_tab(pane):
    """依 pane 找 tab_id 後關閉（綁定失敗時用）；查不到也不補寫紀錄。"""
    panes = L.herdr_panes() or []
    tab = next((p.get("tab_id") for p in panes if isinstance(p, dict) and p.get("pane_id") == pane), "")
    if tab:
        L.run(["herdr", "tab", "close", tab], timeout=30)


def start(ctx, who, n, H, reserved=False, tok=""):
    """reserved：呼叫端（review_next.py）已在鎖內預留名額（review_slots.reserve_tok），tok 為該預留的 token；否則這裡自己預留（上限、去重）。
    任何在 tab 綁定前的失敗 → release 自己 token 的預留紀錄（不留佔位）；綁定後的失敗保留紀錄（tab 仍在，由 review_stuck 回收）。
    建置期間（held）每 KEEP_ALIVE_EVERY 秒續約預留，避免 build 超過 STARTING_MAX 時被另一次 dispatch 視為失效。"""
    kind = "pr" if L.PR_RE.match(who) else ("task" if L.is_change_branch(who) else "batch")   # fix 分支的審查格式同 task
    B = who if kind != "batch" else f"batch-{who}"
    if reserved and not tok:
        raise Skip("預留缺少 token（review-start.sh --reserved 需 --tok=）", 1)
    held, bound, stop_beat = reserved, False, None
    try:
        if reserved:
            stop_beat = review_slots.keep_alive(ctx, n, H, tok)
        if not L.ensure_commit(ctx, H, B if kind != "batch" else None):
            raise Skip(f"本機沒有 PR head {H}", 1)
        try:
            model = review_model()
        except ValueError as e:
            raise Skip(str(e), 1)
        if L.review_verdict(ctx, n, H):
            raise Skip(f"PR #{n} head {H[:7]} 已有判定", 0)
        old, _why = review_reuse.check(ctx, n, H, kind)   # 併 main 後沿用原 PASS（review_reuse.py；不成立 → 照常重審；批次不沿用）
        if old:
            review_reuse.apply(ctx, n, H, old)
            return f"REVIEW REUSED PR #{n} 沿用 {old[:7]} → {H[:7]}（未開 review tab）"
        if review_stuck.gated(ctx, n, H):
            raise Skip(f"PR #{n} head {H[:7]} 的 review tab 已卡住被回收 {review_stuck.aborts(ctx, n, H)} 次，已交 coordinator（{review_stuck.ticket_path(ctx, n)}）", 0)
        if not reserved:
            st, why, tok = review_slots.reserve_tok(ctx, n, H, who)   # 上限、同 PR head 去重、同 PR 他 head 未結 → 不開；狀態不明 → 不開（fail closed）
            if st != "ok":
                raise Skip(why, 0)
            held = True
            stop_beat = review_slots.keep_alive(ctx, n, H, tok)
        RD, rows = build(ctx, kind, B, n, H)   # 先產審查資料（失敗 → Skip，不建 tab）
        F = ticket(ctx, kind, B, n, H, RD, rows)
        SF = RD / "review-settings.json"
        SF.write_text(json.dumps(review_settings(F), ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        j = herdr_json("tab", "create", "--workspace", L.WS, "--label", "review", "--cwd", str(RD), "--no-focus")
        pane = ((((j or {}).get("result") or {}).get("root_pane") or {}).get("pane_id")) or ""
        if not pane:
            raise Skip("建立 tab 失敗", 1)
        if stop_beat:
            stop_beat()
            stop_beat = None
        bound = review_slots.bind(ctx, n, H, pane, tok)
        if not bound:
            close_tab(pane)   # 預留已失效（token 紀錄不在）→ 關掉剛建的 tab，不補寫、不改他人紀錄
            held = False
            raise Skip(f"預留已失效（token {tok}），已關閉分頁 {pane}；未開審查", 1)
        L.run(["herdr", "pane", "run", pane, launch_cmd(SF, model)], timeout=60)
        for _ in range(40):
            j = herdr_json("agent", "get", pane)
            if ((((j or {}).get("result") or {}).get("agent") or {}).get("agent_status")) == "idle":
                break
            time.sleep(3)
        what = {"batch": f"批次 {B} 的 PR #{n} review", "pr": f"coordinator 的 PR #{n}（{B}）review"}.get(kind, f"任務 PR #{n}（{B}）review")
        rc, _, _ = L.run(["herdr", "agent", "prompt", pane,
                          f"請執行 {F}（{what}；只讀，判定寫在該單 Reply 區）。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene）；交接單用絕對路徑；Edit 前先 Read，old_string 從 Read 輸出逐字複製。"], timeout=60)
        if rc:
            raise Skip(f"派工失敗（pane {pane}）", 1)
        ctx.log("review", f"start {pane} PR #{n}（{B}，head {H[:7]}，model {model}）")
        return f"REVIEW STARTED {pane} PR #{n}"
    finally:
        if stop_beat:
            stop_beat()
        if held and not bound:
            review_slots.release(ctx, n, H, tok)


def main(argv):
    reserved_arg = [a for a in argv if a == "--reserved" or a.startswith("--tok=")]
    reserved = "--reserved" in reserved_arg   # review_next.py 已預留名額（review_slots.dispatch）
    tok = next((a[len("--tok="):] for a in reserved_arg if a.startswith("--tok=")), "")
    argv = [a for a in argv if a not in reserved_arg]
    if len(argv) != 5 or argv[0] != "--root":
        print("REVIEW SKIP 用法：review-start.sh <batch id|pr/<slug>|<TaskID>-…|出版線修正分支> <PR 編號> <PR head 40 位>")
        return 1
    ctx = L.Ctx(argv[1])
    who, n, H = argv[2:]
    if not ((re.fullmatch(r"[0-9]{8}-[0-9]{4}", who) or L.PR_RE.match(who) or L.is_change_branch(who)) and re.fullmatch(r"[0-9]+", n) and re.fullmatch(r"[0-9a-f]{40}", H)):
        print("REVIEW SKIP 用法：review-start.sh <batch id|pr/<slug>|<TaskID>-…|出版線修正分支> <PR 編號> <PR head 40 位>")
        return 1
    ctx.coord.mkdir(parents=True, exist_ok=True)
    ctx.pump_dir.mkdir(parents=True, exist_ok=True)
    try:
        print(start(ctx, who, n, H, reserved, tok))
    except Skip as e:
        print(f"REVIEW SKIP {e.msg}")
        return e.code
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
