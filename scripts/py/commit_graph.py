#!/usr/bin/env -S python3 -I
"""維護主 repo 的 git commit-graph（含 changed-path Bloom filter）；推進器每輪在背景一行呼叫（PUMP-perf 2026-12-24）。

起因：推進器各規則大量執行「git log main … -- <路徑>」（規則 6 驗收檔逐 ID、規則 3e blk_created 逐張交接單、規則 10／work_audit 的
  --grep -- oh-my-moda/crates）。main 約 1.5 萬個 commit（7 天內 8 千多個，多為 handoff 自動提交），沒有 Bloom filter 時每次都要
  對每個 commit 比對 tree：handoff/ 單檔一次 1.5～4.8 秒、驗收檔一次 0.3～1.1 秒（負載高時）。repo 原有的 commit-graph 是 gc 寫的、
  不含 Bloom filter；含 Bloom filter 後同一查詢 0.18 秒／0.07 秒。只加速、不改任何 git 查詢的結果。

判定：commit-graph 檔（`git rev-parse --git-path objects/info/commit-graph`）不存在、不含 Bloom（chunk BDAT）、或寫入已滿 --every 秒
  （預設 3600；新 commit 不在 graph 內時照常逐一比對，只是較慢）→ 以 .pump/commit-graph.lock（flock，拿不到＝別輪正在寫 → 略過）
  執行 `git commit-graph write --reachable --changed-paths`（約 8 秒；git 自帶 commit-graph.lock 與原子改名，其他 git 指令照常讀舊檔）。
  寫入記 patrol.log [pump] 一行；略過不記。

用法：commit_graph.py --root R [--every 秒]
  印一行：COMMIT-GRAPH WRITE <秒>s ｜ COMMIT-GRAPH SKIP <原因> ｜ COMMIT-GRAPH FAIL <原因>；exit 0（失敗不影響推進器）。
"""
import fcntl
import os
import struct
import sys
import time
from pathlib import Path

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import pr_lib as L  # noqa: E402


def has_bloom(path):
    """commit-graph 檔的 chunk 表有 BDAT → True；讀不到或格式不符 → False。"""
    try:
        with open(path, "rb") as f:
            head = f.read(8)
            if len(head) != 8 or head[:4] != b"CGPH":
                return False
            n = head[6]
            table = f.read(12 * (n + 1))
    except OSError:
        return False
    return any(struct.unpack_from(">4s", table, 12 * k)[0] == b"BDAT" for k in range(min(n, len(table) // 12)))


def need(graph, every, now):
    """→ 要寫的原因；不用寫 → None。"""
    try:
        age = now - os.stat(graph).st_mtime
    except OSError:
        return "沒有 commit-graph"
    if not has_bloom(graph):
        return "commit-graph 沒有 Bloom filter"
    return f"距上次寫入 {int(age)}s" if age >= every else None


def run(root, every, now=None):
    ctx, now = L.Ctx(root), time.time() if now is None else now
    rc, o, e = ctx.git("rev-parse", "--path-format=absolute", "--git-path", "objects/info/commit-graph", timeout=30)
    if rc != 0 or not o.strip():
        return f"COMMIT-GRAPH FAIL rev-parse：{e.strip()[:120]}"
    why = need(o.strip(), every, now)
    if not why:
        return "COMMIT-GRAPH SKIP 未到期"
    try:
        ctx.pump_dir.mkdir(parents=True, exist_ok=True)
        lk = open(ctx.pump_dir / "commit-graph.lock", "w")
        fcntl.flock(lk, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        return "COMMIT-GRAPH SKIP 另一個寫入進行中"
    with lk:
        t = time.time()
        rc, _, e = ctx.git("commit-graph", "write", "--reachable", "--changed-paths", timeout=900)
        if rc != 0:
            return f"COMMIT-GRAPH FAIL {e.strip()[-200:]}"
        s = f"COMMIT-GRAPH WRITE {int(time.time() - t)}s"
        ctx.log("pump", f"{s}（{why}）")
        return s


def main(argv):
    if len(argv) < 2 or argv[0] != "--root":
        print("用法：commit_graph.py --root R [--every 秒]", file=sys.stderr)
        return 2
    every = int(argv[3]) if len(argv) >= 4 and argv[2] == "--every" and argv[3].isdigit() else 3600
    print(run(argv[1], every))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
