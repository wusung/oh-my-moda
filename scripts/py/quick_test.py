#!/usr/bin/env -S python3 -I
"""開 PR 前的快速檢查（使用者 2026-12-28「應該用 github action 處理」「本機名額有空就用本機」）：
  check：本機編譯名額有空 → 在本 worktree 跑 cargo check -p <crate> --tests（含未 commit 的改動）；名額已滿 → 改用 GitHub，不排隊。
  test：一律在 GitHub 代管 runner 跑 .github/workflows/quick-test.yml。--github：check 也直接用 GitHub。

swe 在任務 worktree 內執行（只操作目前 worktree 的分支；用 GitHub 時改動須先 commit）：
  python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check <crate>
  python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] [<測試名過濾>]
結果只供開發參考；合併判定仍以 PR 的 CI 為準。
推的是暫存分支 pr/quick-<分支小寫>（不開 PR、不觸發 review／CI），結束後刪除；分支已有 OPEN PR 也能用。
執行時間可能超過 Bash 工具預設的 2 分鐘：用 run_in_background 或 timeout 600000。
環境：QUICK_WAIT（等結果的秒數上限，預設 1800）、QUICK_POLL（讀取結果的間隔秒數，預設 40）。
所有執行中的 quick_test 共用 ~/.local/state/oh-my-moda/quick-runs.json，合計每 30 秒最多查一次 GitHub。
GitHub 限流時等到重置後再查；重置時間超過 QUICK_WAIT → QUICK LIMIT（exit 75，不是程式失敗）。
最後一行：QUICK PASS <url> | QUICK PASS local <commit>[＋未 commit 改動] | QUICK FAIL <原因、url 或 local …>（exit 0／1）｜QUICK LIMIT <原因>（exit 75）
"""
import argparse
import fcntl
import json
import os
import re
import secrets
import sys
import time
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import pr_lib as L  # noqa: E402

WF = "quick-test.yml"
PKG_RE = re.compile(r"^oh-my-moda-[a-z0-9-]+$")
FILTER_RE = re.compile(r"^[A-Za-z0-9_:]*$")
KEEP_RE = re.compile(r"error(\[E\d+\])?:|^\s*-->|panicked|FAILED|failures:|test result:|assertion|left:|right:|warning: unused|::error|TOOLCHAIN FAIL")


class Fail(Exception):
    pass


class Limited(Exception):
    """GitHub API 限流，且等不到重置。"""


LIMIT_RE = re.compile(r"rate limit", re.I)


SHARE_TTL = 30   # 全部等待中的 quick_test 合計最多每 30 秒查一次清單
NO_SLOT = 75   # cargo-limit.sh CARGO_LIMIT_NOWAIT：名額已滿


def current(cwd):
    """→ (分支, head, 有無未 commit 改動)；不是任務分支 → Fail。"""
    rc, o, _ = L.run(["git", "-C", cwd, "branch", "--show-current"], timeout=30)
    branch = o.strip() if rc == 0 else ""
    if not L.is_task_branch(branch):
        raise Fail(f"目前分支 {L.safe_text(branch, 100) or '（空）'} 不是任務分支（請在任務 worktree 內執行）")
    rc, o, _ = L.run(["git", "-C", cwd, "status", "--porcelain", "-uno"], timeout=60)
    if rc:
        raise Fail("git status 失敗")
    dirty = bool(o.strip())
    rc, o, _ = L.run(["git", "-C", cwd, "rev-parse", "HEAD"], timeout=30)
    if rc:
        raise Fail("讀不到 HEAD")
    return branch, o.strip(), dirty


def local_check(ctx, a, cwd, sha, dirty):
    """本機名額有空 → 在本 worktree 檢查編譯，回傳說明；名額已滿 → None。"""
    rc, top, _ = L.run(["git", "-C", cwd, "rev-parse", "--show-toplevel"], timeout=30)
    if rc:
        raise Fail("讀不到 worktree 根目錄")
    rc, o, e = L.run(["bash", str(ctx.root / "scripts" / "cargo-limit.sh"), "check", "-p", a.package, "--tests"], timeout=1800,
                     cwd=os.path.join(top.strip(), "oh-my-moda"), env={"CARGO_LIMIT_NOWAIT": "1", "CARGO_TERM_COLOR": "never"})
    if rc == NO_SLOT:
        return None
    rows = [x[:300] for x in (o + "\n" + e).splitlines() if (x.strip().startswith("Finished") if rc == 0 else KEEP_RE.search(x))]
    print("\n".join(rows[-60:]))
    what = f"local {sha[:9]}{'＋未 commit 改動' if dirty else ''}"
    if rc:
        raise Fail(f"{what}（exit {rc}）{'' if rows else L.safe_text(e, 200)}")
    return what


