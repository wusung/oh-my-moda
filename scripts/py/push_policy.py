#!/usr/bin/env -S python3 -I
"""推 main 前的敏感路徑檢查（使用者 2026-12-09 核准；push-remote.sh 一般模式一行呼叫）。

範圍：merge-base(<base>, <head>)..<head> 的淨改動（pr_policy.diff_entries：--no-renames，改名的新舊路徑、符號連結都算），
  base＝refs/remotes/origin/main。已在 origin 上的 commit 不在範圍內：使用者在 GitHub 合併 PR 後本機同步（含同步產生的
  merge commit）再推送，淨改動只剩本機新增的部分，不受影響。
分級：pr_policy push 類別（2026-12-12 起 batch／task／fix／pr 的 user-merge 只剩資源類／策略面，但推 main 仍維持原敏感清單：
  user-merge 清單＋PUSH_ONLY_*（.claude/**、scripts/py/**、lib-*.sh、pr-*.sh、pump.sh、push-remote.sh 等、tasks/coordinator.md），
  這些路徑須走 PR（review 後由 platform 合併；策略面由使用者合併），不得直接推 main）。不用 pr 類別：pr 類別另把程式碼判 user-merge。
  例外（DOC_EXEMPT）：文件樹（handoff/、docs/、oh-my-moda/docs/）底下的 .md 不套「憑證相關檔名」：REQ 文件常以 token／key 命名
  （REQ-015-max-tokens、REQ-078-keybindings、REQ-181-apikey-helper），內容另由 push-remote.sh 的 gitleaks 掃描。
  2026-12-09 實測：origin/main 最近 793 個 first-parent commit，交接單、批次報告、QA、驗收、release、changelog 類皆不命中；
  patrol.log 中 45 個實際推送範圍，命中者都含直接推到 main 的 skill／腳本／CI／AGENTS.md 改動（現在須走 PR），
  REQ-181-apikey-helper.md 原本誤中檔名規則，已以 DOC_EXEMPT 排除。
  例外（ACCEPT_EXEMPT，2026-12-23 PUSH-POLICY-acceptance-name）：驗收腳本樹 oh-my-moda/tests/acceptance/ 底下的 .sh／.py 不套
  「憑證相關檔名」：qa 依流程直接在 main commit 驗收腳本，SA-210-tokens.sh（測進度列 token 數）擋住所有人推 main。
  其他原因照擋；符號連結的原因是「符號連結」，不適用例外；內容另由 push-remote.sh 的 gitleaks 掃描。

pre-commit（--staged，2026-12-23）：主 tree 在 main 上 commit 時，對「本次暫存改動、且與 origin/main 版本不同」的路徑跑同一套分級，
  提交當下就擋，不等推送失敗。不在 main、或沒有 refs/remotes/origin/main → 不檢查（exit 0）。
  只算與 origin/main 不同的路徑：同步 origin（含解衝突的 merge commit）帶進來的檔案與 origin 相同，不會被擋。
  OK／不檢查時不印；DENY 時同下列輸出（呼叫端導到 stderr）並加處理方式一行，exit 1；git 失敗 exit 2。

用法：push_policy.py [--repo <path>] <base> <head>｜push_policy.py [--repo <path>] --staged
輸出：命中時每個路徑一行 `SENSITIVE <路徑>\t<原因>`；
最後一行：`PUSHPOLICY OK <路徑數>`（exit 0）｜`PUSHPOLICY DENY 敏感路徑須走 PR，由使用者合併：<命中數> 個（<前 5 個，以「、」分隔>）`（exit 1）｜
  `PUSHPOLICY ERROR <原因>`（exit 2；git 失敗不當成空範圍）
"""
import argparse
import os
import subprocess
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄：同目錄的 pr_policy
import pr_policy  # noqa: E402

KIND = "push"
ORIGIN = "refs/remotes/origin/main"
EMPTY_TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904"   # 第一個 commit 前沒有 HEAD
DOC_TREES = ("handoff/", "docs/", "oh-my-moda/docs/")
ACCEPT_TREE = "oh-my-moda/tests/acceptance/"
SECRET_NAME_REASON = pr_policy.SECRET_NAME_REASON


