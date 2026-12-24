#!/usr/bin/env python3
"""swe-ommd 換版前讓 ommd 回到閒置（swe-ommd-reload.sh 呼叫；2026-12-24 SWE-OMMD-reload-busy-task）。

用法：swe_ommd_quiesce.py --root R --pane P
  進入時為 blocked（核准詢問或選單）→ 不送任何按鍵（Ctrl+C 會取消使用者待答的詢問），印「進入時為核准詢問或選單（blocked），未送按鍵」，結束碼 1。
  工作中（working）→ 送一次 Ctrl+C 中斷回合（不連按：第一次只中斷，之後再按不算連按）→ 等到 idle／none（上限約 60 秒）。
  中斷後仍非 idle／none（blocked＝核准詢問、選單，或逾時）→ 不送 /exit，結束碼 1。
  idle 時輸入列有未送出文字 → 送 ctrl+u 清除（最多 3 次）；仍有 → 結束碼 1（/exit 會接在草稿後面）。
  送 /exit 前再確認仍 idle（核准詢問不把 /exit 當成答案）→ 送 /exit＋Enter。
輸出：失敗原因（stdout，供 reload 記錄）；結束碼 0＝已送 /exit（之後由 reload 等 none），1＝不送／中止。
狀態判讀沿用 scripts/lib-roles.sh 的 ommd_status（含 legacy 畫面），不另寫一份。
"""
import argparse
import os
import subprocess
import sys
import time


def herdr(*args):
    return subprocess.run(["herdr", *args], capture_output=True, text=True, timeout=60).stdout


def status(root, pane):
    env = dict(os.environ, ROOT=root)
    r = subprocess.run(["bash", "-c", 'source "$ROOT/scripts/lib-roles.sh"; ommd_status "$1"', "x", pane],
                       capture_output=True, text=True, env=env, timeout=60)
    return r.stdout.strip() or "none"


def has_draft(root, pane):
    scr = herdr("pane", "read", pane, "--source", "recent", "--lines", "40")
    r = subprocess.run([sys.executable, "-I", os.path.join(root, "scripts/py/ommd_screen.py"), "draft"],
                       input=scr, capture_output=True, text=True, timeout=60)
    return r.returncode == 0


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--pane", required=True)
    a = ap.parse_args(argv)
    p = a.pane
    st = status(a.root, p)
    if st == "blocked":
        print("進入時為核准詢問或選單（blocked），未送按鍵")   # Ctrl+C 會取消使用者待答的詢問，不送
        return 1
    if st not in ("none", "idle"):
        herdr("pane", "send-keys", p, "ctrl+c")
        for _ in range(30):
            st = status(a.root, p)
            if st != "working":
                break
            time.sleep(2)
        if st not in ("none", "idle"):
            print(f"中斷後為 {st}（未回到閒置），未送 /exit")
            return 1
    if st == "idle":
        for _ in range(3):
            if not has_draft(a.root, p):
                break
            herdr("pane", "send-keys", p, "ctrl+u")
            time.sleep(1)
        if has_draft(a.root, p):
            print("輸入列清除後仍有未送出文字，未送 /exit")
            return 1
        now = status(a.root, p)
        if now != "idle":
            print(f"送 /exit 前狀態已變為 {now}，未送 /exit")   # 核准詢問不送 /exit
            return 1
        herdr("pane", "send-text", p, "/exit")
        herdr("pane", "send-keys", p, "enter")
    return 0


if __name__ == "__main__":
    sys.exit(main())
