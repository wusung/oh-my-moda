#!/usr/bin/env -S python3 -I
"""deploy-ommd.sh --main 的目標挑選（2026-12-25 版本控管停用：部署跟隨 main）。只做 git 與 gh 唯讀查詢。

用法：deploy_main.py --root R --state <狀態目錄>
最後一行：`GO <main commit 40 位> <CI run id> [TaskID…]` | `SKIP <原因>` | `FAIL <原因>`（exit 1）。
  目標＝最新的、head_branch=main 的 ommd-release artifact（ci.yml release-bin）；完整驗證（jobs、attestation、版號）仍在 deploy-ommd.sh。
  SKIP：部署之後 main 的程式沒有變（不查 gh）、沒有 artifact、本機 main 尚未含該 commit、該 commit 已被 --rollback（<state>/deploy-hold）、不降版。
  TaskID＝原部署紀錄的 tasks ∪ 目標 commit 含有的 main task 合併（main_merges.py）。
"""
import json
import subprocess
import sys
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parent))
import main_merges  # noqa: E402
import pr_lib as L  # noqa: E402

ARTIFACTS = "repos/wusung/oh-my-moda/actions/artifacts?name=ommd-release&per_page=50"
CODE = ("oh-my-moda/crates", "oh-my-moda/Cargo.toml", "oh-my-moda/Cargo.lock", "oh-my-moda/rust-toolchain.toml")


def gh_artifacts():
    """→ artifacts 清單或 None（查詢失敗）。"""
    try:
        r = subprocess.run(["gh", "api", ARTIFACTS], capture_output=True, text=True, timeout=60, stdin=subprocess.DEVNULL)
        return json.loads(r.stdout)["artifacts"] if r.returncode == 0 else None
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, TypeError):
        return None


def newest_main(arts):
    """→ (run id, head sha) 或 None：未過期、head_branch=main 中 created_at 最新者。"""
    ms = [a for a in arts if not a.get("expired") and (a.get("workflow_run") or {}).get("head_branch") == "main"]
    if not ms:
        return None
    w = max(ms, key=lambda a: a.get("created_at") or "")["workflow_run"]
    return str(w.get("id")), str(w.get("head_sha"))


def read(path):
    try:
        return Path(path).read_text(encoding="utf-8")
    except OSError:
        return ""


def plan(ctx, state, artifacts=gh_artifacts):
    def rev(x):
        rc, o, _ = ctx.git("rev-parse", "-q", "--verify", f"{x}^{{commit}}")
        return o.strip() if rc == 0 else ""

    def ancestor(a, b):
        return ctx.git("merge-base", "--is-ancestor", a, b)[0] == 0

    try:
        stamp = json.loads(read(Path(state) / "deployed.json") or "{}")
    except ValueError:
        stamp = {}
    cur = rev(stamp["hash"]) if stamp.get("hash") else ""
    if cur and ancestor(cur, "main") and ctx.git("diff", "--quiet", cur, "main", "--", *CODE)[0] == 0:
        return "SKIP 部署之後 main 沒有程式變動"
    arts = artifacts()
    if arts is None:
        return "FAIL gh api 查 artifact 失敗"
    hit = newest_main(arts)
    if not hit:
        return "SKIP main 還沒有 CI 執行檔（ci.yml release-bin）"
    run, sha = hit
    if not run.isdigit() or rev(sha) != sha or not ancestor(sha, "main"):
        return f"SKIP 本機 main 尚未含 {sha[:9]}"
    held = read(Path(state) / "deploy-hold").strip()
    if held and ctx.git("diff", "--quiet", held, sha, "--", *CODE)[0] == 0:   # 程式與已 --rollback 的版本相同（只改文件／scripts 不算）→ 不裝回
        return f"SKIP {sha[:9]} 與已被 --rollback 的版本程式相同，等有程式修正的 main 版本"
    if cur and ancestor(sha, cur):
        return f"SKIP 已部署 {cur[:9]}，不降版"
    inside = set(ctx.git("rev-list", sha, timeout=300)[1].split())
    ids = set((stamp.get("tasks") or "").split()) | {k for h, c, k in main_merges.merges(ctx) if c == "task" and h in inside}
    return " ".join(["GO", sha, run, *sorted(ids)])


def main(argv):
    if len(argv) != 4 or argv[0] != "--root" or argv[2] != "--state":
        print("用法：deploy_main.py --root R --state <dir>", file=sys.stderr)
        return 2
    r = plan(L.Ctx(argv[1]), argv[3])
    print(r)
    return 1 if r.startswith("FAIL") else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