def doc_exempt(path, why):
    """文件樹的 .md、驗收腳本樹的 .sh／.py 不套檔名規則（其他原因照擋；符號連結的原因不同，不適用）。"""
    if why != SECRET_NAME_REASON:
        return False
    return path.endswith(".md") and path.startswith(DOC_TREES) or path.endswith((".sh", ".py")) and path.startswith(ACCEPT_TREE)


def check(repo, base, head):
    """→ (路徑數, [(命中路徑, 原因)])；git 失敗 → pr_policy.PolicyError。"""
    entries = pr_policy.diff_entries(repo, base, head)
    _, hits = pr_policy.classify_entries(entries, KIND)
    links = {p for p, _, lk in entries if lk}
    reasons = [(p, pr_policy.sensitive_reason(p, KIND, link=p in links)) for p in hits]
    return len(entries), [(p, why) for p, why in reasons if not doc_exempt(p, why)]


def _git(repo, *a):
    try:
        p = subprocess.run(["git", "-C", repo, "-c", "core.quotePath=false", *a], capture_output=True, timeout=120, check=False)
    except (OSError, subprocess.TimeoutExpired) as e:
        raise pr_policy.PolicyError(f"git {a[0]}：{e}") from e
    return p.returncode, p.stdout


def staged_entries(repo):
    """pre-commit 範圍：[(路徑, 狀態, 是否符號連結)]；不在 main 或沒有 origin/main → None。git 失敗 → PolicyError。"""
    rc, ref = _git(repo, "symbolic-ref", "-q", "HEAD")
    if rc or ref.decode().strip() != "refs/heads/main" or _git(repo, "rev-parse", "-q", "--verify", ORIGIN)[0]:
        return None
    base = "HEAD" if _git(repo, "rev-parse", "-q", "--verify", "HEAD")[0] == 0 else EMPTY_TREE
    rc, mine = _git(repo, "diff", "--cached", "-z", "--name-only", "--no-renames", base)
    rc2, raw = _git(repo, "diff", "--cached", "-z", "--raw", "--no-renames", "--no-abbrev", ORIGIN)
    if rc or rc2:
        raise pr_policy.PolicyError("git diff --cached 失敗")
    mine = set(mine.decode("utf-8", "replace").split("\0")) - {""}
    f, out = raw.split(b"\0"), []
    for i in range(0, len(f) - 1, 2):
        meta = f[i].decode(errors="replace").lstrip(":").split()
        path = f[i + 1].decode("utf-8", "replace")
        if len(meta) >= 5 and path in mine:
            st = meta[4][:1]
            out.append((path, st, st != "D" and pr_policy.LINK_MODE in (meta[0], meta[1])))
    return out


def staged_check(repo):
    entries = staged_entries(repo)
    if entries is None:
        return 0, []
    _, hits = pr_policy.classify_entries(entries, KIND)
    links = {p for p, _, lk in entries if lk}
    reasons = [(p, pr_policy.sensitive_reason(p, KIND, link=p in links)) for p in hits]
    return len(entries), [(p, why) for p, why in reasons if not doc_exempt(p, why)]


def main(argv, out=sys.stdout):
    ap = argparse.ArgumentParser(prog="push_policy.py")
    ap.add_argument("--repo", default=".")
    ap.add_argument("--staged", action="store_true", help="pre-commit：主 tree main 的暫存改動")
    ap.add_argument("base", nargs="?")
    ap.add_argument("head", nargs="?")
    a = ap.parse_args(argv)
    if not a.staged and not (a.base and a.head):
        ap.error("需要 <base> <head> 或 --staged")
    try:
        n, hits = staged_check(a.repo) if a.staged else check(a.repo, a.base, a.head)
    except pr_policy.PolicyError as e:
        print(f"PUSHPOLICY ERROR {e}", file=out)
        return 2
    for p, why in hits:
        print(f"SENSITIVE {p}\t{why}", file=out)
    if hits and a.staged:
        print("pre-commit: 這些路徑直接 commit 到 main 會在推送時被 push_policy 擋下（main 推不出去，擋住所有人）。"
              "處理：git restore --staged <檔案>，改走 pr/<slug> 分支以 pr-open.sh 開 PR；不得 --no-verify", file=out)
    if hits:
        print(f"PUSHPOLICY DENY 敏感路徑須走 PR，由使用者合併：{len(hits)} 個（{pr_policy.summary([p for p, _ in hits], 5)}）", file=out)
        return 1
    if not a.staged:
        print(f"PUSHPOLICY OK {n}", file=out)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
