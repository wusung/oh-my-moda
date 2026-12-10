#!/usr/bin/env -S python3 -I
"""cargo 閘門：oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行，本機不編譯（使用者 2026-12-10：「全部改為 github action 跑」）。
由 scripts/cargo-limit.sh（安裝為 ~/.local/bin/cargo）在判定為編譯子命令後呼叫：
  python3 -I <repo>/scripts/py/cargo_gate.py <cargo 參數…>
判定：工作目錄或 --manifest-path 落在本 repo 主 tree、<主 tree>-wt/（swe／出版 worktree）、<上層>/ommd-sandbox/ 底下 → 印說明、exit 3（不編譯）；
其他目錄（別的專案、測試暫存目錄）→ exit 0 放行。主 tree 以本檔位置推得（scripts/py/ 的上兩層）。
影響：swe 的 cargo check、release.sh／deploy-ommd.sh 的本機建置退路都會被擋下；build／test／clippy／release 執行檔一律以 CI（.github/workflows/ci.yml）為準。
不擋非編譯子命令（fmt、metadata、tree、--version…，由 cargo-limit.sh 直接放行，不呼叫本檔）。
最後一行：被擋時 stderr `CARGO-GATE BLOCK <子命令> <目錄>`。
"""
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def roots(root=None):
    root = root or ROOT
    return [root, Path(str(root) + "-wt"), root.parent / "ommd-sandbox"]


def under(p, rs):
    try:
        q = Path(p).resolve()
    except OSError:
        return False
    return any(q == r or r in q.parents for r in rs)


def blocked(cwd, args, rs=None):
    """→ 被擋的目錄字串；放行 → ""。"""
    rs = roots() if rs is None else rs
    paths = [cwd]
    for i, a in enumerate(args):
        if a == "--manifest-path" and i + 1 < len(args):
            paths.append(os.path.join(cwd, args[i + 1]))
        elif a.startswith("--manifest-path="):
            paths.append(os.path.join(cwd, a.split("=", 1)[1]))
    return next((str(p) for p in paths if under(p, rs)), "")


def main(argv, cwd=None, err=sys.stderr):
    d = blocked(cwd or os.getcwd(), argv)
    if not d:
        return 0
    sub = next((a for a in argv if not a.startswith(("-", "+"))), "?")
    print("cargo-gate：oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行（使用者 2026-12-10），本機不跑 cargo build／check／test／install／clippy。\n"
          "  swe：改完直接 commit，在任務 worktree 內以 python3 -I " + str(ROOT / "scripts/py/task_pr.py") + " open <TaskID> 開／更新 PR；"
          "build、test、clippy 由 CI 判定，失敗會寫退回單（<ID>-verify-fail.md）再修。\n"
          "  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。", file=err)
    print(f"CARGO-GATE BLOCK {sub} {d}", file=err)
    return 3


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
