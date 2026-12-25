#!/usr/bin/env -S python3 -I
"""驗收檔是否過期（lib-roles.sh acc_stale／accepted、qa_gate.py accepted 共用；推進器規則 6）。

判定對應版本（D-125-pump-verdict 2026-12-25；verdict_applies）：推進器只把 PASS 當成有效判定，前提是判定段說明它對應的部署（主執行檔 deployed.json，或並行槽 lines/v*/deployed.json 經 deploy_slots.slots 驗證者，任一對應即有效）：
  新格式：判定段（含最後判定行的 `##` 段）有一行 `**判定版本：** <X.Y.Z-rc.N 或 vX.Y.Z>`，值須等於部署 semver（rc）或與部署 semver 同一版本線（vX.Y.Z）。
  舊格式（沒有該行，既有驗收檔不改）：段標題列的部署 hash 須與 deployed.json hash 前綴相符。
  值無法解析、部署紀錄缺、判斷不出 → 未判定（不推 PM 標 Done）。只改推進器的 PASS；FAIL、done_verdict.py（done-audit）不受影響。

過期＝該任務在驗收之後有新的程式改動，舊的 PASS／FAIL 不能再拿來標 Done／Redo，要 qa 重驗。任一成立即過期：
  a) 舊條件：main 上有非 merge commit 改 oh-my-moda/crates、標題帶該 Task ID（邊界精確），且比驗收檔最後一次 commit 新。
  b) 2026-12-18 起：main 上有該任務 swe 分支的 PR 合併（merge 標題 `Merge pull request #N from <owner>/<ID>-swe-…`，
     `<ID>-swe-` 精確比對：SA-07 不配 SA-073-swe-…、SA-073 不配 SA-0730-swe-…），且比驗收檔最後一輪 qa 實測新。
     「最後一輪 qa 實測」＝驗收檔中「## 重驗」段數達到目前段數的最早 commit（沒有重驗段＝建立驗收檔的 commit）；
     PM 之後只補判定行的 commit 不算重新實測。合併本身改到該驗收檔的（qa 經 PR 交驗收檔）不算。
  c) 2026-12-20 起（比部署內容）：最後一輪 qa 實測的部署 hash（main 上驗收檔最新一輪：最後一個「## 重驗」段起、沒有就全文，
     第一個「部署 ommd @ <hash>」）≠ 目前部署 hash（~/.local/state/oh-my-moda/deployed.json 的 hash，或 --deployed），
     且該任務有程式 commit「在目前部署內、不在實測部署內」→ 過期。任務的程式 commit＝main 上該任務的 PR／批次合併
     （`Merge pull request #N from <owner>/<ID>-swe-…`、`Merge branch '<ID>-…'`；對第一親代的改動須含 crates／Cargo.*，
     只補筆記或空合併的不算）＋標題帶 ID 的非 merge crates commit；
     「在部署內」＝是部署 commit 的祖先，或部署的 release 線（main..<部署>）有 `cherry picked from commit <該 commit>`
     （7～40 位前綴、後面可接附註；被 revert 的 pick 不算），或 backport 登記（deployed.json 同目錄 release/backports）有已封存、
     head 在部署內、鍵／分支 commit 標題對應該任務的分支（以 ID 對應只認登記時 main 已含的 commit；deploy_picks.py；2026-12-20 PUMP-deployed-check-backport：
     D-062 backport 58304c259「(cherry picked from commit b95407b98, notes excluded)」舊式只認 40 位緊接右括號）。
     只比 hash 不同不算：新 rc 對已實測過且已含修正的任務不觸發重驗。實測 hash 或部署 hash 解析不到 → 本條不判。
     backlog（工作目錄 oh-my-moda/docs/requirements/backlog.md）狀態為 Done 的任務不判 c)，只看 a)／b)
     （coordinator 2026-12-20 PR #447：Done 項的回歸由回歸測試負責；c) 對 rc.4 乾跑會讓 12 項 Done 重排 qa、可能卡正式版閘門）。
  起因（2026-12-18）：v0.7.0-rc.3 約 26 項標 Redo，例如 SA-073 驗收 FAIL 在 12-16 21:54（「--max-tokens unknown option」），
    PR #228（SA-073-swe-20261527）12-16 23:57 合入，但修正 commit 標題沒帶 ID、或任務 PR 只補筆記（程式已在 main），
    a) 不成立 → 舊 FAIL 仍算有效，規則 6③ 推 PM 標 Redo；部署的 rc.3 其實已有 --max-tokens。
  起因 c)（2026-12-20）：SA-113 修正 PR #396 在 main 合併於 12-19 21:09（72e486c29），qa 12-20 01:38 對 ea688b711（不含修正）實測 FAIL；
    rc.3 以 cherry-pick b4cfeded2 帶入、部署 c5ad76799。b) 比時間（合併早於實測）不成立 → ACC-FRESH，推進器要 PM 標 Redo 重派已修好的任務。

撤回（2026-12-20 ACC-WITHDRAWN，與佔位同屬最先判）：main 上驗收檔最新一輪（acc_latest 範圍）的最後一個判定行是 `ACCEPTANCE WITHDRAWN`
  （PM 依 ACCEPT-procedure-pm.md「## PM 撤回判定」段撤回先前判定，舊判定行保留）→ 過期「PM 撤回判定」，accepted 不成立、規則 6① 排 qa（不推 PM）；
  qa 之後追加的「## 重驗」段成為最新一輪，其 PASS／FAIL 照常生效。`verdict` 子命令（lib-roles.sh acc_verdict）對 WITHDRAWN 印空＝無判定。
  起因：SA-110 PM 在 89a0096ca 撤回 PASS（backlog 改回 Deployed），撤回段沒有判定行 → acc_verdict 仍讀到舊 PASS，規則 6③ 推 PM 標 Done。

佔位（2026-12-20 起，最先判）：main 上驗收檔最新一輪是「## 重驗」段、但沒有 qa 實測結果行（`QA 實測：PASS|FAIL`，
  舊格式 `QA 重驗：PASS|FAIL` 亦可；ACCEPT-procedure-qa.md 步驟 3／5）→ 過期「最新重驗段尚無 qa 實測」，accepted 不成立、規則 6① 排 qa。
  不要求實測表格：SA-172／SA-245 的 12-19 重驗段是條列格式、無表格但有實測結果行，要求表格會誤判。
  起因：e8e51ee65 批次追加「## 重驗（待 qa）」佔位（SA-065 等 24 檔），規則 6② 視為「qa 已實測」，06:44、07:19 兩度推 pm-judge-SA-065。

待判定（pending，lib-roles.sh redo_next、推進器規則 3）：工作目錄的驗收檔最新一輪是「## 重驗」段、且該段起沒有
  `ACCEPTANCE PASS|FAIL` 判定行＝qa 已重驗、待 PM 判定（須有 qa 實測結果行；佔位段不算）（或最後判定是 PASS＝待 PM 把 backlog 改 Done）→ 不派 Redo dev，改推 PM
  （2026-12-20 SA-113：PM 在上一輪寫「釐清完成：不需重派」，qa 追加新重驗段後 acc_latest 只看新段，推進器 04:59 開 swe-20261898 白佔名額）。

用法：
  acc_stale.py --root R [--deployed H] <ID>        exit 0＝過期、1＝未過期或沒有驗收檔；印一行 `ACC-STALE <ID> <原因>`／`ACC-FRESH <ID>`／`ACC-NONE <ID>`
  acc_stale.py --root R [--deployed H] plan <ID…>  乾跑：每個 ID 印一行（同上），最後一行 `ACC-PLAN <過期數>/<總數>`；exit 0
                                                   （推進器規則 6 以此一次查全部 ID；同一程序內相同的 git 查詢只跑一次，MemoCtx）
  acc_stale.py --root R pending <ID…>              每個待 PM 判定的 ID 印一行（只印 ID）；有任一 exit 0，沒有 exit 1
  acc_stale.py verdict [--stamp <deployed.json>] [--root R] < 驗收檔
                                                   推進器規則 6 的 acc_verdict：最新一輪最後一個判定行：印 PASS／FAIL；沒有判定、WITHDRAWN，
                                                   或 PASS 不對應目前部署（主 deployed.json，或 --root 時另加 <stamp 目錄>/lines/v*/deployed.json
                                                   經 deploy_slots.slots 驗證者；任一對應即採用）→ 不印；exit 0
"""
import json
import re
import subprocess
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import backlog  # noqa: E402
import deploy_contains  # noqa: E402
import deploy_picks  # noqa: E402
import deploy_slots  # noqa: E402
import path_log_cache  # noqa: E402
import pr_lib as L  # noqa: E402