def temp_ref(branch):
    return "pr/quick-" + re.sub(r"[^a-z0-9._-]", "-", branch.lower())[:50]


def push(ctx, branch, sha):
    """推暫存分支 → 分支名。"""
    tmp = temp_ref(branch)
    rc, _, e = L.run(["git", "-C", str(ctx.root), "update-ref", f"refs/heads/{tmp}", sha], timeout=30)
    if rc:
        raise Fail(f"建立暫存分支失敗：{L.safe_text(e, 200)}")
    rc, o, e = L.run(["bash", str(ctx.root / "scripts" / "push-remote.sh"), "--branch", tmp, "--quiet"], timeout=900,
                     env={"OMMD_PR_PUSH": "1"})
    line = L.last_line(o or e)
    if rc or not line.startswith("PUSH OK"):
        raise Fail(f"推分支失敗：{line}")
    return tmp


def cleanup(ctx, tmp, sha):
    """刪暫存分支（遠端、本機）；只刪仍指向本次 commit 的，失敗不影響結果。"""
    if not tmp.startswith("pr/quick-"):
        return
    if L.remote_head(ctx, tmp) == sha:
        L.run(["gh", "api", "-X", "DELETE", f"repos/{{owner}}/{{repo}}/git/refs/heads/{tmp}"], timeout=60, cwd=str(ctx.root))
    L.run(["git", "-C", str(ctx.root), "update-ref", "-d", f"refs/heads/{tmp}", sha], timeout=30)


def api(ctx, path):
    """gh api -i → (JSON 或 None, 限流重置 epoch 或 None)。Actions 的額度不出現在 `gh api rate_limit`，只能讀回應標頭。"""
    # path 內的 {owner}／{repo} 由 gh api 依 cwd 的 repo 代換（`gh api --help` 的 Placeholder values），不是漏掉的 f-string 變數。
    _, o, e = L.run(["gh", "api", "-i", path], timeout=60, cwd=str(ctx.root))
    head, _, body = o.replace("\r\n", "\n").partition("\n\n")
    status = (head.split() + ["", ""])[1]
    if status in ("403", "429") and LIMIT_RE.search(body + e):
        h = {k.strip().lower(): v.strip() for k, _, v in (x.partition(":") for x in head.splitlines()[1:])}
        if h.get("retry-after", "").isdigit():
            return None, time.time() + int(h["retry-after"])
        reset = h.get("x-ratelimit-reset", "")
        # 次級限流時主額度未用完、reset 不代表解除時間 → 固定退 60 秒
        return None, int(reset) if h.get("x-ratelimit-remaining") == "0" and reset.isdigit() else time.time() + 60
    if status != "200":
        return None, None
    try:
        return json.loads(body), None
    except ValueError:
        return None, None


def back_off(reset, end):
    """限流：等到重置；超過期限 → Limited。"""
    wait_s = max(reset - time.time(), 0) + 1
    if time.time() + wait_s > end:
        raise Limited(f"GitHub API 限流（非程式失敗），約 {int(wait_s)} 秒後重置，超過等待上限；重置後重跑")
    print(f"GitHub API 限流，等 {int(wait_s)} 秒", flush=True)
    time.sleep(wait_s)


def gh_retry(ctx, cmd, end, timeout=60):
    """gh 子命令（拿不到回應標頭）：限流 → 查重置時間、等待後重試。"""
    while True:
        rc, o, e = L.run(cmd, timeout=timeout, cwd=str(ctx.root))
        if not rc or not LIMIT_RE.search(e):
            return rc, o, e
        back_off(api(ctx, "repos/{owner}/{repo}/actions/runs?per_page=1")[1] or time.time() + 60, end)


def dispatch(ctx, fields, end):
    cmd = ["gh", "workflow", "run", WF, "--ref", "main"]
    for k, v in fields.items():
        cmd += ["-f", f"{k}={v}"]
    rc, o, e = gh_retry(ctx, cmd, end)
    if rc:
        raise Fail(f"觸發 workflow 失敗：{L.safe_text(e or o, 200)}")


