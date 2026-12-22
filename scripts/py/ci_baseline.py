#!/usr/bin/env -S python3 -I
"""ci-result.sh --baseline 的基準 run 搜尋（只用標準庫；只讀：gh api GET、git merge-base／diff）。

背景（2026-12-23，PR #616／#602）：舊版只看 main 最近 100 個 push run。main 常有大量只改文件（handoff／docs）的 push
（build／test 以 if: 略過），merge-base 稍舊的 PR 在 100 個 run 內找不到「merge-base 祖先且有 build／test 結果」的 run
→ 每輪 CI ERROR「無基準」，pr-land.sh --scan 當暫時性錯誤重試，永遠合不進去。

用法：ci_baseline.py <owner/repo> <workflow 檔名> <基準 commit 40 位> <job 名> <build 步驟名> <test 步驟名>
  環境：CI_BASE_PAGES（預設 10，往回最多幾頁）、CI_BASE_PER_PAGE（預設 100，每頁幾個 run；測試用）
輸出（stdout，exit 0）：{"workflow_runs":[<決定性的 run>]}（找不到 → 空陣列），另有 scanned／pages 資訊欄位。
  決定性的 run＝依新到舊、本 repo、head_sha 是基準 commit 祖先（或本身）的 main push run 中：
    - 第一個 status≠completed 的 → 回它（ci-result.sh 等它跑完，與舊版相同：不越過未完成的 run 往更舊退）；
    - 第一個 build 步驟 success 且 test 步驟 success／failure 的 → 回它（ci-result.sh 以 run_state 再驗一次）。
  其餘（cancelled、build 失敗、只改文件）往更舊找，與舊版 bash 迴圈相同；差別只在範圍（分頁）與下面的略過。
  gh 或 JSON 失敗 → stderr 一行原因，exit 1（ci-result.sh 當查詢失敗、下一輪重試）。
略過只改文件的 run（省 jobs 查詢，不改語意）：run 的 head H 與下一個較舊的 main push run 的 head O，
  O 是 H 的祖先、git diff O H 非空且只有文件路徑（規則同 scripts/ci-changes.sh docs_only：handoff/、docs/、tasks/、*.md，
  oh-my-moda/crates/ 內的 .md 不算）→ H 與 O 的程式碼相同，H 的 run 不會比 O 的 run 多出測試資訊，不查 jobs、直接往更舊。
  （即使 H 的 push 實際的 before 不是 O：O..H 只有文件，H 與 O 的程式碼仍相同，以 O 一側的 run 當基準照樣成立。）
語意保證：回傳的 run 一定是基準 commit 的祖先（或本身），no-regress 不會拿 PR 沒有的 main commit 比對。
"""
import json
import os
import re
import subprocess
import sys

GH_TIMEOUT = 60
HEX40 = re.compile(r"^[0-9a-f]{40}$")
DOCS = re.compile(r"^(handoff|docs|tasks)/|\.md$")


def docs_only(paths):
    """ci-changes.sh docs_only 的同一規則；空清單 → False（ci-changes 對空差異全跑）。"""
    return bool(paths) and all(DOCS.search(p) and not p.startswith("oh-my-moda/crates/") for p in paths)


def gh_api(path):
    p = subprocess.run(["gh", "api", path], capture_output=True, text=True, errors="replace", timeout=GH_TIMEOUT, check=False)
    if p.returncode:
        raise RuntimeError(f"gh api {path.split('?')[0]} 失敗（exit {p.returncode}）")
    try:
        return json.loads(p.stdout)
    except ValueError as e:
        raise RuntimeError(f"gh api {path.split('?')[0]} 回傳不是 JSON") from e


class Git:
    def __init__(self, cwd=None):
        self.cwd, self.anc, self.diffs = cwd, {}, {}

    def _run(self, *args):
        return subprocess.run(["git", *args], cwd=self.cwd, capture_output=True, text=True, errors="replace", timeout=60, check=False)

    def is_ancestor(self, a, b):
        if not (HEX40.match(a or "") and HEX40.match(b or "")):
            return False
        if (a, b) not in self.anc:
            self.anc[(a, b)] = self._run("merge-base", "--is-ancestor", a, b).returncode == 0
        return self.anc[(a, b)]

    def changed(self, a, b):
        """a..b 的變動路徑；失敗 → None（不略過）。"""
        if (a, b) not in self.diffs:
            p = self._run("diff", "--no-renames", "--name-only", "-z", a, b)
            self.diffs[(a, b)] = [x for x in p.stdout.split("\0") if x] if p.returncode == 0 else None
        return self.diffs[(a, b)]


def step(job, name):
    s = next((x for x in job.get("steps") or [] if x.get("name") == name), {})
    return s.get("conclusion") or s.get("status") or ""


def has_results(jobs, job, sb, st):
    """run_state 的 build／test 判定：build success 且 test success／failure（ci-result.sh 基準迴圈的條件）。"""
    b = next((j for j in jobs.get("jobs") or [] if j.get("name") == job), {})
    return step(b, sb) == "success" and step(b, st) in ("success", "failure")


def search(repo, wf, base, job, sb, st, pages=10, per_page=100, api=gh_api, git=None):
    """→ (決定性的 run 或 None, 看過的 run 數, 讀了幾頁)。"""
    git = git or Git()
    runs, checked, page = {}, {}, 0
    for page in range(1, pages + 1):
        data = api(f"repos/{repo}/actions/workflows/{wf}/runs?branch=main&event=push&per_page={per_page}&page={page}")
        raw = data.get("workflow_runs") or []
        for r in raw:
            if (r.get("head_repository") or {}).get("full_name") == repo and isinstance(r.get("id"), int):
                runs[r["id"]] = r
        last = len(raw) < per_page or page == pages
        order = sorted(runs.values(), key=lambda r: (r.get("created_at") or "", r["id"]), reverse=True)
        for i, r in enumerate(order):
            older = order[i + 1].get("head_sha", "") if i + 1 < len(order) else ""
            if not older and not last:
                break   # 最舊的一個要等下一頁才知道它的前一個 run（只影響略過，不影響正確性）
            hs = r.get("head_sha", "")
            if not git.is_ancestor(hs, base):
                continue
            if r.get("status") != "completed":
                return r, len(runs), page
            if older and git.is_ancestor(older, hs) and docs_only(git.changed(older, hs) or []):
                continue
            if r["id"] not in checked:
                checked[r["id"]] = has_results(api(f"repos/{repo}/actions/runs/{r['id']}/jobs?per_page=100"), job, sb, st)
            if checked[r["id"]]:
                return r, len(runs), page
        if last:
            break
    return None, len(runs), page


def env_int(name, default):
    v = os.environ.get(name, "")
    return int(v) if v.isdigit() and int(v) > 0 else default


def main(argv):
    if len(argv) != 6 or not HEX40.match(argv[2]):
        print("用法：ci_baseline.py <owner/repo> <workflow> <基準 commit 40 位> <job> <build 步驟> <test 步驟>", file=sys.stderr)
        return 2
    try:
        r, n, p = search(*argv, pages=env_int("CI_BASE_PAGES", 10), per_page=env_int("CI_BASE_PER_PAGE", 100))
    except (RuntimeError, OSError, subprocess.TimeoutExpired) as e:
        print(f"基準查詢失敗：{e}", file=sys.stderr)
        return 1
    print(json.dumps({"workflow_runs": [r] if r else [], "scanned": n, "pages": p}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
