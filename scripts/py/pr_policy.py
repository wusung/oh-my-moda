#!/usr/bin/env -S python3 -I
"""PR 合併分級（敏感路徑清單的正本；使用者 2026-12-09 核准）。

原則：作者、審查者、合併者分開。review tab（review-start.sh）判定 PASS 後，
  auto       → scripts/pr-merge.sh 以 merge commit 合併；
  user-merge → 只審不合：pr-merge.sh 回 `PR WAIT … user-merge（敏感路徑：…）`，等使用者在 GitHub 按 Merge
               （只能選 Create a merge commit）。
批次 PR（batch-*）、coordinator 的 pr/* PR 套用下列敏感清單；pr 另加 README／path_class。
類別 task（swe 的 <TaskID>-…）與 fix（出版線修正分支 RELEASE-v*／REGRESS-*／INTEGRATE-*／FIX-*／DEVELOP-*）改用白名單（2026-12-10 A1／C1）：
  先套敏感清單；未命中者只有 `oh-my-moda/crates/**`、`oh-my-moda/Cargo.toml`、`oh-my-moda/Cargo.lock`、`oh-my-moda/docs/**`
  （basename next.md／changelog.md 除外：出版文件只由 PM 寫）是 auto，其他一律 user-merge（例：scripts/release.sh、scripts/ci-changes.sh、
  docs/releases/next.md、根目錄 README）。fix 與 task 同一份白名單（理由：fix 的合併前檢查另有 merge-guard 規則 4——不得改 .github/、scripts/、
  單檔變動 ≤300 行——白名單內的程式碼修正與 task PR 風險相同；一律 user-merge 會讓每個出版阻斷修正都卡在使用者手動合併，違反出版 cadence）。

範圍：PR diff＝merge-base(<base>, <head>)..<head>，`git diff --no-renames`（改名的舊路徑與新路徑都檢查）。
任何一個路徑命中下列任一項 → user-merge（pr/* 與批次都適用；2026-12-09 五方審查補漏）：
  - `.github/**`（含 workflows）、`.claude/**`（settings、skills 都是 agent 的行為規則）
  - `scripts/hooks/**`、`scripts/git-hooks/**`、`scripts/py/**`（流程腳本與合併閘 pr_merge／pr_lib／review_start／本檔）
  - `scripts/lib-*.sh`、`scripts/pr-*.sh`、`scripts/pump.sh`、`scripts/ci-result.sh`、`scripts/review-start.sh`、
    `scripts/push-remote.sh`、`scripts/merge-guard.sh`
  - 任何層級的 `.gitattributes`、`.gitmodules`、`.claude/settings*.json`
  - 規則文件：任何層級的 `AGENTS.md`、`CLAUDE.md`，以及 `tasks/coordinator.md`
  - 檔名（basename，不分大小寫的子字串）含 secret｜token｜credential｜key（`monkey.sh` 也算：寧可誤判成 user-merge，不漏）
  - 符號連結（mode 120000）新增、變更或改型（刪除不算）
  - 只對 pr/*：任何層級的 `README*`（對外文件），以及既有非批次 PR 路徑分類 path_class（原 lib-roles.sh pr_path_class，
    2026-12-09 收斂到本檔、語意不變）有輸出者——
    CODE（程式碼：任何層級的 crates/、Cargo.toml、Cargo.lock、*.rs；is_code_path，codemod.py 也引用本函式）：pr-open.sh 拒絕推送、pr-land.sh FAIL，
      程式碼只走 task PR（回退時走批次）；本檔把它判 user-merge 是最後一道防線（萬一有含程式碼的 pr/* PR，review PASS 也不自動合併）；
    USER（pr-land.sh 的 REQUIRES-USER：hooks、CI、lib-*.sh、push-remote、pr-*.sh、pump.sh、settings、建置與出版腳本、
      Rust workspace、白名單外的一切，例如根目錄 README.md、handoff/）。也就是 pr/* 的 user-merge＝README ∪ CODE ∪ REQUIRES-USER ∪ 上列清單。
其餘 → auto。空 diff → auto（沒有改動可合；由 review 判斷）。

path_class（pr-open.sh／pr-land.sh 經 lib-roles.sh pr_path_class 一行呼叫）：
  stdin 為 NUL 分隔路徑 → 每行「CODE<TAB>路徑」或「USER<TAB>路徑」；白名單（scripts/ 其餘、.claude/skills/、tasks/、docs/、AGENTS.md）沒有輸出。
  比對沿用 bash case 的 glob 語意（* 可跨 /）。

用法：pr_policy.py classify --kind batch|pr|task|fix [--repo <path>] [--rs <Rust workspace 目錄>] <base> <head>
      pr_policy.py path-class [--rs <Rust workspace 目錄>] < NUL 分隔路徑
  最後一行：`POLICY auto` | `POLICY user-merge <命中數> <前 3 個路徑，以「、」分隔>` | `POLICY ERROR <原因>`（exit 2）
"""
import argparse
import fnmatch
import re
import subprocess
import sys

