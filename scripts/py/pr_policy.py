#!/usr/bin/env -S python3 -I
"""PR 合併分級（user-merge 清單的正本）。

使用者 2026-12-12：「讓 platform 合併吧！ 開放自動合併。 只有遇到資源類/策略面才需要由我處理」
  （取代 2026-12-09「作者、審查者、合併者分開，合併只由推進器背景程序執行」與 2026-12-10 task／fix 白名單）。
原則：作者（swe／coordinator／platform 批次）開 PR，review tab（review-start.sh）判定，platform 合併。review PASS 後：
  auto       → 推進器推 platform 執行 scripts/pr-merge.sh <分支>（以 merge commit 合併；所有閘門都在腳本內）；
  user-merge → 只審不合：pr-merge.sh 回 `PR WAIT … user-merge（敏感路徑：…）`，等使用者在 GitHub 按 Merge
               （只能選 Create a merge commit）。只限資源類／策略面。

範圍：PR diff＝merge-base(<base>, <head>)..<head>，`git diff --no-renames`（改名的舊路徑與新路徑都檢查）。
user-merge（所有類別 batch／pr／task／fix；任何一個路徑命中下列任一項）：
  - 防護／權限／CI 策略：`.github/**`、`scripts/hooks/**`、`scripts/git-hooks/**`、任何層級的 `.claude/settings*.json`
    （2026-12-16：pr/* 改 `.github/**`、`scripts/hooks/**`、`scripts/git-hooks/**`、本檔 → 流程自動合併〔review PASS＋CI〕；`.claude/settings*.json` 仍 user-merge）
  - 合併策略本身：`scripts/py/pr_policy.py`（本檔）
  - 產品原則／規則文件：任何層級的 `AGENTS.md`、`CLAUDE.md`
  - 資源上限：`scripts/cargo-limit.sh`（Rust 編譯同時最多 2 個）；建置設定 `oh-my-moda/.cargo/**`、`oh-my-moda/rust-toolchain.toml`
    （git-guard 同列為受保護的建置設定；原 2026-12-09 USER 清單保留這兩項）
  - 任何層級的 `.gitattributes`、`.gitmodules`
  - 檔名（basename，不分大小寫的子字串）含 secret｜token｜credential｜key（`monkey.sh` 也算：寧可誤判成 user-merge，不漏）；
    例外：task／fix 的 *.rs 原始碼與 oh-my-moda/docs/requirements|acceptance/*.md（max_tokens.rs、keys.rs、REQ-015-max-tokens.md；內容由 CI gitleaks 掃，2026-12-16 #164）
  - 符號連結（mode 120000）新增、變更或改型（刪除不算）
  - 只對 pr/*：程式碼（任何層級的 crates/、Cargo.toml、Cargo.lock、*.rs；is_code_path）——pr-open.sh 拒絕推送、pr-land.sh FAIL，
    程式碼只走 task PR；本檔把它判 user-merge 是最後一道防線。
  - 只對 task／fix：basename next.md／changelog.md（出版文件只由 PM 寫）。
  fix 另有 merge-guard 規則 4（不得改 .github/、scripts/，單檔 ≤300 行），由 task_guard.py 擋，與分級無關。
其餘 → auto（含 scripts/py/**（本檔除外）、scripts/*.sh、lib-*.sh、pr-*.sh、pump.sh、.claude/skills/**、tasks/**、handoff/**、docs/**、README）。
空 diff → auto（沒有改動可合；由 review 判斷）。

類別 push（push_policy.py：推 main 前的檢查，不是合併分級）：上列清單＋原 2026-12-09 的「須走 PR」清單（PUSH_ONLY_*：`.claude/**`、
  `scripts/py/**`、`scripts/lib-*.sh`、`scripts/pr-*.sh`、pump.sh、ci-result.sh、review-start.sh、push-remote.sh、merge-guard.sh、
  `tasks/coordinator.md`）。理由：2026-12-12 放寬的是「review PASS 後誰合併」，不是「流程腳本可不經 review 直接推 main」。

path_class（pr-open.sh／pr-land.sh 經 lib-roles.sh pr_path_class 一行呼叫）：
  stdin 為 NUL 分隔路徑 → 每行「CODE<TAB>路徑」（is_code_path）或「USER<TAB>路徑」（上列路徑型 user-merge 清單；pr-land 的 REQUIRES-USER）；
  其他沒有輸出。2026-12-12 起 USER 與分級同一份清單（舊 USER_GLOBS／白名單外一律 USER 已移除）。

用法：pr_policy.py classify --kind batch|pr|task|fix|push [--repo <path>] [--rs <Rust workspace 目錄>] <base> <head>
      pr_policy.py path-class [--rs <Rust workspace 目錄>] < NUL 分隔路徑
  最後一行：`POLICY auto` | `POLICY user-merge <命中數> <前 3 個路徑，以「、」分隔>` | `POLICY ERROR <原因>`（exit 2）
"""
import argparse
import fnmatch
import re
import subprocess
import sys

