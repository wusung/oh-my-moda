#!/usr/bin/env -S python3 -I
"""驗收檔是否過期（lib-roles.sh acc_stale／accepted、qa_gate.py accepted 共用；推進器規則 6）。

過期＝該任務在驗收之後有新的程式改動，舊的 PASS／FAIL 不能再拿來標 Done／Redo，要 qa 重驗。任一成立即過期：
  a) 舊條件：main 上有非 merge commit 改 oh-my-moda/crates、標題帶該 Task ID（邊界精確），且比驗收檔最後一次 commit 新。
  b) 2026-12-18 起：main 上有該任務 swe 分支的 PR 合併（merge 標題 `Merge pull request #N from <owner>/<ID>-swe-…`，
     `<ID>-swe-` 精確比對：SA-07 不配 SA-073-swe-…、SA-073 不配 SA-0730-swe-…），且比驗收檔最後一輪 qa 實測新。
     「最後一輪 qa 實測」＝驗收檔中「## 重驗」段數達到目前段數的最早 commit（沒有重驗段＝建立驗收檔的 commit）；
     PM 之後只補判定行的 commit 不算重新實測。合併本身改到該驗收檔的（qa 經 PR 交驗收檔）不算。
  起因（2026-12-18）：v0.7.0-rc.3 約 26 項標 Redo，例如 SA-073 驗收 FAIL 在 12-16 21:54（「--max-tokens unknown option」），
    PR #228（SA-073-swe-20261527）12-16 23:57 合入，但修正 commit 標題沒帶 ID、或任務 PR 只補筆記（程式已在 main），
    a) 不成立 → 舊 FAIL 仍算有效，規則 6③ 推 PM 標 Redo；部署的 rc.3 其實已有 --max-tokens。

用法：
  acc_stale.py --root R <ID>          exit 0＝過期、1＝未過期或沒有驗收檔；印一行 `ACC-STALE <ID> <原因>`／`ACC-FRESH <ID>`／`ACC-NONE <ID>`
  acc_stale.py --root R plan <ID…>    乾跑：每個 ID 印一行（同上），最後一行 `ACC-PLAN <過期數>/<總數>`；exit 0
"""
import re
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402

ID_RE = re.compile(r"^[A-Za-z]+-[0-9A-Za-z-]+$")
REDO_RE = re.compile(r"(?m)^## 重驗")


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


def check(ctx, i):
    """→ ("none"|"fresh"|"stale", 原因)。"""
    commits = acc_commits(ctx, i)
    if not commits or not any(ctx.git("cat-file", "-e", f"main:{p}")[0] == 0 for p in acc_paths(ctx, i)):
        return "none", ""
    a = commits[0][1]
    c = code_commit_after(ctx, i, a)
    if c:
        return "stale", f"程式 commit（標題帶 {i}）{c} 比驗收檔最後 commit {a} 新"
    q = qa_run_time(ctx, i, commits)
    m = task_merge_after(ctx, i, q)
    if m:
        return "stale", f"PR #{m[2]}（{i}-swe-… 合併 {m[0]}）{m[1]} 比最後一輪 qa 實測 {q} 新"
    return "fresh", ""


def stale(ctx, i):
    return check(ctx, i)[0] == "stale"


def line(i, st, why):
    return {"stale": f"ACC-STALE {i} {why}", "fresh": f"ACC-FRESH {i}", "none": f"ACC-NONE {i}"}[st]


def main(argv):
    if len(argv) < 3 or argv[0] != "--root":
        print("ACC-ERROR 用法：acc_stale.py --root R <ID> | plan <ID…>")
        return 2
    ctx = L.Ctx(argv[1])
    if argv[2] == "plan":
        ids = [a for a in argv[3:] if ID_RE.match(a)]
        n = 0
        for i in ids:
            st, why = check(ctx, i)
            n += st == "stale"
            print(line(i, st, why))
        print(f"ACC-PLAN {n}/{len(ids)}")
        return 0
    i = argv[2]
    if not ID_RE.match(i):
        print(f"ACC-ERROR 無效的 Task ID：{i}")
        return 2
    st, why = check(ctx, i)
    print(line(i, st, why))
    return 0 if st == "stale" else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