SENSITIVE_PREFIXES = (
    (".github/", "防護／CI"), (".claude/", ".claude 設定與 skill"),
    ("scripts/hooks/", "防護／CI"), ("scripts/git-hooks/", "防護／CI"), ("scripts/py/", "流程腳本／合併閘（Python）"),
)
SENSITIVE_GLOBS = ("scripts/lib-*.sh", "scripts/pr-*.sh")   # fnmatch（* 可跨 /）
SENSITIVE_FILES = frozenset({
    "scripts/pump.sh", "scripts/ci-result.sh", "scripts/review-start.sh", "scripts/push-remote.sh", "scripts/merge-guard.sh",
})
RULE_FILES = frozenset({"tasks/coordinator.md"})
RE_SETTINGS = re.compile(r"(^|/)\.claude/settings[^/]*\.json$")
RE_RULE_DOC = re.compile(r"(^|/)(AGENTS|CLAUDE)\.md$")
RE_GIT_META = re.compile(r"(^|/)\.git(attributes|modules)$")
RE_SECRET_NAME = re.compile(r"secret|token|credential|key", re.IGNORECASE)   # 子字串、不分大小寫：寧可誤判 user-merge 也不漏
RE_README = re.compile(r"^README", re.IGNORECASE)
LINK_MODE = "120000"
DEFAULT_RS = "oh-my-moda"
KINDS = ("batch", "pr", "task", "fix")   # task／fix：敏感清單＋白名單（task_whitelisted）；sensitive_reason 只對 pr 加 README／path_class
TASK_AUTO_FILES = frozenset({f"{DEFAULT_RS}/Cargo.toml", f"{DEFAULT_RS}/Cargo.lock"})
TASK_AUTO_PREFIXES = (f"{DEFAULT_RS}/crates/", f"{DEFAULT_RS}/docs/")
RE_TASK_AUTO_EXCLUDE = re.compile(r"(^|/)(next|changelog)\.md$", re.IGNORECASE)
USER_GLOBS = ("scripts/hooks/*", "scripts/git-hooks/*", ".github/*", "scripts/lib-roles.sh", "scripts/lib-hook.sh", "scripts/lib-batch.sh",
              "scripts/push-remote.sh", "scripts/pr-*.sh", "scripts/pump.sh", ".claude/settings*.json", "scripts/cargo-limit.sh",
              "scripts/release.sh", "scripts/deploy-ommd.sh", "scripts/ci-rust-toolchain.sh")
WHITELIST_GLOBS = ("scripts/*", ".claude/skills/*", "tasks/*", "docs/*", "AGENTS.md")


def is_code_path(path):
    """程式碼（只走 swe → 合併單 → platform 批次）：任何層級的 crates/、任何 Cargo.toml／Cargo.lock、任何 *.rs（含 build.rs）。
    唯一正本（2026-12-09 收斂）：codemod.py 主 tree 程式碼防護與 path_class 都呼叫本函式；原 lib-batch.sh bash 版已無呼叫端而刪除。"""
    return path.startswith("crates/") or "/crates/" in path or path.endswith(("Cargo.toml", "Cargo.lock", ".rs"))


def task_whitelisted(path):
    """task／fix 可自動合併的路徑（白名單）。"""
    return (path in TASK_AUTO_FILES or path.startswith(TASK_AUTO_PREFIXES)) and not RE_TASK_AUTO_EXCLUDE.search(path)


def path_class(path, rs=DEFAULT_RS):
    """CODE｜USER｜None（白名單）。語意同原 lib-roles.sh pr_path_class。"""
    if is_code_path(path):
        return "CODE"
    if any(fnmatch.fnmatchcase(path, g) for g in USER_GLOBS + (f"{rs}/*",)):
        return "USER"
    if any(fnmatch.fnmatchcase(path, g) for g in WHITELIST_GLOBS):
        return None
    return "USER"


def diff_base(git_ok):
    """PR diff 的 base：有 refs/remotes/origin/main 用它，否則 main（pr_merge／review_start／pr_lib 共用）。
    git_ok：callable(*args) → bool（git 指令 exit 0）。"""
    return "refs/remotes/origin/main" if git_ok("rev-parse", "-q", "--verify", "refs/remotes/origin/main") else "main"


def sensitive_reason(path, kind, rs=DEFAULT_RS, link=False):
    """命中 → 原因字串；否則 None。link：此路徑在 diff 中是符號連結（新增／變更／改型）。"""
    if link:
        return "符號連結（mode 120000）"
    for pre, why in SENSITIVE_PREFIXES:
        if path.startswith(pre):
            return why
    if path in SENSITIVE_FILES or any(fnmatch.fnmatchcase(path, g) for g in SENSITIVE_GLOBS):
        return "合併閘／推送／流程腳本"
    if RE_SETTINGS.search(path):
        return ".claude 設定"
    if RE_RULE_DOC.search(path) or path in RULE_FILES:
        return "規則文件"
    if RE_GIT_META.search(path):
        return "git 屬性／子模組"
    if RE_SECRET_NAME.search(path.rsplit("/", 1)[-1]):
        return "憑證相關檔名"
    if kind == "pr":
        if RE_README.match(path.rsplit("/", 1)[-1]):
            return "README（對外文件，由使用者把關）"
        c = path_class(path, rs)
        if c == "CODE":
            return "程式碼（pr/* 不得含程式碼，應走批次）"
        if c == "USER":
            return "REQUIRES-USER（path_class）"
    if kind in ("task", "fix") and not task_whitelisted(path):
        return "task／fix 白名單外（只有 oh-my-moda/crates、Cargo.toml、Cargo.lock、oh-my-moda/docs 可自動合併）"
    return None


def classify_paths(paths, kind, rs=DEFAULT_RS, links=()):
    """paths：可迭代的 repo 相對路徑 → ("auto"|"user-merge", [命中路徑，依輸入順序去重])。links：符號連結改動的路徑集合。"""
    if kind not in KINDS:
        raise ValueError(f"kind 須為 batch、pr、task 或 fix：{kind}")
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
