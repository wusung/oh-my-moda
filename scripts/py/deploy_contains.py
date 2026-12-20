#!/usr/bin/env -S python3 -I
"""派 qa 驗收前的防呆：標 Deployed 的任務，程式是否真的在目前部署的執行檔裡（推進器規則 6①；DEPLOYED-PRECHECK 2026-12-20）。

起因：PR 合入 main 就標 Deployed（例 SA-251 PR #399），qa 依 Deployed 驗收，實測的是不含該任務的執行檔 → 假 FAIL
  （SA-251、SA-209-swe-ommd-edit-failure-defect；SA-101、SA-099 同類）。lifecycle.md §4.2 C.1：rc 部署 PASS 後 lead 才標 Deployed。

判定（部署＝deployed.json 的 hash；--stamp 可指定並行槽）：
  1. 任務在 main 上的合併＝main_merges.py 分類為 `task <ID>` 的合併（ID 精確相等）。
     沒有任務合併 → 退回 main 上標題帶 ID（邊界精確）、改到 oh-my-moda/ 的非 merge commit（舊流程任務）。
  2. 每個合併（或 commit）只改 scripts/、.claude/、docs/、handoff/、tasks/、oh-my-moda/docs/ → 免查（合入即生效，例 D-031）；
     全部免查 → DEPLOY-EXEMPT。
  3. 其餘每一個都要在部署內（全部都在＝最新修正也在）：
     - 部署 hash 是 v<semver> tag 且有合併清單 <state>/release/manifest/<tag>.txt（release.sh 寫，已扣 revert／排除；
       每行「<main 合併> <承載 commit>」）→ 合併在清單第一欄即算在內；
     - 否則：是部署 hash 的祖先，或 merge-base(部署, main)..部署 上有「(cherry picked from commit X)」、
       X＝該合併或該合併帶入的任一 commit（release 線 cherry-pick，例 SA-113 72e486c29 → b4cfeded2）。
  4. 都找不到程式改動（沒有合併也沒有帶 ID 的程式 commit）→ DEPLOY-NOCODE（無法判定，不擋）；
     沒有部署紀錄 → DEPLOY-UNKNOWN（不擋）。

用法：deploy_contains.py --root R [--stamp <deployed.json>] [--state <狀態目錄>] <ID…>
  每個 ID 印一行：
    DEPLOY-IN <ID> <hash> <依據>          exit 0
    DEPLOY-EXEMPT <ID> scripts-only        exit 0
    DEPLOY-NOCODE <ID>                     exit 0
    DEPLOY-UNKNOWN <ID> <原因>             exit 0（含非預期錯誤：不擋 qa）
    DEPLOY-MISSING <ID> 標 Deployed 但不在部署 <hash>（未含 <合併 9 位…>）   任一 MISSING → exit 1
  用法錯誤 exit 2。
"""
import json
import os
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import main_merges  # noqa: E402
import pr_lib as L  # noqa: E402

EXEMPT = ("scripts/", ".claude/", "docs/", "handoff/", "tasks/", "oh-my-moda/docs/")
PICK_RE = re.compile(r"\(cherry picked from commit ([0-9a-f]{7,40})\)")
SEMVER_RC = re.compile(r"^[0-9]+\.[0-9]+\.[0-9]+(-rc\.[0-9]+)?$")


def load_stamp(path):
    try:
        with open(path, encoding="utf-8") as f:
            d = json.load(f)
    except (OSError, ValueError):
        return None, ""
    return (d.get("hash") or None), (d.get("semver") or "")


def rev(ctx, x):
    rc, o, _ = ctx.git("rev-parse", "-q", "--verify", f"{x}^{{commit}}")
    return o.strip() if rc == 0 else None


