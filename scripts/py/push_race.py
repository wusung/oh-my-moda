#!/usr/bin/env -S python3 -I
"""push-remote.sh 一般模式推 main 失敗的分類（PUSH-RACE-quiet，triage 2026-12-23）。

背景：push-remote.sh 先確認 origin/main 是本機 main 的祖先，再跑 push_policy、gitleaks，最後才推送；
  這段時間內 GitHub 上有 PR 合併，推送就被拒（2026-12-23 三次，都在一分鐘內自行恢復）。推送前就發現時
  push-remote.sh 本來就是 PUSH SKIP 不通知，推送當下撞到應一致。

判定（只看 git push 的完整輸出，不是截過的最後三行）：
  與 PR 合併撞時間（RACE）＝至少一行 `! [rejected]`／`! [remote rejected]`，且每一行被拒的目的 ref 都是 main
  （`main`、`refs/heads/main`），原因都含 `fetch first`、`non-fast-forward` 或 `cannot lock ref`。
  其他（tag 被拒、hook 拒絕、沒有被拒行＝憑證／網路／timeout、main 與 tag 同時被拒）→ OTHER，push-remote.sh 照舊 fail()。
狀態檔（push-remote.sh 傳 $COORD/.push-race.json）：{"since": 第一次 RACE 的 epoch 秒, "notified": bool}。
  RACE 且沒有狀態 → 建立、SKIP；持續 > 10 分鐘（期間沒有 PUSH OK；push-remote.sh 在 PUSH OK 與 main 已相同時刪狀態檔）
  且未通知 → NOTIFY 一次（push-remote.sh 照現行 fail() 通知 triage）；已通知後仍 RACE → SKIP（不重複通知）。
  OTHER 不動狀態檔。狀態檔壞掉 → 當作沒有。

用法（push 輸出從 stdin 讀）：
  push_race.py check --state <json>   → 一行 `SKIP <原因>`｜`NOTIFY <原因>`｜`OTHER`；exit 0
  push_race.py summary                → 一行失敗紀錄：所有 `!` 被拒行＋其他最後三行，≤400 字
"""
import argparse
import json
import os
import re
import sys
import time

WINDOW = 600   # 秒：同類失敗超過 10 分鐘沒有 PUSH OK 才通知 triage
REJ_RE = re.compile(r"^\s*!\s+\[(?:remote )?rejected\]\s+\S+\s+->\s+(\S+)\s+\((.*)\)\s*$")
RACE_REASONS = ("fetch first", "non-fast-forward", "cannot lock ref")
MAIN_REFS = ("main", "refs/heads/main")


def rejected(out):
    """回傳 [(目的 ref, 原因)]；只收 `! [rejected]`／`! [remote rejected]` 行。"""
    return [(m.group(1), m.group(2)) for m in map(REJ_RE.match, out.splitlines()) if m]


def race_reason(out):
    """RACE → 原因字串（第一行被拒的原因）；否則 None。"""
    rej = rejected(out)
    if not rej:
        return None
    for dst, why in rej:
        if dst not in MAIN_REFS or not any(r in why for r in RACE_REASONS):
            return None
    return next(r for r in RACE_REASONS if r in rej[0][1])


def load(path):
    try:
        with open(path, encoding="utf-8") as f:
            st = json.load(f)
        if isinstance(st, dict) and isinstance(st.get("since"), (int, float)):
            return {"since": st["since"], "notified": bool(st.get("notified"))}
    except (OSError, ValueError):
        pass
    return None


def save(path, st):
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(st, f)
    os.replace(tmp, path)


def check(out, path, now=None):
    now = time.time() if now is None else now
    why = race_reason(out)
    if why is None:
        return "OTHER"
    st = load(path)
    if st is None or st["since"] > now:
        save(path, {"since": now, "notified": False})
        return f"SKIP {why}"
    mins = int((now - st["since"]) // 60)
    if now - st["since"] > WINDOW and not st["notified"]:
        st["notified"] = True
        save(path, st)
        return f"NOTIFY 推 main 與 PR 合併撞時間已持續 {mins} 分鐘沒有 PUSH OK（{why}）"
    return f"SKIP {why}（第一次 {mins} 分鐘前" + ("，已通知 triage）" if st["notified"] else "）")


def summary(out):
    lines = [" ".join(s.split()) for s in out.splitlines() if s.strip()]
    rej = [s for s in lines if s.startswith("! ")]
    rest = [s for s in lines if not s.startswith("! ")][-3:]
    return " ".join(rej + rest)[:400]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("check").add_argument("--state", required=True)
    sub.add_parser("summary")
    a = ap.parse_args(argv)
    out = sys.stdin.read()
    print(check(out, a.state) if a.cmd == "check" else summary(out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
