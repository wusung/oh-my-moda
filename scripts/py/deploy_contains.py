#!/usr/bin/env -S python3 -I
"""派 qa 驗收前的防呆：標 Deployed 的任務，程式是否真的在目前部署的執行檔裡（推進器規則 6①；DEPLOYED-PRECHECK 2026-12-20）。

起因：PR 合入 main 就標 Deployed（例 SA-251 PR #399），qa 依 Deployed 驗收，實測的是不含該任務的執行檔 → 假 FAIL
  （SA-251、SA-209-swe-ommd-edit-failure-defect；SA-101、SA-099 同類）。lifecycle.md §4.2 C.1：rc 部署 PASS 後 lead 才標 Deployed。

判定（部署＝deployed.json 的 hash；--stamp 可指定並行槽）：
  1. 任務在 main 上的合併＝main_merges.py 分類為 `task <ID>` 的合併（ID 精確相等）。
     已在 main 上被還原（`This reverts commit <sha>`）且沒有被還原回來者不列入（DEPLOY-CONTAINS-reverted-merge 2026-12-24：
     D-093 7beca136c 被 d39669712 還原、92e6cd070 重做）；還原又被還原（恢復）者列入；全部被還原、沒有重做者仍全列（→ 不在部署內即 MISSING）。
     沒有任務合併 → 退回 main 上標題帶 ID（邊界精確）、改到 oh-my-moda/ 的非 merge commit（舊流程任務）；
     標題開頭是別的任務 ID（task_ids.py 抽取，例「D-105: …確保 D-017…」）不算本任務（DEPLOY-CONTAINS-title-mismatch 2026-12-22）。
  2. 每個合併（或 commit）只改 scripts/、.claude/、docs/、handoff/、tasks/、oh-my-moda/docs/、oh-my-moda/tests/acceptance/ → 免查
     （合入即生效，例 D-031；qa 驗收腳本不進執行檔，例 D-017 5d8054802）；
     全部免查 → DEPLOY-EXEMPT。
  3. 其餘每一個都要在部署內（全部都在＝最新修正也在；判定共用 deploy_picks.py）：
     - 部署 hash 是 v<semver> tag 且有合併清單 <state>/release/manifest/<tag>.txt（release.sh 寫，已扣 revert／排除；
       每行「<main 合併> <承載 commit>」）→ 合併在清單第一欄即算在內（有清單時不採「祖先」，清單沒有＝已 revert／排除）；
     - 沒有清單：是部署 hash 的祖先；
     - 退回的標題帶 ID commit（沒有任務合併）：不論有無清單都採「祖先」（清單只記合併，永遠不會有這些 commit），
       但部署 hash 的歷史中有 `This reverts commit <該 commit>` 或標題 `Revert "<該 commit 標題>"` 者不算
       （DEPLOYED-PRECHECK-side-slot 2026-12-23：SA-153 ba965fcf9／3128a4394 是 v0.9.0-rc.5、v0.10.0-rc.1 的祖先卻報 MISSING）；
     - 都可（清單沒有時仍查，2026-12-20 PUMP-deployed-check-backport）：main..部署 上有「cherry picked from commit X」
       （7～40 位，後面可接附註，例「(cherry picked from commit b95407b98, notes excluded)」；被 revert 的 pick 不算）、
       X＝該合併或該合併帶入的任一 commit（release 線 cherry-pick，例 SA-113 72e486c29 → b4cfeded2），或＝它們自己的 pick 來源
       （同源 pick，例 D-164 4dc48710c／94675562c 都 pick 3057141f9）；只改 oh-my-moda/tests/acceptance/ 的 commit 同第 2 條免查
       （DEPLOYED-PRECHECK-acceptance-script 2026-12-23）；
       或 backport 登記檔 <state>/release/backports 有已封存、head 在部署內的分支，鍵（sha12）＝該 commit、分支 commit
       cherry-pick 該 commit（或反向：該 commit pick 分支 commit），或鍵＝ID／分支自己的 commit 標題帶 ID（例 D-062-backport-v0.8.0
       58304c259 帶 OMMD-UTF8-ERROR）——以 ID 對應只認登記時 main 已含的 commit，之後才合入 main 的同 ID 修正仍須在部署內
       （PR #511 review）；分支 commit 被 revert（sha 或 Revert "<標題>"）者不算。細節見 deploy_picks.py。
  4. 都找不到程式改動（沒有合併也沒有帶 ID 的程式 commit）→ 有鍵＝ID 的已部署 backport（先修本線）→ DEPLOY-IN，
     否則 DEPLOY-NOCODE（無法判定，不擋）；沒有部署紀錄 → DEPLOY-UNKNOWN（不擋）。

  5. --any-slot（推進器規則 6、lib-roles.sh is_deployed；DEPLOYED-PRECHECK-side-slot 2026-12-23）：主執行檔（--stamp）結果是
     MISSING／NOCODE／UNKNOWN 時，再依序查各並行槽 <lines>/v<X.Y.Z>/deployed.json（驗證與執行檔路徑見 deploy_slots.py），
     任一槽 DEPLOY-IN → 該 ID 算「只在並行槽」（例 SA-100 在 v0.8.0-rc.16 槽、SA-064 在 v0.9.0-rc.8 槽）；
     含該任務的槽中有一槽已有未結案 qa 單（deploy_slots.open_qa：內容含 ID 與 `lines/v<X.Y.Z>/`）→ SLOT-QA，否則取最新版號的槽。

用法：deploy_contains.py --root R [--stamp <deployed.json>] [--state <狀態目錄>] [--reg <backport 登記檔>]
                         [--any-slot [--lines <並行槽目錄>] [--handoff <交接單目錄>]] [--strict] <ID…>
  每個 ID 印一行：
    DEPLOY-IN <ID> <hash> <依據>          exit 0
    DEPLOY-EXEMPT <ID> scripts-only        exit 0
    DEPLOY-NOCODE <ID>                     exit 0
    DEPLOY-UNKNOWN <ID> <原因>             exit 0（含非預期錯誤：不擋 qa）
    DEPLOY-MISSING <ID> 標 Deployed 但不在部署 <hash>（未含 <合併 9 位…>）   任一 MISSING → exit 1
  --any-slot 另有（主執行檔不含、某並行槽含）：
    DEPLOY-SLOT <ID> 只部署在並行槽 v<semver>（執行檔 <絕對路徑>；<hash> <依據>），主執行檔 <主部署說明>     exit 3
    DEPLOY-SLOT-QA <ID> 只部署在並行槽 v<semver>（執行檔 <絕對路徑>），已有未結案 qa 單 <路徑>                 exit 4
    （exit 取最嚴重者：MISSING 1 ＞ SLOT 3 ＞ SLOT-QA 4 ＞ 0。推進器：3 → 不派 qa、推 PM 開寫明該槽執行檔的 qa 單；
      4 → 不派、不推；--lines 預設 <state>/lines，--handoff 預設 <root>/handoff）
  --strict（lib-roles.sh is_deployed 用）：只有每個 ID 都是 DEPLOY-IN（--any-slot 時含 SLOT／SLOT-QA）才 exit 0，
    其餘（含 EXEMPT／NOCODE／UNKNOWN）exit 1。
  用法錯誤 exit 2。
"""
import json
import os
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import deploy_picks  # noqa: E402
import deploy_slots  # noqa: E402
import main_merges  # noqa: E402
import pr_lib as L  # noqa: E402
import task_ids  # noqa: E402