ID_RE = re.compile(r"^[A-Za-z]+-[0-9A-Za-z-]+$")
REDO_RE = re.compile(r"(?m)^## 重驗")
VERDICT_RE = re.compile(r"(?m)^\s*ACCEPTANCE (PASS|FAIL|WITHDRAWN)")
QA_RESULT_RE = re.compile(r"(?m)^\s*\**QA (?:實測|重驗)\**\s*[:：]\s*\**(?:PASS|FAIL)")
DEPLOY_RE = re.compile(r"部署\s*`?ommd`?\s*@\s*`?([0-9a-f]{7,40})\b")
STAMP = Path.home() / ".local" / "state" / "oh-my-moda" / "deployed.json"


class MemoCtx(L.Ctx):
    """plan（推進器規則 6 一次查全部 ID）：同一程序內相同的 git 唯讀查詢只跑一次；`show <rev>:<路徑>`／`cat-file -e <rev>:<路徑>`
    改由一支常駐 `git cat-file --batch` 回答（blob 內容與 git show 相同，換行同 text 模式正規化；非 blob 退回原指令）。
    PUMP-perf 2026-12-24：check 每個 ID 都跑兩次 main 全歷史 git log（code_commit_after／task_merge_after／task_commits）
    與逐 commit 的 git show，逐 ID 呼叫一輪 153 項 180～250 秒；結果與逐 ID 呼叫相同（tests/test_acc_stale_plan.py）。"""

    SPEC = re.compile(r"^[^\s:]+:[^\s]+$")

    def __init__(self, root, cache=None):
        super().__init__(root)
        self.memo, self.cat, self.statuses = {}, None, None
        self.paths = path_log_cache.PathLogCache(super().git, cache) if cache else None   # accept_facts.py：驗收檔 git log 增量快取

    def __del__(self):
        """結束常駐的 cat-file（stdin 關閉即自行結束）。"""
        cat, self.cat = getattr(self, "cat", None), False
        if cat:
            try:
                cat.stdin.close()
                cat.wait(timeout=10)
                cat.stdout.close()
            except (OSError, ValueError, subprocess.TimeoutExpired):
                cat.kill()

    def lookup(self, spec):
        """→ (物件型別, 內容)：不存在 → ("missing", None)；常駐程序失敗 → (None, None)（呼叫端退回原指令）。"""
        try:
            if self.cat is None:
                self.cat = subprocess.Popen(["git", "-C", str(self.root), "cat-file", "--batch"], stdin=subprocess.PIPE,
                                            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
            self.cat.stdin.write(spec.encode() + b"\n")
            self.cat.stdin.flush()
            head = self.cat.stdout.readline().decode("utf-8", "replace").split()
            if len(head) == 2 and head[1] == "missing":
                return "missing", None
            if len(head) != 3 or not head[2].isdigit():
                raise ValueError(head)
            data = self.cat.stdout.read(int(head[2]) + 1)[:-1]
        except (OSError, ValueError):
            self.cat = False
            return None, None
        return head[1], data.decode("utf-8", "replace").replace("\r\n", "\n").replace("\r", "\n")

    def fast(self, args):
        """show <rev>:<路徑>（blob）／cat-file -e <rev>:<路徑> → (rc, stdout, stderr)；其他或無法判定 → None。"""
        if self.cat is False or not self.SPEC.match(args[-1]) or args[:-1] not in (("show",), ("cat-file", "-e")):
            return None
        kind, data = self.lookup(args[-1])
        if kind is None:
            return None
        if args[0] == "cat-file":
            return (1, "", "") if kind == "missing" else (0, "", "")
        if kind == "missing":
            return 128, "", ""
        return (0, data, "") if kind == "blob" else None

    def git(self, *args, timeout=120, input=None):
        if input is not None:
            return super().git(*args, timeout=timeout, input=input)
        if args not in self.memo:
            if self.paths and len(args) >= 5 and args[0] == "log" and not args[1].startswith("-") \
                    and args[2].startswith("--format=") and args[3] == "--":
                self.memo[args] = self.paths.log(args[1], args[2][len("--format="):], args[4:])
            else:
                self.memo[args] = self.fast(args) or super().git(*args, timeout=timeout)
        return self.memo[args]


def latest_round(text):
    """同 lib-roles.sh acc_latest：最後一個「## 重驗」起的內容（沒有就全文）。"""
    ms = list(REDO_RE.finditer(text))
    return text[ms[-1].start():] if ms else text


def placeholder(text):
    """最新一輪是「## 重驗」段、但沒有 qa 實測結果行（例「## 重驗（待 qa）」佔位）→ True。"""
    return bool(REDO_RE.search(text)) and not QA_RESULT_RE.search(latest_round(text))


def last_verdict(text):
    """最新一輪（latest_round）最後一個判定行：PASS／FAIL／WITHDRAWN；沒有 → None。"""
    v = VERDICT_RE.findall(latest_round(text))
    return v[-1] if v else None


def verdict(text):
    """同 lib-roles.sh acc_verdict：PASS／FAIL；沒有判定或 PM 已撤回（WITHDRAWN）→ None（待重驗）。"""
    v = last_verdict(text)
    return None if v == "WITHDRAWN" else v


VER_LINE_RE = re.compile(r"^判定版本\s*[:：]\s*(.*)$")
VER_VAL_RE = re.compile(r"^v?(\d+\.\d+\.\d+)(-rc\.\d+)?$")
SEMVER_RE = re.compile(r"^\d+\.\d+\.\d+")
HEX_RE = re.compile(r"(?<![0-9A-Za-z])(?=[0-9a-f]*[a-f])[0-9a-f]{7,40}(?![0-9A-Za-z])")


def verdict_section(text):
    """最新一輪中含最後判定行的段（行首「## 」起、到下一個「## 」前）；沒有判定 → ""。"""
    rnd = latest_round(text)
    ms = list(VERDICT_RE.finditer(rnd))
    if not ms:
        return ""
    end = ms[-1].start()
    i = rnd.rfind("\n## ", 0, end)
    nxt = rnd.find("\n## ", end)
    return rnd[i + 1 if i >= 0 else 0: nxt if nxt >= 0 else len(rnd)]


def verdict_applies(text, dep):
    """PASS 是否對應目前部署（D-125-pump-verdict 2026-12-25；只給推進器規則 6 的 acc_verdict 用）。
    dep＝deployed.json 的 {"hash", "semver"}。判定段＝含最後判定行的 `##` 段：
      有「判定版本：」行（取最後一行，去掉 * 與反引號後比對）→ 新格式：值 `X.Y.Z-rc.N` 或 `vX.Y.Z-rc.N` 須等於部署 semver；
        值 `vX.Y.Z`（或 `X.Y.Z`）須與部署 semver 的 X.Y.Z 相同（版本線）。值無法解析 → False。
      沒有此行 → 舊格式（D-125 既有驗收檔）：段標題列內第一個部署 hash（7～40 位、含 a-f）須與部署 hash 前綴相符。
    其餘（段不存在、部署資料缺、標題無 hash）→ False＝未判定，不得預設有效。"""
    sec = verdict_section(text)
    if not sec:
        return False
    sem, cur = dep.get("semver") or "", dep.get("hash") or ""
    if "-main." in sem:   # main 部署逐次累積（2026-12-25 版本控管停用）：先前部署上的 PASS 仍有效；任務程式改動造成的過期由 a)～c) 判
        return True
    vals = [m.group(1).strip() for ln in sec.splitlines()
            for m in [VER_LINE_RE.match(ln.replace("*", "").replace("`", "").strip())] if m]
    if vals:
        m = VER_VAL_RE.match(vals[-1])
        if not m or not SEMVER_RE.match(sem):
            return False
        base, rc = m.groups()
        return sem == base + rc if rc else sem == base   # 版本線 vX.Y.Z 只對應正式版 X.Y.Z（PR-805 review：rc 不得套用正式版線）
    h = HEX_RE.search(sec.split("\n", 1)[0])
    return bool(h and len(cur) >= 7 and (cur.startswith(h.group(0)) or h.group(0).startswith(cur)))


def pump_verdict(text, deps):
    """推進器規則 6 的 acc_verdict：verdict() 加上 PASS 須對應目前部署（verdict_applies）；不對應 → None（未判定，不推 PM 標 Done）。
    deps：目前部署 {"hash", "semver"}，或其清單（主執行檔＋並行槽，D-125 2026-12-25 槽規則）；任一對應即有效。"""
    v = verdict(text)
    if v != "PASS":
        return v
    ds = [deps] if isinstance(deps, dict) else deps
    return v if any(verdict_applies(text, d) for d in ds) else None


def slot_deps(root, lines_dir):
    """並行槽 <lines_dir>/v*/deployed.json → [{"hash", "semver"}]，驗證同 deploy_contains（deploy_slots.slots）：
    不通過（讀不到、格式錯、tag／hash 不符）的槽略過，不計為相符。沒有 root → []（不判槽，主執行檔規則不變）。"""
    if not root:
        return []
    try:
        return [{"hash": c, "semver": sv} for sv, c, _exe, _d in deploy_slots.slots(L.Ctx(root), lines_dir)]
    except Exception:   # 非物件 JSON（[]、null）等 AttributeError／TypeError 也一律不計（fail closed；PR-805 review）
        return []


def read_stamp(path):
    """部署紀錄 deployed.json → {"hash", "semver"}（讀法同 deploy_contains.load_stamp）；讀不到 → 空值。"""
    try:
        h, sem = deploy_contains.load_stamp(path)
    except Exception:   # 非物件 JSON 等：讀不到 → 空值（不判定，不崩潰）
        h, sem = "", ""
    return {"hash": h, "semver": sem}


def awaiting_verdict(text):
    """最新一輪是有 qa 實測結果的「## 重驗」段、且該段起沒有判定行（待 PM 判定）或最後判定是 PASS（待 PM 改 backlog）→ True。"""
    v = VERDICT_RE.findall(latest_round(text))
    return bool(REDO_RE.search(text)) and not placeholder(text) and (not v or v[-1] == "PASS")


def pending(ctx, i):
    for p in acc_paths(ctx, i):
        f = ctx.root / p
        if f.is_file():
            return awaiting_verdict(f.read_text(encoding="utf-8", errors="replace"))
    return False


def acc_paths(ctx, i):
    return [f"docs/acceptance/{i}.md", f"{ctx.rs}/docs/acceptance/{i}.md"]


def acc_commits(ctx, i):
    """→ [(sha, ct), …]，新到舊；沒有驗收檔 → []。"""
    rc, o, _ = ctx.git("log", "main", "--format=%H %ct", "--", *acc_paths(ctx, i))
    out = []
    for ln in o.splitlines() if rc == 0 else []:
        p = ln.split()
        if len(p) == 2 and p[1].isdigit():
            out.append((p[0], int(p[1])))
    return out


def redo_count(ctx, sha, i):
    for p in acc_paths(ctx, i):
        rc, o, _ = ctx.git("show", f"{sha}:{p}")
        if rc == 0:
            return len(REDO_RE.findall(o))
    return -1   # 該 commit 刪除了驗收檔


def qa_run_time(ctx, i, commits):
    """最後一輪 qa 實測的 commit 時間：「## 重驗」段數達到目前段數的最早 commit（commits 新到舊）。"""
    final = redo_count(ctx, commits[0][0], i)
    t = commits[0][1]
    for sha, ct in commits[1:]:
        if redo_count(ctx, sha, i) != final:
            break
        t = ct
    return t


def code_commit_after(ctx, i, a):
    """a) 標題帶 ID 的非 merge crates commit 比 a 新 → 其時間；否則 0。"""
    rc, o, _ = ctx.git("log", "main", "--no-merges", "--format=%ct %s", "--", f"{ctx.rs}/crates")
    pat = re.compile(r"^(\d+) .*(?<![\w-])" + re.escape(i) + r"(?![\w-])")
    c = next((int(m.group(1)) for m in map(pat.match, o.splitlines() if rc == 0 else []) if m), 0)
    return c if c > a else 0


def task_merge_after(ctx, i, t):
    """b) 該任務 swe 分支的 PR 合併比 t 新、且沒改到驗收檔 → (sha7, ct, PR 號)；否則 None。"""
    rc, o, _ = ctx.git("log", "main", "--merges", "--format=%H %ct %s")
    pat = re.compile(r"^Merge pull request #(\d+) from [^/\s]+/" + re.escape(i) + r"-swe-")
    for ln in o.splitlines() if rc == 0 else []:
        sha, ct, subj = (ln.split(" ", 2) + ["", ""])[:3]
        m = pat.match(subj)
        if not m or not ct.isdigit() or int(ct) <= t:
            continue
        if ctx.git("diff", "--quiet", f"{sha}^1", sha, "--", *acc_paths(ctx, i))[0] == 1:
            continue   # 這個合併本身交了驗收檔（qa 經 PR）→ 不算驗收之後的改動
        return sha[:7], int(ct), m.group(1)
    return None


def commit_of(ctx, ref):
    rc, o, _ = ctx.git("rev-parse", "-q", "--verify", f"{ref}^{{commit}}")
    return o.strip() if rc == 0 and o.strip() else None


def main_text(ctx, i):
    for p in acc_paths(ctx, i):
        rc, o, _ = ctx.git("show", f"main:{p}")
        if rc == 0:
            return o
    return None


def tested_hash(ctx, i):
    """main 上驗收檔最新一輪的實測部署 commit（40 位）；記不到或解析不到 → None。"""
    for p in acc_paths(ctx, i):
        rc, o, _ = ctx.git("show", f"main:{p}")
        if rc == 0:
            m = DEPLOY_RE.search(latest_round(o))
            return commit_of(ctx, m.group(1)) if m else None
    return None


def deployed_hash(ctx, override=None):
    h = override
    if h is None:
        try:
            h = json.loads(STAMP.read_text(encoding="utf-8")).get("hash")
        except (OSError, ValueError, AttributeError):
            return None
    return commit_of(ctx, h) if isinstance(h, str) and h else None


def task_commits(ctx, i):
    """main 上該任務的 PR／批次合併＋標題帶 ID 的非 merge crates commit（40 位，新到舊）。"""
    out = []
    pr = re.compile(r"^Merge pull request #\d+ from [^/\s]+/" + re.escape(i) + r"-swe-|^Merge branch '" + re.escape(i) + r"-")
    rc, o, _ = ctx.git("log", "main", "--merges", "--format=%H %s")
    out += [ln.split(" ", 1)[0] for ln in (o.splitlines() if rc == 0 else []) if pr.match(ln.partition(" ")[2])]
    rc, o, _ = ctx.git("log", "main", "--no-merges", "--format=%H %s", "--", f"{ctx.rs}/crates")
    t = re.compile(r"^[0-9a-f]+ .*(?<![\w-])" + re.escape(i) + r"(?![\w-])")
    out += [ln.split(" ", 1)[0] for ln in (o.splitlines() if rc == 0 else []) if t.match(ln)]
    return out


def deployment(ctx, h):
    """部署 h 的內容查詢（deploy_picks.Deploy：祖先、main..h 的 cherry-pick、已封存且在 h 內的 backport 登記）。"""
    return deploy_picks.Deploy(ctx, h, str(STAMP.parent / "release" / "backports"))


def touches_code(ctx, c):
    """c 對第一親代的改動含 crates／Cargo.*（只補筆記、空合併的任務 PR 不算程式 commit）。"""
    code = [f"{ctx.rs}/crates", f"{ctx.rs}/Cargo.toml", f"{ctx.rs}/Cargo.lock"]
    return ctx.git("diff", "--quiet", f"{c}^1", c, "--", *code)[0] == 1


def task_status(ctx, i):
    if isinstance(ctx, MemoCtx):   # plan：backlog 只讀、只解析一次（backlog.statuses 與逐 ID status 取同一列）
        if ctx.statuses is None:
            try:
                ctx.statuses = backlog.statuses((ctx.root / backlog.PATH).read_text(encoding="utf-8", errors="replace"))
            except OSError:
                ctx.statuses = {}
        return ctx.statuses.get(i)
    try:
        return backlog.status((ctx.root / backlog.PATH).read_text(encoding="utf-8", errors="replace"), i)
    except OSError:
        return None


def deploy_gap(ctx, i, deployed=None):
    """c) → (目前部署 7, 實測部署 7, 程式 commit 7)；不成立或 backlog 為 Done → None。"""
    if task_status(ctx, i) == "Done":
        return None
    t, d = tested_hash(ctx, i), deployed_hash(ctx, deployed)
    if not t or not d or t == d:
        return None
    pd, pt = deployment(ctx, d), deployment(ctx, t)
    for c in task_commits(ctx, i):
        if pd.contains(i, c) and not pt.contains(i, c) and touches_code(ctx, c):
            return d[:9], t[:9], c[:9]
    return None


def check(ctx, i, deployed=None):
    """→ ("none"|"fresh"|"stale", 原因)。deployed：目前部署 hash（None＝讀 deployed.json）。"""
    commits = acc_commits(ctx, i)
    if not commits or not any(ctx.git("cat-file", "-e", f"main:{p}")[0] == 0 for p in acc_paths(ctx, i)):
        return "none", ""
    text = main_text(ctx, i) or ""
    if placeholder(text):
        return "stale", "最新重驗段尚無 qa 實測"
    if last_verdict(text) == "WITHDRAWN":
        return "stale", "PM 撤回判定"
    a = commits[0][1]
    c = code_commit_after(ctx, i, a)
    if c:
        return "stale", f"程式 commit（標題帶 {i}）{c} 比驗收檔最後 commit {a} 新"
    q = qa_run_time(ctx, i, commits)
    m = task_merge_after(ctx, i, q)
    if m:
        return "stale", f"PR #{m[2]}（{i}-swe-… 合併 {m[0]}）{m[1]} 比最後一輪 qa 實測 {q} 新"
    g = deploy_gap(ctx, i, deployed)
    if g:
        return "stale", f"部署 {g[0]} 含 {i} 的程式 commit {g[2]}，最後一輪 qa 實測的部署 {g[1]} 不含"
    return "fresh", ""


def stale(ctx, i):
    return check(ctx, i)[0] == "stale"


def line(i, st, why):
    return {"stale": f"ACC-STALE {i} {why}", "fresh": f"ACC-FRESH {i}", "none": f"ACC-NONE {i}"}[st]


def main(argv):
    if argv[:1] == ["verdict"] and len(argv) % 2 == 1 and set(argv[1::2]) <= {"--stamp", "--root"}:
        opt = dict(zip(argv[1::2], argv[2::2]))
        stamp = opt.get("--stamp", str(STAMP))   # 推進器：lib-roles.sh acc_verdict 傳 $STAMP、$ROOT
        deps = [read_stamp(stamp)] + slot_deps(opt.get("--root"), Path(stamp).parent / "lines")
        v = pump_verdict(sys.stdin.read(), deps)
        if v:
            print(v)
        return 0
    if len(argv) < 3 or argv[0] != "--root":
        print("ACC-ERROR 用法：acc_stale.py --root R [--deployed H] <ID> | plan <ID…> | pending <ID…>；acc_stale.py verdict < 驗收檔")
        return 2
    ctx = (MemoCtx if "plan" in argv[2:5] else L.Ctx)(argv[1])   # plan：git 查詢記憶化（PUMP-perf）
    dep = None
    if argv[2] == "--deployed" and len(argv) >= 5:
        dep, argv = argv[3], argv[:2] + argv[4:]
    if argv[2] == "pending":
        ids = [i for i in argv[3:] if ID_RE.match(i) and pending(ctx, i)]
        for i in ids:
            print(i)
        return 0 if ids else 1
    if argv[2] == "plan":
        ids = [a for a in argv[3:] if ID_RE.match(a)]
        n = 0
        for i in ids:
            st, why = check(ctx, i, dep)
            n += st == "stale"
            print(line(i, st, why))
        print(f"ACC-PLAN {n}/{len(ids)}")
        return 0
    i = argv[2]
    if not ID_RE.match(i):
        print(f"ACC-ERROR 無效的 Task ID：{i}")
        return 2
    st, why = check(ctx, i, dep)
    print(line(i, st, why))
    return 0 if st == "stale" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