def shared_runs(ctx):
    """quick-test 的 run 清單（所有 quick_test 行程共用快取＋檔案鎖）→ (runs, 限流重置 epoch 或 None)。
    起因（2026-01-01）：約 20 支同時執行、各自查詢，用完每小時 5,000 次的額度。"""
    path = Path(os.environ.get("QUICK_CACHE") or Path.home() / ".local/state/oh-my-moda/quick-runs.json")
    ttl = float(os.environ.get("QUICK_SHARE_TTL") or SHARE_TTL)
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(f"{path}.lock", "a", encoding="utf-8") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        try:
            c = json.loads(path.read_text(encoding="utf-8"))
            at, runs, reset = float(c["at"]), list(c["runs"]), c.get("reset")
        except (OSError, ValueError, KeyError, TypeError):
            at, runs, reset = 0, [], None
        now = time.time()
        if reset and reset > now:
            return runs, reset
        if not reset and now - at < ttl:
            return runs, None
        got, reset = api(ctx, f"repos/{{owner}}/{{repo}}/actions/workflows/{WF}/runs?event=workflow_dispatch&per_page=100")
        if got:
            keys = ("id", "display_title", "status", "conclusion", "html_url")
            runs = [{k: r.get(k) for k in keys} for r in got.get("workflow_runs", [])]
        tmp = Path(f"{path}.tmp")
        tmp.write_text(json.dumps({"at": now, "runs": runs, "reset": reset}), encoding="utf-8")
        os.replace(tmp, path)
        return runs, reset


def wait(ctx, nonce, limit, end, poll):
    """→ (run id, url, conclusion)；逾時 → Fail。查詢失敗視為暫時狀況，下一輪再查。"""
    run = None
    while time.time() < end:
        runs, reset = shared_runs(ctx)
        run = next((r for r in runs if r.get("display_title") == f"quick-test {nonce}"), run)
        if run and run.get("status") == "completed":
            return run["id"], run["html_url"], run.get("conclusion")
        if reset:
            back_off(reset, end)
            continue
        time.sleep(poll)
    raise Fail(f"等待逾時 {limit} 秒（{'狀態 ' + str(run.get('status')) + ' ' + run['html_url'] if run else '找不到 run'}）")


def summary(ctx, rid, ok, end):
    rc, o, _ = gh_retry(ctx, ["gh", "run", "view", str(rid), "--log"], end, timeout=180)
    if rc:
        return ["（取 log 失敗，請看網址）"]
    rows = [re.sub(r"^\S+Z ", "", x.split("\t")[-1]) for x in o.splitlines()]
    return [x[:300] for x in rows if ("test result:" in x or "Finished" in x if ok else KEEP_RE.search(x))][-60:]


def go(ctx, a, cwd):
    if not PKG_RE.match(a.package) or not FILTER_RE.match(a.filter):
        raise Fail("crate 名須為 oh-my-moda-…；測試過濾只能含英數、底線與冒號")
    branch, sha, dirty = current(cwd)
    if a.mode == "check" and not a.github:
        done = local_check(ctx, a, cwd, sha, dirty)
        if done:
            return done
        print("本機編譯名額已滿，改用 GitHub", flush=True)
    if dirty:
        raise Fail("有未 commit 的改動：先 commit 再執行，GitHub 只看得到已 commit 的內容")
    try:
        push(ctx, branch, sha)
        return check(ctx, a, branch, sha)
    finally:
        cleanup(ctx, temp_ref(branch), sha)


def check(ctx, a, branch, sha):
    nonce = secrets.token_hex(6)
    limit = int(os.environ.get("QUICK_WAIT") or 1800)
    end = time.time() + limit
    dispatch(ctx, {"sha": sha, "branch": branch, "mode": a.mode, "package": a.package, "target": "lib" if a.lib else "it",
                   "filter": a.filter, "nonce": nonce}, end)
    rid, url, concl = wait(ctx, nonce, limit, end, float(os.environ.get("QUICK_POLL") or 40))
    rows = summary(ctx, rid, concl == "success", end)
    print("\n".join(rows))
    if concl != "success":
        raise Fail(f"{concl} {url}")
    if a.mode == "test" and not any(re.search(r"ok\. [1-9]\d* passed", x) for x in rows):
        raise Fail(f"沒有執行到任何測試（過濾字串 {a.filter or '（空）'}）{url}")
    return url


def main(argv):
    ap = argparse.ArgumentParser(prog="quick_test.py")
    ap.add_argument("mode", choices=["check", "test"])
    ap.add_argument("package")
    ap.add_argument("filter", nargs="?", default="")
    ap.add_argument("--lib", action="store_true")
    ap.add_argument("--github", action="store_true", help="check 不用本機，直接用 GitHub")
    a = ap.parse_args(argv)
    try:
        print(f"QUICK PASS {go(L.Ctx(L.main_root(__file__)), a, os.getcwd())}")
    except (Fail, ValueError, OSError) as e:
        print(f"QUICK FAIL {e}")
        return 1
    except Limited as e:
        print(f"QUICK LIMIT {e}")
        return 75
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