EXEMPT = ("scripts/", ".claude/", "docs/", "handoff/", "tasks/", "oh-my-moda/docs/", "oh-my-moda/tests/acceptance/")
SEMVER_RC = re.compile(r"^[0-9]+\.[0-9]+\.[0-9]+(-rc\.[0-9]+)?$")


def load_stamp(path):
    try:
        with open(path, encoding="utf-8") as f:
            d = json.load(f)
    except (OSError, ValueError):
        return None, ""
    return (d.get("hash") or None), (d.get("semver") or "")


class MemoCtx(L.Ctx):
    """同一程序內相同的 git 唯讀查詢只跑一次（PUMP-perf 2026-12-24：pump.sh 規則 6 以一個程序判定全部 ID；
    每個 ID 都重跑 main 全歷史的 git log（task_units 退回帶 ID 的 commit）與 merge 的 diff，逐 ID 約 1 秒）。
    repo 在一次執行中不變，結果與逐次呼叫相同（tests/test_deploy_contains_batch.py）。"""

    def __init__(self, root):
        super().__init__(root)
        self.memo = {}

    def git(self, *args, timeout=120, input=None):
        if input is not None:
            return super().git(*args, timeout=timeout, input=input)
        if args not in self.memo:
            self.memo[args] = super().git(*args, timeout=timeout)
        return self.memo[args]


def rev(ctx, x):
    rc, o, _ = ctx.git("rev-parse", "-q", "--verify", f"{x}^{{commit}}")
    return o.strip() if rc == 0 else None


