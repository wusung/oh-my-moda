#!/usr/bin/env -S python3 -I
"""pre-commit：暫存區中 oh-my-moda/tests/acceptance/ 底下的 *.sh 以 `shellcheck -S error` 檢查暫存版本（不看工作區）。

起因（2026-12-17）：qa 在主 tree 直接 commit 的 oh-my-moda/tests/acceptance/SA-083.sh 雙引號內有反引號（SC1073），CI lint job
（shellcheck -S error）在 main 紅了約 1.5 小時。主 tree 直接 commit 不經 PR／CI，只能在 commit 前擋。
用法：staged_shellcheck.py [--repo R]（在 git hook 內以目前目錄的 repo 為準）
輸出：有錯 → stderr 列出「<檔案>:<行>:<欄>: <訊息>」與處理方式，exit 1；沒有相關檔案／全部通過 → exit 0（不印）；
      找不到 shellcheck → stderr 一行說明、exit 0（不擋 commit；CI lint 仍會檢查）。
"""
import shutil
import subprocess
import sys

PREFIX = "oh-my-moda/tests/acceptance/"


def git(repo, *a, input_=None):
    return subprocess.run(["git", *(["-C", repo] if repo else []), "-c", "core.quotePath=false", *a],
                          capture_output=True, input=input_, check=False)


def staged(repo):
    p = git(repo, "diff", "--cached", "--name-only", "--diff-filter=AM", "-z", "--", PREFIX)
    return [f for f in p.stdout.decode("utf-8", "replace").split("\0") if f.startswith(PREFIX) and f.endswith(".sh")]


def check(repo, files, sc):
    errs = []
    for f in files:
        blob = git(repo, "show", f":{f}").stdout
        r = subprocess.run([sc, "-S", "error", "-f", "gcc", "-"], input=blob, capture_output=True, check=False)
        if r.returncode:
            out = r.stdout.decode("utf-8", "replace").splitlines() or [r.stderr.decode("utf-8", "replace").strip() or f"exit {r.returncode}"]
            errs += [f"  {f}:{x[2:] if x.startswith('-:') else x}" for x in out]
    return errs


def main(argv):
    repo = argv[argv.index("--repo") + 1] if "--repo" in argv[:-1] else None
    files = staged(repo)
    if not files:
        return 0
    sc = shutil.which("shellcheck")
    if not sc:
        print("pre-commit: 找不到 shellcheck，略過驗收腳本檢查（CI lint 仍會以 shellcheck -S error 檢查）", file=sys.stderr)
        return 0
    errs = check(repo, files, sc)
    if not errs:
        return 0
    print("pre-commit: 驗收腳本有 shellcheck error（CI lint job 會讓 main 變紅），拒絕 commit：", file=sys.stderr)
    print("\n".join(errs[:20]), file=sys.stderr)
    print("  處理：修正後重新 git add 再 commit（本機可先跑 shellcheck -S error <檔案>）；不得 --no-verify", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