POLICY_PREFIXES = (
    (".github/", "防護／CI"), ("scripts/hooks/", "防護／CI"), ("scripts/git-hooks/", "防護／CI"),
    ("oh-my-moda/.cargo/", "建置設定／資源"),   # git-guard 同列為受保護的建置設定（build.jobs 等資源設定）
)
# pr/*（coordinator 流程 PR，review agent PASS＋CI 通過才合併）改由流程自動合併的類別（使用者 2026-12-16：「可以改善讓流程自動處理通過嗎？」）；
# task／fix 碰到仍 user-merge（swe 不得改防護）。資源上限、.claude 設定（權限）、規則文件、憑證檔名、符號連結、git 屬性仍一律 user-merge。
SPEC_DOC_PREFIXES = ("oh-my-moda/docs/requirements/", "oh-my-moda/docs/acceptance/")   # 需求／驗收文件（REQ-015-max-tokens.md）
PR_AUTO_REASONS = frozenset({"防護／CI", "合併策略（pr_policy.py）"})
POLICY_FILES = {"scripts/py/pr_policy.py": "合併策略（pr_policy.py）", "scripts/cargo-limit.sh": "資源上限（cargo-limit.sh）",
                "oh-my-moda/rust-toolchain.toml": "建置設定／資源"}
# 類別 push 另加（原 2026-12-09 敏感清單；推 main 須走 PR，合併改由 platform）
PUSH_ONLY_PREFIXES = (".claude/", "scripts/py/")
PUSH_ONLY_GLOBS = ("scripts/lib-*.sh", "scripts/pr-*.sh")   # fnmatch（* 可跨 /）
PUSH_ONLY_FILES = frozenset({
    "scripts/pump.sh", "scripts/ci-result.sh", "scripts/review-start.sh", "scripts/push-remote.sh", "scripts/merge-guard.sh",
    "tasks/coordinator.md",
})
RE_SETTINGS = re.compile(r"(^|/)\.claude/settings[^/]*\.json$")
RE_RULE_DOC = re.compile(r"(^|/)(AGENTS|CLAUDE)\.md$")
RE_GIT_META = re.compile(r"(^|/)\.git(attributes|modules)$")
RE_SECRET_NAME = re.compile(r"secret|token|credential|key", re.IGNORECASE)   # 子字串、不分大小寫：寧可誤判 user-merge 也不漏
SECRET_NAME_REASON = "憑證相關檔名"
LINK_MODE = "120000"
DEFAULT_RS = "oh-my-moda"
KINDS = ("batch", "pr", "task", "fix", "push")
RE_RELEASE_DOC = re.compile(r"(^|/)(next|changelog)\.md$", re.IGNORECASE)


def is_code_path(path):
    """程式碼（只走 swe → 合併單 → platform 批次）：任何層級的 crates/、任何 Cargo.toml／Cargo.lock、任何 *.rs（含 build.rs）。
    唯一正本（2026-12-09 收斂）：path_class 呼叫本函式；原 lib-batch.sh bash 版已無呼叫端而刪除（codemod.py 與 edit-guard 於 2026-12-10 移除）。"""
    return path.startswith("crates/") or "/crates/" in path or path.endswith(("Cargo.toml", "Cargo.lock", ".rs"))


def policy_path_reason(path):
    """路徑型的 user-merge 清單（不含符號連結、檔名規則）：命中 → 原因；否則 None。path_class 的 USER 也用它。"""
    for pre, why in POLICY_PREFIXES:
        if path.startswith(pre):
            return why
    if path in POLICY_FILES:
        return POLICY_FILES[path]
    if RE_SETTINGS.search(path):
        return ".claude 設定"
    if RE_RULE_DOC.search(path):
        return "規則文件"
    if RE_GIT_META.search(path):
        return "git 屬性／子模組"
    return None


def path_class(path, rs=DEFAULT_RS):
    """CODE｜USER｜None。rs 保留給呼叫端相容（2026-12-12 起 USER＝policy_path_reason，不再依 Rust workspace 目錄判定）。"""
    if is_code_path(path):
        return "CODE"
    why = policy_path_reason(path)   # 呼叫端只有 pr-open.sh／pr-land.sh（pr/*）：PR_AUTO_REASONS 不算 USER
    return "USER" if why and why not in PR_AUTO_REASONS else None


def diff_base(git_ok):
    """PR diff 的 base：有 refs/remotes/origin/main 用它，否則 main（pr_merge／review_start／pr_lib 共用）。
    git_ok：callable(*args) → bool（git 指令 exit 0）。"""
    return "refs/remotes/origin/main" if git_ok("rev-parse", "-q", "--verify", "refs/remotes/origin/main") else "main"