class Deploy:
    """部署內容：合併清單（有就用）、祖先關係、release 線 cherry-pick 來源。"""

    def __init__(self, ctx, h, semver, state):
        self.ctx, self.h = ctx, h
        self.manifest = None
        if SEMVER_RC.match(semver) and rev(ctx, f"refs/tags/v{semver}") == h:
            p = Path(state) / "release" / "manifest" / f"v{semver}.txt"
            try:
                self.manifest = {ln.split()[0] for ln in p.read_text(encoding="utf-8").splitlines() if ln.strip()}
                self.src = f"合併清單 v{semver}"
            except OSError:
                self.manifest = None
        rc, base, _ = ctx.git("merge-base", h, "main")
        rng = f"{base.strip()}..{h}" if rc == 0 and base.strip() else h
        rc, o, _ = ctx.git("log", "--format=%B", rng, timeout=300)
        self.picked = set(PICK_RE.findall(o)) if rc == 0 else set()

    def has(self, sha, carried):
        """sha＝main 合併或 commit；carried＝它帶入的 commit（cherry-pick 來源比對用）。→ 依據字串或 None。"""
        if self.manifest is not None:
            return self.src if sha in self.manifest else None
        if self.ctx.git("merge-base", "--is-ancestor", sha, self.h)[0] == 0:
            return "祖先"
        for c in [sha, *carried]:
            if any(c.startswith(p) or p.startswith(c) for p in self.picked):
                return f"cherry-pick {c[:9]}"
        return None


def changed(ctx, sha, merge):
    a = (f"{sha}^1", sha) if merge else (f"{sha}^", sha)
    rc, o, _ = ctx.git("diff", "--name-only", "--no-renames", *a)
    return o.split() if rc == 0 else ["?"]


def exempt(files):
    return all(f.startswith(EXEMPT) for f in files)


def task_units(ctx, i, merges):
    """→ [(sha, is_merge, carried)]：任務合併；沒有就退回帶 ID 的程式 commit。"""
    ms = [h for h, c, k in merges if c == "task" and k == i]
    if ms:
        out = []
        for h in ms:
            rc, o, _ = ctx.git("rev-list", "--no-merges", f"{h}^1..{h}")
            out.append((h, True, o.split() if rc == 0 else []))
        return out
    rc, o, _ = ctx.git("log", "main", "--no-merges", "--format=%H %s", "--", f"{ctx.rs}/")
    pat = re.compile(r"(?<![\w-])" + re.escape(i) + r"(?![\w-])")
    return [(ln.split(" ", 1)[0], False, []) for ln in (o.splitlines() if rc == 0 else [])
            if pat.search(ln.partition(" ")[2])]


def check(ctx, i, dep, merges):
    """→ (狀態, 說明)；狀態 in|exempt|nocode|missing。"""
    units = task_units(ctx, i, merges)
    if not units:
        return "nocode", ""
    need = [(s, m, c) for s, m, c in units if not exempt(changed(ctx, s, m))]
    if not need:
        return "exempt", "scripts-only"
    why, miss = [], []
    for s, _m, c in need:
        w = dep.has(s, c)
        (why if w else miss).append(w or s[:9])
    if miss:
        return "missing", f"標 Deployed 但不在部署 {dep.h[:9]}（未含 {' '.join(miss)}）"
    return "in", f"{dep.h[:9]} {'、'.join(dict.fromkeys(why))}"


def main(argv):
    args, ids, opt = {"--stamp": None, "--state": None, "--root": None}, [], None
    for a in argv:
        if opt:
            args[opt], opt = a, None
        elif a in args:
            opt = a
        else:
            ids.append(a)
    if opt or not args["--root"] or not ids:
        print("用法：deploy_contains.py --root R [--stamp <deployed.json>] [--state <dir>] <ID…>", file=sys.stderr)
        return 2
    state = args["--state"] or os.path.join(os.path.expanduser("~"), ".local", "state", "oh-my-moda")
    ctx = L.Ctx(args["--root"])
    h, semver = load_stamp(args["--stamp"] or os.path.join(state, "deployed.json"))
    full = rev(ctx, h) if h else None
    if not full:
        for i in ids:
            print(f"DEPLOY-UNKNOWN {i} {'部署 hash ' + h + ' 不在 repo' if h else '沒有部署紀錄'}")
        return 0
    dep, merges, rc = Deploy(ctx, full, semver, state), main_merges.merges(ctx), 0
    for i in ids:
        st, why = check(ctx, i, dep, merges)
        print(f"DEPLOY-{st.upper()} {i}{' ' + why if why else ''}")
        rc = 1 if st == "missing" else rc
    return rc


def safe_main(argv):
    """非預期錯誤不擋 qa（推進器以 exit 1 判不在部署）：印 DEPLOY-UNKNOWN、exit 0。"""
    try:
        return main(argv)
    except Exception as e:  # noqa: BLE001
        print(f"DEPLOY-UNKNOWN * 錯誤 {type(e).__name__}：{e}")
        return 0


if __name__ == "__main__":
    sys.exit(safe_main(sys.argv[1:]))
