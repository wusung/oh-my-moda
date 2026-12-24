#!/usr/bin/env -S python3 -I
"""push 到 main 的比較基準：最近一個「build-test 的 cargo build 與 cargo test 都實跑且 success」的祖先 commit（scripts/ci-diff-base.sh 呼叫）。

背景（2026-12-24 handoff/CI-main-docs-run-masks-code-coordinator.md）：舊版 push main 用 event.before 當基準。ci.yml 的 concurrency
在 main 上只保留一個 pending run，較舊的 pending 會被取代（cancelled）：程式碼 push（#775 5f3c1569e、#779 c8565b50d）的 run 被
接著的文件 push 取代，文件 run 的 before..HEAD 只有文件 → cargo build／test 略過、job success，main 編譯不過卻一直綠燈。
改為：基準＝HEAD 的祖先（或本身）中，最新一個有「實跑且通過」cargo test 的 main run（event push 或 workflow_dispatch）的 head。
  被取代（cancelled）、只改文件略過、build 或 test 失敗的 run 都不算 → 往更舊找 → 被取代的程式碼 push 一定落在基準..HEAD 內，接手的 run 補跑。
  連續只改文件的 push（前一個程式碼 commit 已測過且通過）→ 基準＝該 commit，差異只有文件，照舊略過。
  test 失敗的 run 不當基準：main 紅了之後的文件 push 仍會重跑（紅燈不會被只改文件的 run 蓋成綠燈）。

用法：ci_tested_base.py [<HEAD commit>]（預設 git rev-parse HEAD；工作目錄＝repo 根目錄）
  環境：CI_REPO 或 GITHUB_REPOSITORY（owner/repo）、CI_WORKFLOW（預設 ci.yml）、CI_JOB（預設 build-test）、
        CI_TESTED_PAGES（預設 3，往回最多幾頁）、CI_TESTED_PER_PAGE（預設 100）、CI_TESTED_MAX_JOBS（預設 30，最多查幾個 run 的 jobs）。
        gh 需要 GH_TOKEN（ci.yml changes job 給 github.token、permissions actions: read）。
輸出：stdout 一行 40 位 hash，或空字串（找不到、gh／git 失敗、沒有 repo 名稱 → 呼叫端全跑：寧可多跑測試）；stderr 一行說明。exit 一律 0。
略過只改文件的 run（省 jobs 查詢）：規則同 ci_baseline.py（較舊的候選 O 是 H 的祖先、O..H 只有文件 → 不查 H，直接看 O）；
  只會讓基準更舊（差異更大、多跑），不會讓該跑的測試被略過。
"""
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))   # -I 不含腳本目錄
import ci_baseline as B  # noqa: E402

EVENTS = ("push", "workflow_dispatch")
REPO_RE = re.compile(r"^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$")


def tested_ok(jobs, job, sb="cargo build", st="cargo test"):
    """build-test 的 cargo build 與 cargo test 步驟都 success（只改文件略過＝skipped、被取消、失敗都不算）。"""
    b = next((j for j in jobs.get("jobs") or [] if j.get("name") == job), {})
    return B.step(b, sb) == "success" and B.step(b, st) == "success"


def find(repo, wf, head, job, pages=3, per_page=100, max_jobs=30, api=B.gh_api, git=None):
    """→ (基準 run 或 None, 說明)。候選＝本 repo、main、event push／workflow_dispatch、completed、head 為 HEAD 祖先或本身；新到舊。"""
    git = git or B.Git()
    runs, nj = {}, 0
    for page in range(1, pages + 1):
        data = api(f"repos/{repo}/actions/workflows/{wf}/runs?branch=main&per_page={per_page}&page={page}")
        raw = data.get("workflow_runs") or []
        for r in raw:
            if ((r.get("head_repository") or {}).get("full_name") == repo and isinstance(r.get("id"), int)
                    and r.get("event") in EVENTS and r.get("status") == "completed" and git.is_ancestor(r.get("head_sha", ""), head)):
                runs[r["id"]] = r
        last = len(raw) < per_page or page == pages
        order = sorted(runs.values(), key=lambda r: (r.get("created_at") or "", r["id"]), reverse=True)
        for i, r in enumerate(order):
            hs = r.get("head_sha", "")
            older = order[i + 1].get("head_sha", "") if i + 1 < len(order) else ""
            if not older and not last:
                break   # 最舊的候選要等下一頁才知道前一個（只影響略過）
            if older and older != hs and git.is_ancestor(older, hs) and B.docs_only(git.changed(older, hs) or []):
                continue
            if r.get("_ok") is None:
                if nj >= max_jobs:
                    return None, f"查了 {nj} 個 run 的 jobs 仍沒有實跑通過的 cargo test"
                nj += 1
                r["_ok"] = tested_ok(api(f"repos/{repo}/actions/runs/{r['id']}/jobs?per_page=100"), job)
            if r["_ok"]:
                return r, f"run {r['id']}（{r.get('event')}）實跑 cargo test 通過"
        if last:
            break
    return None, f"main 往回 {page} 頁的 run 中沒有 HEAD 祖先且實跑 cargo test 通過的 run"


def env_int(name, default):
    v = os.environ.get(name, "")
    return int(v) if v.isdigit() and int(v) > 0 else default


def main(argv):
    repo = os.environ.get("CI_REPO") or os.environ.get("GITHUB_REPOSITORY") or ""
    head = argv[0] if argv else ""
    if not B.HEX40.match(head):
        p = subprocess.run(["git", "rev-parse", "-q", "--verify", f"{head or 'HEAD'}^{{commit}}"], capture_output=True, text=True, check=False)
        head = p.stdout.strip()
    if not REPO_RE.match(repo) or not B.HEX40.match(head):
        print("", flush=True)
        print(f"ci_tested_base：沒有 repo 名稱或 HEAD（repo={repo or '-'}）→ 沒有基準（全跑）", file=sys.stderr)
        return 0
    try:
        r, why = find(repo, os.environ.get("CI_WORKFLOW") or "ci.yml", head, os.environ.get("CI_JOB") or "build-test",
                      pages=env_int("CI_TESTED_PAGES", 3), per_page=env_int("CI_TESTED_PER_PAGE", 100),
                      max_jobs=env_int("CI_TESTED_MAX_JOBS", 30))
    except (RuntimeError, OSError, ValueError, subprocess.TimeoutExpired) as e:
        r, why = None, f"查詢失敗：{e}"
    base = r.get("head_sha", "") if r else ""
    print(base)
    print(f"ci_tested_base：{('基準 ' + base[:12] + '＝' + why) if base else (why + ' → 沒有基準（全跑）')}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
