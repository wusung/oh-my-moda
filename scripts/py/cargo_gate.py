#!/usr/bin/env -S python3 -I
"""cargo 閘門：oh-my-moda 的 Rust 編譯一律由 GitHub Actions 執行，本機不編譯（使用者 2026-12-10：「全部改為 github action 跑」）。
由 scripts/cargo-limit.sh（安裝為 ~/.local/bin/cargo）在判定為編譯子命令後呼叫：
  python3 -I <repo>/scripts/py/cargo_gate.py <cargo 參數…>
判定：工作目錄或 --manifest-path 落在本 repo 主 tree、<主 tree>-wt/（swe／出版 worktree）、<上層>/ommd-sandbox/ 底下 → 印說明、exit 3（不編譯）；
其他目錄（別的專案、測試暫存目錄）→ exit 0 放行。主 tree 以本檔位置推得（scripts/py/ 的上兩層）。
例外（使用者 2026-12-14：「跑 check and test」）：子命令 check／test（c／t）且路徑全在 <主 tree>-wt/ 底下 → 放行
（2026-12-28 起開 PR 前改用 quick_test.py 在 GitHub 跑相關測試；本機 check／test 只作 GitHub 連不上時的備援，仍受 cargo-limit 名額限制）。
仍擋：主 tree、ommd-sandbox、以及 build／install／clippy／run 等其他編譯子命令；出版／部署的執行檔一律以 CI（.github/workflows/ci.yml）為準，CI 仍是合併的最終判定。
不擋非編譯子命令（fmt、metadata、tree、--version…，由 cargo-limit.sh 直接放行，不呼叫本檔）。
最後一行：被擋時 stderr `CARGO-GATE BLOCK <子命令> <目錄>`。
共用 target 提醒（2026-12-23 REGRESS-verdict-gate 第 8 點；只提醒不擋）：放行且 cwd 在 <主 tree>-wt/<worktree>/ 底下、target 目錄
（--target-dir 或 CARGO_TARGET_DIR）不在該 worktree 內 → 讀寫 <target>/.ommd-last-worktree（上次使用的 worktree）；與本次不同 →
stderr `CARGO-GATE NOTE 共用 target …`：同名 crate 雜湊相同、cargo 只比檔案時間，會連到上一個 worktree 的編譯產物；先 touch 全部工作區 crate 的 src
或改用本 worktree 自己的 target。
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


LOCAL_OK = ("check", "c", "test", "t")   # swe worktree 內放行的子命令（使用者 2026-12-14）


def blocked(cwd, args, rs=None):
    """→ 被擋的目錄字串；放行 → ""。"""
    rs = roots() if rs is None else rs
    paths = [cwd]
    for i, a in enumerate(args):
        if a == "--manifest-path" and i + 1 < len(args):
            paths.append(os.path.join(cwd, args[i + 1]))
        elif a.startswith("--manifest-path="):
            paths.append(os.path.join(cwd, a.split("=", 1)[1]))
    sub = next((a for a in args if not a.startswith(("-", "+"))), "")
    if sub in LOCAL_OK and all(under(p, rs[1:2]) or not under(p, rs) for p in paths):
        return ""
    return next((str(p) for p in paths if under(p, rs)), "")


MARK = ".ommd-last-worktree"   # 共用 target 目錄內記錄上次使用的 worktree


def worktree_of(p, root=None):
    """p 所在的 <主 tree>-wt/<名稱> → 該路徑字串；不在 -wt/ 底下 → ""。"""
    base = Path(str(root or ROOT) + "-wt")
    try:
        q = Path(p).resolve()
    except OSError:
        return ""
    return str(base / q.relative_to(base).parts[0]) if base in q.parents else ""


def target_dir(cwd, args, env):
    """--target-dir（最後一個）或 CARGO_TARGET_DIR，相對路徑以 cwd 為準；都沒有（用 crate 自己的 target）→ ""。"""
    t = ""
    for i, a in enumerate(args):
        if a == "--":
            break
        if a == "--target-dir" and i + 1 < len(args):
            t = args[i + 1]
        elif a.startswith("--target-dir="):
            t = a.split("=", 1)[1]
    t = t or env.get("CARGO_TARGET_DIR", "")
    return os.path.join(cwd, t) if t else ""


def shared_target_note(cwd, args, env=None, root=None):
    """共用 target 目錄換了 worktree → 提醒字串，否則 ""；並把本次 worktree 寫入 <target>/.ommd-last-worktree（失敗不影響編譯）。"""
    wt = worktree_of(cwd, root)
    td = target_dir(cwd, args, os.environ if env is None else env)
    if not wt or not td or under(td, [Path(wt)]):
        return ""
    mark = Path(td) / MARK
    try:
        last = mark.read_text(encoding="utf-8", errors="replace").strip()
    except OSError:
        last = ""
    if last != wt:
        try:
            Path(td).mkdir(parents=True, exist_ok=True)
            mark.write_text(wt + "\n", encoding="utf-8")
        except OSError:
            pass
    if not last or last == wt:
        return ""
    return (f"cargo-gate 提醒：共用 target 目錄 {td} 上次由 {last} 使用，本次是 {wt}。同名 crate 雜湊相同、cargo 只比檔案時間，"
            f"可能連到上一個 worktree 的編譯產物，測試結果不可靠。請先 touch 全部工作區 crate 的 src"
            f"（find {wt}/oh-my-moda/crates -name '*.rs' -exec touch {{}} +）再編譯，或改用本 worktree 自己的 target（unset CARGO_TARGET_DIR）。只提醒不擋。\n"
            f"CARGO-GATE NOTE 共用 target {td} 換 worktree：{last} → {wt}")


def main(argv, cwd=None, err=sys.stderr, env=None):
    d = blocked(cwd or os.getcwd(), argv)
    if not d:
        note = shared_target_note(cwd or os.getcwd(), argv, env)
        if note:
            print(note, file=err)
        return 0
    sub = next((a for a in argv if not a.startswith(("-", "+"))), "?")
    print("cargo-gate：oh-my-moda 的 Rust 編譯由 GitHub Actions 執行（使用者 2026-12-10）；本機只在 swe worktree（" + str(ROOT) + "-wt/）放行 cargo check／test（2026-12-14）。\n"
          "  swe：在任務 worktree 內 commit 後跑 python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> <測試名>（GitHub 執行），"
          "以 python3 -I " + str(ROOT / "scripts/py/task_pr.py") + " open <TaskID> 開／更新 PR；CI 仍是最終判定。\n"
          "  出版／部署：用 CI 產出的執行檔（release-bin artifact），沒有可用的 CI 結果就 FAIL，不退回本機編譯。", file=err)
    print(f"CARGO-GATE BLOCK {sub} {d}", file=err)
    return 3


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
