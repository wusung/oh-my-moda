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

用法：push_policy.py [--repo <path>] <base> <head>
輸出：命中時每個路徑一行 `SENSITIVE <路徑>\t<原因>`；
最後一行：`PUSHPOLICY OK <路徑數>`（exit 0）｜`PUSHPOLICY DENY 敏感路徑須走 PR，由使用者合併：<命中數> 個（<前 5 個，以「、」分隔>）`（exit 1）｜
  `PUSHPOLICY ERROR <原因>`（exit 2；git 失敗不當成空範圍）
"""
import argparse
import os
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄：同目錄的 pr_policy
import pr_policy  # noqa: E402

KIND = "push"
DOC_TREES = ("handoff/", "docs/", "oh-my-moda/docs/")
SECRET_NAME_REASON = pr_policy.SECRET_NAME_REASON


def doc_exempt(path, why):
    """文件樹的 .md 不套檔名規則（其他原因照擋）。"""
    return why == SECRET_NAME_REASON and path.endswith(".md") and path.startswith(DOC_TREES)


def check(repo, base, head):
    """→ (路徑數, [(命中路徑, 原因)])；git 失敗 → pr_policy.PolicyError。"""
    entries = pr_policy.diff_entries(repo, base, head)
    _, hits = pr_policy.classify_entries(entries, KIND)
    links = {p for p, _, lk in entries if lk}
    reasons = [(p, pr_policy.sensitive_reason(p, KIND, link=p in links)) for p in hits]
    return len(entries), [(p, why) for p, why in reasons if not doc_exempt(p, why)]


def main(argv, out=sys.stdout):
    ap = argparse.ArgumentParser(prog="push_policy.py")
    ap.add_argument("--repo", default=".")
    ap.add_argument("base")
    ap.add_argument("head")
    a = ap.parse_args(argv)
    try:
        n, hits = check(a.repo, a.base, a.head)
    except pr_policy.PolicyError as e:
        print(f"PUSHPOLICY ERROR {e}", file=out)
        return 2
    for p, why in hits:
        print(f"SENSITIVE {p}\t{why}", file=out)
    if hits:
        print(f"PUSHPOLICY DENY 敏感路徑須走 PR，由使用者合併：{len(hits)} 個（{pr_policy.summary([p for p, _ in hits], 5)}）", file=out)
        return 1
    print(f"PUSHPOLICY OK {n}", file=out)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
