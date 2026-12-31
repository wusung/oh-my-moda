#!/usr/bin/env -S python3 -I
"""推進器規則 9：qa 驗收指派清單中還沒完成的 Task ID。
用法：qa_left.py --root <repo> <清單檔>
全部完成 → 不輸出；否則一行 `<狀態鍵>\t<說明>`，說明區分「驗收已過期」（acc_stale.py）與「驗收檔未 commit 到 main」。exit 0。
"""
import argparse
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def stale(root, tid):
    return subprocess.run([sys.executable, "-I", str(HERE / "acc_stale.py"), "--root", root, tid],
                          capture_output=True, check=False).returncode == 0


def on_main(root, tid):
    return any(subprocess.run(["git", "-C", root, "cat-file", "-e", f"main:{d}docs/acceptance/{tid}.md"],
                              capture_output=True, check=False).returncode == 0 for d in ("", "oh-my-moda/"))


def report(ids, is_stale, is_done):
    old = [i for i in ids if is_stale(i)]
    left = [i for i in ids if i not in old and not is_done(i)]
    if not old and not left:
        return ""
    parts = ([f"驗收已過期，需要重驗：{' '.join(old)}；"] if old else []) + ([f"驗收檔還沒 commit 到 main：{' '.join(left)}；"] if left else [])
    return f"{'_'.join(old + left)}\t{''.join(parts)}"


def main(argv):
    ap = argparse.ArgumentParser(prog="qa_left.py")
    ap.add_argument("--root", required=True)
    ap.add_argument("ids")
    a = ap.parse_args(argv)
    line = report(Path(a.ids).read_text(encoding="utf-8").split(), lambda i: stale(a.root, i), lambda i: on_main(a.root, i))
    if line:
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