def sensitive_reason(path, kind, rs=DEFAULT_RS, link=False):
    """命中 → 原因字串；否則 None。link：此路徑在 diff 中是符號連結（新增／變更／改型）。"""
    if link:
        return "符號連結（mode 120000）"
    why = policy_path_reason(path)
    if why and not (kind == "pr" and why in PR_AUTO_REASONS):
        return why
    if RE_SECRET_NAME.search(path.rsplit("/", 1)[-1]) and not (kind in ("task", "fix") and (path.endswith(".rs") or path.startswith(SPEC_DOC_PREFIXES) and path.endswith(".md"))):
        return SECRET_NAME_REASON   # task／fix 的 .rs 原始碼與 .md 文件不算（2026-12-16 #164 max_tokens.rs、REQ-015-max-tokens.md 被判 user-merge 卡住；內容由 CI gitleaks 掃）
    if kind == "push" and (path.startswith(PUSH_ONLY_PREFIXES) or path in PUSH_ONLY_FILES
                           or any(fnmatch.fnmatchcase(path, g) for g in PUSH_ONLY_GLOBS)):
        return "流程腳本／規則（須走 PR）"
    if kind == "pr" and is_code_path(path):
        return "程式碼（pr/* 不得含程式碼，應走 task PR）"
    if kind in ("task", "fix") and RE_RELEASE_DOC.search(path):
        return "出版文件（next.md／changelog.md 只由 PM 寫）"
    return None


def classify_paths(paths, kind, rs=DEFAULT_RS, links=()):
    """paths：可迭代的 repo 相對路徑 → ("auto"|"user-merge", [命中路徑，依輸入順序去重])。links：符號連結改動的路徑集合。"""
    if kind not in KINDS:
        raise ValueError(f"kind 須為 batch、pr、task、fix 或 push：{kind}")
    links = set(links)
    hits, seen = [], set()
    for p in paths:
        if p and p not in seen and sensitive_reason(p, kind, rs, p in links):
            seen.add(p)
            hits.append(p)
    return ("user-merge" if hits else "auto"), hits


class PolicyError(Exception):
    pass


def diff_entries(repo, base, head):
    """merge-base(base, head)..head 的改動：[(路徑, 狀態字母, 是否符號連結)]。
    git diff -z --raw --no-renames（NUL 分隔：含空白的路徑不會被拆開；core.quotePath=false）；git 失敗 → PolicyError（不當成空 diff）。"""
    def git(*a):
        try:
            p = subprocess.run(["git", "-C", repo, "-c", "core.quotePath=false", *a], capture_output=True, timeout=120, check=False)
        except (OSError, subprocess.TimeoutExpired) as e:
            raise PolicyError(f"git {a[0]}：{e}") from e
        if p.returncode:
            raise PolicyError(f"git {' '.join(a[:2])} 失敗：{p.stderr.decode(errors='replace').strip()[-200:]}")
        return p.stdout
    mb = git("merge-base", base, head).decode().strip()
    f = git("diff", "-z", "--raw", "--no-renames", "--no-abbrev", mb, head).split(b"\0")
    out = []
    for i in range(0, len(f) - 1, 2):
        meta = f[i].decode(errors="replace").lstrip(":").split()
        if len(meta) < 5:
            raise PolicyError(f"無法解析 git diff --raw：{f[i][:80]!r}")
        st = meta[4][:1]
        out.append((f[i + 1].decode("utf-8", errors="replace"), st, st != "D" and LINK_MODE in (meta[0], meta[1])))
    return out


def diff_paths(repo, base, head):
    return [p for p, _, _ in diff_entries(repo, base, head)]


def classify_entries(entries, kind, rs=DEFAULT_RS):
    return classify_paths([p for p, _, _ in entries], kind, rs, {p for p, _, lk in entries if lk})


def classify(repo, base, head, kind, rs=DEFAULT_RS):
    return classify_entries(diff_entries(repo, base, head), kind, rs)


def summary(hits, k=3):
    return "、".join(hits[:k]) + ("…" if len(hits) > k else "")


def main(argv):
    ap = argparse.ArgumentParser(prog="pr_policy.py")
    sub = ap.add_subparsers(dest="cmd", required=True)
    pc = sub.add_parser("path-class")
    pc.add_argument("--rs", default=DEFAULT_RS)
    c = sub.add_parser("classify")
    c.add_argument("--rs", default=DEFAULT_RS)
    c.add_argument("--kind", choices=KINDS, required=True)
    c.add_argument("--repo", default=".")
    c.add_argument("base")
    c.add_argument("head")
    a = ap.parse_args(argv)
    if a.cmd == "path-class":
        for raw in sys.stdin.buffer.read().split(b"\0"):
            p = raw.decode("utf-8", errors="replace")
            c = path_class(p, a.rs) if p else None
            if c:
                sys.stdout.write(f"{c}\t{p}\n")
        return 0
    try:
        cls, hits = classify(a.repo, a.base, a.head, a.kind, a.rs)
    except PolicyError as e:
        print(f"POLICY ERROR {e}")
        return 2
    print(f"POLICY user-merge {len(hits)} {summary(hits)}" if hits else "POLICY auto")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