class Deploy(deploy_picks.Deploy):
    """部署內容：合併清單（有就用）、祖先關係、release 線 cherry-pick 來源、backport 登記。"""

    def __init__(self, ctx, h, semver, state, reg):
        super().__init__(ctx, h, reg)
        self.manifest = None
        if SEMVER_RC.match(semver) and rev(ctx, f"refs/tags/v{semver}") == h:
            p = Path(state) / "release" / "manifest" / f"v{semver}.txt"
            try:
                self.manifest = {ln.split()[0] for ln in p.read_text(encoding="utf-8").splitlines() if ln.strip()}
                self.src = f"合併清單 v{semver}"
            except OSError:
                self.manifest = None

    def has(self, i, sha, carried, merge=True):
        """sha＝main 合併或 commit（merge=False：標題帶 ID 的 commit）；carried＝它帶入的 commit。→ 依據字串或 None。"""
        if self.manifest is not None and sha in self.manifest:
            return self.src
        if not merge:   # 清單只記合併：標題帶 ID 的 commit 一律採祖先，扣掉本線 revert（SA-153）
            return self.contains(i, sha, carried, ancestor=not self.reverted(sha))
        return self.contains(i, sha, carried, ancestor=self.manifest is None)

    def reverted(self, sha):
        """部署 hash 的歷史中有 revert sha 的 commit（`This reverts commit <sha 前 7 位…>` 或 `Revert "<標題>"`）。"""
        rc, t, _ = self.ctx.git("log", "-1", "--format=%s", sha)
        greps = ["--grep", f"This reverts commit {sha[:7]}"] + (["--grep", f'Revert "{t.strip()}"'] if rc == 0 and t.strip() else [])
        rc, o, _ = self.ctx.git("log", "-1", "--format=%H", "-F", *greps, self.h, timeout=300)
        return rc == 0 and bool(o.strip())


def changed(ctx, sha, merge):
    a = (f"{sha}^1", sha) if merge else (f"{sha}^", sha)
    rc, o, _ = ctx.git("diff", "--name-only", "--no-renames", *a)
    return o.split() if rc == 0 else ["?"]


def exempt(files):
    return all(f.startswith(EXEMPT) for f in files)


REVERT_FULL = re.compile(r"This reverts commit ([0-9a-f]{40})(?![0-9a-f])")


def reverters(ctx):
    """main 上的 revert：被還原的完整 sha → [還原 commit sha…]（訊息 `This reverts commit <40 位>`，git revert 產生）。"""
    rc, o, _ = ctx.git("log", "main", "-E", "--grep=This reverts commit [0-9a-f]{40}", "--format=%H%x00%B%x01", timeout=300)
    out = {}
    for rec in (o.split("\x01") if rc == 0 else []):
        h, _, body = rec.partition("\x00")
        for t in REVERT_FULL.findall(body):
            out.setdefault(t, []).append(h.strip())
    return out


def in_effect(h, rv):
    """h 在 main 上是否仍生效：沒有還原它的 commit，或還原它的 commit 本身已被還原（還原的還原＝恢復）→ 生效。"""
    return not any(in_effect(r, rv) for r in rv.get(h, ()))


def task_units(ctx, i, merges):
    """→ [(sha, is_merge, carried)]：任務合併（只取 main 上仍生效者）；沒有就退回帶 ID 的程式 commit。"""
    ms = [h for h, c, k in merges if c == "task" and k == i]
    if ms:
        rv = reverters(ctx)
        live = [h for h in ms if in_effect(h, rv)] or ms   # 全部被還原且沒重做 → 仍全列要求
        out = []
        for h in live:
            rc, o, _ = ctx.git("rev-list", "--no-merges", f"{h}^1..{h}")
            out.append((h, True, o.split() if rc == 0 else []))
        return out
    rc, o, _ = ctx.git("log", "main", "--no-merges", "--format=%H %s", "--", f"{ctx.rs}/")
    pat = re.compile(r"(?<![\w-])" + re.escape(i) + r"(?![\w-])")
    lead = re.compile(task_ids.pattern(backlog_ids(ctx)))
    return [(ln.split(" ", 1)[0], False, []) for ln in (o.splitlines() if rc == 0 else [])
            if pat.search(t := ln.partition(" ")[2]) and (pat.match(t) or not lead.match(t))]


def backlog_ids(ctx):
    """backlog 第一欄的 ID（task_ids.py；找不到 backlog → 空集合，只認舊格式）。"""
    for p in (ctx.root / ctx.rs / "docs" / "requirements" / "backlog.md", ctx.root / "docs" / "requirements" / "backlog.md"):
        if p.is_file():
            return task_ids.backlog_ids(str(p))
    return set()


def check(ctx, i, dep, merges):
    """→ (狀態, 說明)；狀態 in|exempt|nocode|missing。"""
    units = task_units(ctx, i, merges)
    if not units:
        br = dep.backport(i, [], by_key_only=True)
        return ("in", f"{dep.h[:9]} backport {br}") if br else ("nocode", "")
    need = [(s, m, c) for s, m, c in units if not exempt(changed(ctx, s, m))]
    if not need:
        return "exempt", "scripts-only"
    why, miss = [], []
    for s, m, c in need:
        w = dep.has(i, s, c, m)
        (why if w else miss).append(w or s[:9])
    if miss:
        return "missing", f"標 Deployed 但不在部署 {dep.h[:9]}（未含 {' '.join(miss)}）"
    return "in", f"{dep.h[:9]} {'、'.join(dict.fromkeys(why))}"


