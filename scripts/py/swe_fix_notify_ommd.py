#!/usr/bin/env -S python3 -I
"""swe-fix-start.sh SKIP 時通知 swe-ommd 處理退回檔。

同一份退回檔只通知一次：以 $COORD/.pump/.swe-fix-ommd-notified-<id> 做去重標記。
若找不到 swe-ommd pane，靜默結束（不視為錯誤，避免阻塞派工流程）。
"""
import argparse
import json
import os
import subprocess
import sys

WS = "wD"


def run(cmd, timeout=30):
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    return p.returncode, p.stdout, p.stderr


def tab_list():
    rc, out, _ = run(["herdr", "tab", "list", "--workspace", WS], timeout=30)
    if rc != 0:
        return []
    try:
        return json.loads(out).get("result", {}).get("tabs", [])
    except Exception:
        return []


def pane_list(tab_id):
    rc, out, _ = run(["herdr", "pane", "list", "--workspace", WS], timeout=30)
    if rc != 0:
        return []
    try:
        return [p for p in json.loads(out).get("result", {}).get("panes", [])
                if p.get("tab_id") == tab_id]
    except Exception:
        return []


def safe_text(s, n=400):
    s = "".join(ch for ch in s if ord(ch) >= 32 or ch in "\t")
    return s[:n]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--id", required=True)
    ap.add_argument("--vf", required=True)
    a = ap.parse_args()
    root = a.root
    coord = os.path.join(root, "docs", "coordination")
    marker = os.path.join(coord, ".pump", f".swe-fix-ommd-notified-{a.id}")
    os.makedirs(os.path.dirname(marker), exist_ok=True)
    if os.path.exists(marker):
        return 0  # 同一份退回檔已通知過

    target_pane = None
    for t in tab_list():
        if str(t.get("label") or "") == "swe-ommd":
            panes = pane_list(t.get("tab_id"))
            if panes:
                target_pane = panes[0].get("pane_id")
            break
    if not target_pane:
        return 0

    msg = safe_text(f"SWE-FIX SKIP：{a.id} 已由 swe-ommd 佔用其 worktree，退回檔 {a.vf} 尚未處理，請由 swe-ommd 續辦。")
    rc, _, _ = run(["herdr", "pane", "send-text", target_pane, msg], timeout=20)
    if rc != 0:
        return 1
    run(["herdr", "pane", "send-keys", target_pane, "enter"], timeout=10)
    try:
        with open(marker, "w") as f:
            f.write(str(__import__("time").time()))
    except OSError:
        pass
    return 0


if __name__ == "__main__":
    sys.exit(main())
