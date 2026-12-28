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
環境：QUICK_WAIT（等結果的秒數上限，預設 1800）、QUICK_POLL（查詢間隔秒數，預設 10）。
最後一行：QUICK PASS <url> | QUICK PASS local <commit>[＋未 commit 改動] | QUICK FAIL <原因、url 或 local …>（exit 0／1）
"""
import argparse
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


def dispatch(ctx, fields):
    cmd = ["gh", "workflow", "run", WF, "--ref", "main"]
    for k, v in fields.items():
        cmd += ["-f", f"{k}={v}"]
    rc, o, e = L.run(cmd, cwd=str(ctx.root))
    if rc:
        raise Fail(f"觸發 workflow 失敗：{L.safe_text(e or o, 200)}")


def wait(ctx, nonce, limit, poll):
    """→ (run id, url, conclusion)；逾時 → Fail。查詢失敗視為暫時狀況，下一輪再查。"""
    end, run = time.time() + limit, None
    while time.time() < end:
        runs = L.run_json(["gh", "run", "list", "--workflow", WF, "--limit", "30", "--json", "databaseId,displayTitle,status,conclusion,url"],
                          cwd=str(ctx.root))
        run = next((r for r in runs or [] if r.get("displayTitle") == f"quick-test {nonce}"), run)
        if run and run.get("status") == "completed":
            return run["databaseId"], run["url"], run.get("conclusion")
        time.sleep(poll)
    raise Fail(f"等待逾時 {limit} 秒（{'狀態 ' + str(run.get('status')) + ' ' + run['url'] if run else '找不到 run'}）")


def summary(ctx, rid, ok):
    rc, o, _ = L.run(["gh", "run", "view", str(rid), "--log"], timeout=180, cwd=str(ctx.root))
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
    dispatch(ctx, {"sha": sha, "branch": branch, "mode": a.mode, "package": a.package, "target": "lib" if a.lib else "it",
                   "filter": a.filter, "nonce": nonce})
    rid, url, concl = wait(ctx, nonce, int(os.environ.get("QUICK_WAIT") or 1800), float(os.environ.get("QUICK_POLL") or 10))
    rows = summary(ctx, rid, concl == "success")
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
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