def parse(argv):
    """→ (選項 dict, ID 清單, 旗標 set) 或 None（用法錯誤）。"""
    args, ids, opt = {"--stamp": None, "--state": None, "--root": None, "--reg": None, "--lines": None, "--handoff": None}, [], None
    flags = {a for a in argv if a in ("--strict", "--any-slot")}
    for a in (a for a in argv if a not in flags):
        if opt:
            args[opt], opt = a, None
        elif a in args:
            opt = a
        else:
            ids.append(a)
    return None if opt or not args["--root"] or not ids else (args, ids, flags)


def deploy_of(ctx, stamp, state, reg):
    """部署紀錄 → (Deploy 或 None, 無法判定的原因)。"""
    h, semver = load_stamp(stamp)
    full = rev(ctx, h) if h else None
    if not full:
        return None, ("部署 hash " + h + " 不在 repo") if h else "沒有部署紀錄"
    return Deploy(ctx, full, semver, state, reg), ""


def on_slot(ctx, i, slots, merges, handoff):
    """→ (semver, 執行檔, 說明, 未結案 qa 單或 None) 或 None：含任務 i 的並行槽中，先取已有未結案 qa 單者，否則最新版號者。"""
    hits = [(sv, exe, d, why) for sv, _h, exe, d, dep in slots for st, why in [check(ctx, i, dep, merges)] if st == "in"]
    for sv, exe, d, why in hits:
        qa = deploy_slots.open_qa(handoff, i, d)
        if qa:
            return sv, exe, why, qa
    return (*hits[0][:2], hits[0][3], None) if hits else None


def main(argv):
    p = parse(argv)
    if not p:
        print("用法：deploy_contains.py --root R [--stamp <deployed.json>] [--state <dir>] [--reg <登記檔>] "
              "[--any-slot [--lines <dir>] [--handoff <dir>]] [--strict] <ID…>", file=sys.stderr)
        return 2
    args, ids, flags = p
    strict = "--strict" in flags
    state = args["--state"] or os.path.join(os.path.expanduser("~"), ".local", "state", "oh-my-moda")
    ctx = MemoCtx(args["--root"])
    reg = args["--reg"] or os.path.join(state, "release", "backports")
    dep, unk = deploy_of(ctx, args["--stamp"] or os.path.join(state, "deployed.json"), state, reg)
    if not dep and "--any-slot" not in flags:
        for i in ids:
            print(f"DEPLOY-UNKNOWN {i} {unk}")
        return 1 if strict else 0
    merges, slots, codes = main_merges.merges(ctx), None, []
    for i in ids:
        st, why = check(ctx, i, dep, merges) if dep else ("unknown", unk)
        hit = None
        if "--any-slot" in flags and st in ("missing", "nocode", "unknown"):
            if slots is None:
                slots = [(sv, h, exe, d, Deploy(ctx, h, sv, state, reg))
                         for sv, h, exe, d in deploy_slots.slots(ctx, args["--lines"] or os.path.join(state, "lines"))]
            hit = on_slot(ctx, i, slots, merges, args["--handoff"] or str(ctx.handoff))
        if hit:
            sv, exe, sw, qa = hit
            main_why = why or f"無法判定（{st}）"
            st = "slot-qa" if qa else "slot"
            why = (f"只部署在並行槽 v{sv}（執行檔 {exe}），已有未結案 qa 單 {qa}" if qa else
                   f"只部署在並行槽 v{sv}（執行檔 {exe}；{sw}），主執行檔：{main_why}")
        print(f"DEPLOY-{st.upper()} {i}{' ' + why if why else ''}")
        codes.append(st)
    if strict:
        return 0 if all(c in ("in", "slot", "slot-qa") for c in codes) else 1
    return next((rc for c, rc in (("missing", 1), ("slot", 3), ("slot-qa", 4)) if c in codes), 0)


def safe_main(argv):
    """非預期錯誤不擋 qa（推進器以 exit 1 判不在部署）：印 DEPLOY-UNKNOWN、exit 0（--strict：exit 1）。"""
    try:
        return main(argv)
    except Exception as e:  # noqa: BLE001
        print(f"DEPLOY-UNKNOWN * 錯誤 {type(e).__name__}：{e}")
        return 1 if "--strict" in argv else 0


if __name__ == "__main__":
    sys.exit(safe_main(sys.argv[1:]))
