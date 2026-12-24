#!/usr/bin/env -S python3 -I
"""task PR 的合併前檢查（merge-guard.sh 規則 1、2、3、5 的 Python 版；PR-PER-TASK，使用者 2026-12-09）。

放在哪裡：pr_merge.py 的合併前檢查（--check 每輪、一般模式合併前都跑），不放 CI workflow。理由：
  1. 例外標記（`**純文件：** 是`、`**大量刪除：** <理由>`）寫在 PR 說明；GitHub 改說明不會重跑 CI，CI 端讀到的是舊說明，
     要等下一次 push 才生效；pr_merge 每輪重讀 PR 說明，改完即生效。
  2. 檢查失敗要寫 handoff/<TaskID>-verify-fail.md 交 swe-fix（與 review FAIL 同一條退回路徑）；CI job 只能留紅燈，還要另一支腳本轉交。
  3. 不改 .github/workflows（屬 user-merge 敏感路徑、要 actionlint），規則與單元測試都在本機 Python，沒有 runner 也能驗。
  CI 仍負責 build／test／lint／scripts-e2e（pr_merge.py 以 ci-result.sh --pr 判定）。
範圍：merge-base(<base>, <head>)..<head> 的淨改動（base＝refs/remotes/origin/main，同 PR diff）。
規則（任一不符 → FAIL，原因逐條列出）：
  1. crates/ 外的 .rs 有新增／修改（不會被編譯，等於沒實作；刪除殘留檔不算）——只認 <RS>/crates/ 與 <RS>/<RS>/crates/。
  2. <RS>/crates、<RS>/Cargo.toml、<RS>/Cargo.lock 完全沒有改動（程式碼任務沒有程式碼）；PR 說明有「**純文件：** 是」或「**純設定：** 是」→ 略過；
     改動全是文件（.md、docs/）或 CI／工具設定（CONFIG_GLOBS，repo 根目錄或 <RS>/ 底下）且至少一個設定檔 → 不需標記即略過
     （2026-12-20 MAIN-CI-fail-cd682be20296 PR #460 只改 deny.toml 須借用「純文件」標記；只改文件仍須標記）。
  3. <RS>/crates 淨刪除 > max_del（預設 150，環境 GUARD_MAX_DEL）且刪除行數 > 新增行數（疑似解衝突蓋掉他人程式碼）；
     PR 說明有「**大量刪除：** <理由>」（理由不可空白）→ 放行。
  4. 新增 bash 邏輯（scripts/py/bash_lint.py merge-base..head --brief 5）。
  5. 只對出版線修正分支（類別 fix，--fix；merge-guard.sh 規則 4 / lib-batch.sh fix_scope_check 的 Python 版，2026-12-10 C1）：
     改到 .github/ 或 scripts/，或非新增檔（diff-filter=M）單檔增刪 > fix_max（預設 300，環境 GUARD_FIX_MAX_LINES）→ FAIL（請拆單）。
  6. 淨新增內層 <RS>/docs/{notes,qa,test-reports,releases,batches}/ 的檔案（這五類只放外層 docs/；REFAC-docs 批 0，lead 2026-12-24；
     規則正本 inner_docs_guard.py，與 path-typo-guard、git pre-commit 同一份）。改既有內層檔、刪除不算。
路徑清單取自 pr_policy.diff_entries（與分級同一份 diff，-z 不怕空白檔名）；行數用 git diff --numstat。
用法：task_guard.py [--repo R] [--rs oh-my-moda] [--body-file F] [--fix] <base> <head>
輸出：失敗時每條一行 `- <原因>`；最後一行 `GUARD PASS <head> crates/ +<增> −<刪>`（exit 0）｜`GUARD FAIL <head> <第一條原因>`（exit 1）｜
  `GUARD ERROR <原因>`（exit 2；git 失敗不當成空 diff）
"""
import argparse
import fnmatch
import os
import re
import subprocess
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))
import inner_docs_guard  # noqa: E402
import pr_lib  # noqa: E402
import pr_policy  # noqa: E402

DEFAULT_RS = "oh-my-moda"
RE_DOC_ONLY, RE_CFG_ONLY, RE_BIG_DEL = pr_lib.RE_DOC_ONLY, pr_lib.RE_CFG_ONLY, pr_lib.RE_BIG_DEL   # 正本在 pr_lib（swe_facts.py 判「只改說明已修好」共用；2026-12-20）
# 規則 2 視同文件的 CI／工具設定（相對 repo 根目錄或 <RS>/；fnmatch 的 * 可跨 /）
CONFIG_GLOBS = ("deny.toml", ".github/*", "rustfmt.toml", ".rustfmt.toml", "clippy.toml", ".clippy.toml", ".cargo/config*", "rust-toolchain*")
BASH_LINT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "bash_lint.py")


class GuardError(Exception):
    pass


def _git(repo, *args):
    try:
        p = subprocess.run(["git", "-C", repo, "-c", "core.quotePath=false", *args], capture_output=True, text=True,
                           errors="replace", timeout=120, check=False)
    except (OSError, subprocess.TimeoutExpired) as e:
        raise GuardError(f"git {args[0]}：{e}") from e
    if p.returncode:
        raise GuardError(f"git {' '.join(args[:2])} 失敗：{(p.stderr.strip().splitlines() or ['?'])[-1][:200]}")
    return p.stdout


def numstat(repo, mb, head, opts=(), paths=()):
    """→ (新增, 刪除, [(增, 刪, 路徑)]，依刪除行數由大到小)；二進位檔（-）不計。"""
    add = dele = 0
    rows = []
    for line in _git(repo, "diff", "--no-renames", "--numstat", *opts, mb, head, "--", *paths).splitlines():
        f = line.split("\t", 2)
        if len(f) == 3 and f[0].isdigit() and f[1].isdigit():
            add, dele = add + int(f[0]), dele + int(f[1])
            rows.append((int(f[0]), int(f[1]), f[2]))
    return add, dele, sorted(rows, key=lambda r: r[1], reverse=True)


FIX_SCOPE = (".github/", "scripts/")


def is_config(path, rs=DEFAULT_RS):
    """CI／工具設定檔（CONFIG_GLOBS，repo 根目錄或 <RS>/ 底下）→ True。"""
    rel = path[len(rs) + 1:] if path.startswith(f"{rs}/") else path
    return any(fnmatch.fnmatchcase(rel, g) for g in CONFIG_GLOBS)


def is_doc(path):
    return path.endswith(".md") or path.startswith("docs/") or "/docs/" in path


def config_only(paths, rs=DEFAULT_RS):
    """改動全是文件或設定、且至少一個設定檔 → True（規則 2 不需標記）。"""
    return any(is_config(p, rs) for p in paths) and all(is_config(p, rs) or is_doc(p) for p in paths)


def _blob(repo, rev, path):
    """rev:path 的 blob id；不存在 → ""。"""
    r = subprocess.run(["git", "-C", repo, "rev-parse", "-q", "--verify", f"{rev}:{path}"], capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else ""


def check(repo, base, head, body="", rs=DEFAULT_RS, max_del=None, lint=True, fix=False, fix_max=None):
    """→ (失敗原因清單, 新增行數, 刪除行數)；git 失敗 → GuardError。fix：出版線修正分支，另檢查範圍（規則 5）。"""
    max_del = int(os.environ.get("GUARD_MAX_DEL") or 150) if max_del is None else max_del
    fix_max = int(os.environ.get("GUARD_FIX_MAX_LINES") or 300) if fix_max is None else fix_max
    body = body or ""
    mb = _git(repo, "merge-base", base, head).strip()
    try:
        entries = pr_policy.diff_entries(repo, mb, head)
    except pr_policy.PolicyError as e:
        raise GuardError(str(e)) from e
    fails = []
    crates = (f"{rs}/crates/", f"{rs}/{rs}/crates/")
    stray = [p for p, st, _ in entries if st != "D" and p.endswith(".rs") and not p.startswith(crates)]
    if stray:
        fails.append(f"crates/ 外的 .rs 有改動（不會被編譯）：{' '.join(stray[:5])}{' …' if len(stray) > 5 else ''}")
    code = [p for p, _, _ in entries if p.startswith(f"{rs}/crates/") or p in (f"{rs}/Cargo.toml", f"{rs}/Cargo.lock")]
    if not code and not (RE_DOC_ONLY.search(body) or RE_CFG_ONLY.search(body) or config_only([p for p, _, _ in entries], rs)):
        fails.append("crates/ 沒有任何改動（程式碼任務沒有程式碼）；純文件任務請在 PR 說明寫「**純文件：** 是」，純設定任務寫「**純設定：** 是」")
    # 交接單只在主 tree 維護（2026-12-15 #160 帶入 SA-175 交接單舊版，本機 main 與 origin 衝突 3.5 小時）：
    # 只擋與本機 main 現行內容不同的 handoff 檔（swe 併本機 main 帶進尚未推送的交接單 commit，內容相同不衝突）
    ho = [p for p, _, _ in entries if p.startswith("handoff/") and _blob(repo, head, p) != _blob(repo, "main", p)]
    if ho:
        fails.append(f"task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：{' '.join(ho[:5])}——請 git checkout <merge-base> -- handoff/ 還原後重推")
    inner = inner_docs_guard.new_inner_paths([p for p, st, _ in entries if st == "A"]) if rs == inner_docs_guard.RS else []
    if inner:
        fails.append(f"新增內層文件（{'、'.join(inner_docs_guard.DIRS)} 只放外層 docs/）：{' '.join(f'{a} → {b}' for a, b in inner[:5])}"
                     f"{' …' if len(inner) > 5 else ''}——請 git mv 到外層路徑後重推")
    add, dele, rows = numstat(repo, mb, head, paths=(f"{rs}/crates",))
    if dele > max_del and dele > add and not RE_BIG_DEL.search(body):
        top = " ".join(f"{p}(-{d})" for _, d, p in rows[:3])
        fails.append(f"crates/ 淨刪除 {dele} 行（新增 {add}）：{top}——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」")
    if fix:
        scope = [p for p, _, _ in entries if p.startswith(FIX_SCOPE)]
        if scope:
            fails.append(f"出版線修正分支範圍過大：改到 .github/ 或 scripts/：{' '.join(scope[:5])}——請拆單：本分支只留讓出版線恢復的最小修正，"
                         ".github/、scripts/ 與格式化另開任務走一般流程")
        big = [f"{p}(+{a} −{d})" for a, d, p in numstat(repo, mb, head, opts=("--diff-filter=M",))[2] if a + d > fix_max]
        if big:
            fails.append(f"出版線修正分支範圍過大：非新增檔單檔變動超過 {fix_max} 行（疑似 rustfmt 式整檔格式化）：{' '.join(big[:5])}——請拆單")
    if lint:
        try:
            p = subprocess.run([sys.executable, "-I", BASH_LINT, mb, head, "--repo", repo, "--brief", "5"], capture_output=True, text=True,
                               errors="replace", timeout=300, check=False)
        except (OSError, subprocess.TimeoutExpired) as e:
            raise GuardError(f"bash_lint：{e}") from e
        last = (p.stdout.strip().splitlines() or [""])[-1]
        if p.returncode == 1:
            fails.append(f"新增 bash 邏輯（scripts.md「撰寫新腳本：預設 Python」；bash_lint.py，前 5 筆）：{last}")
        elif p.returncode:
            raise GuardError(f"bash_lint 無法判定：{last[:200]}")
    return fails, add, dele


def main(argv, out=sys.stdout):
    ap = argparse.ArgumentParser(prog="task_guard.py")
    ap.add_argument("--repo", default=".")
    ap.add_argument("--rs", default=DEFAULT_RS)
    ap.add_argument("--body-file")
    ap.add_argument("--fix", action="store_true")
    ap.add_argument("base")
    ap.add_argument("head")
    a = ap.parse_args(argv)
    try:
        body = open(a.body_file, encoding="utf-8", errors="replace").read() if a.body_file else ""
        fails, add, dele = check(a.repo, a.base, a.head, body, a.rs, fix=a.fix)
    except (OSError, GuardError) as e:
        print(f"GUARD ERROR {e}", file=out)
        return 2
    if fails:
        for f in fails:
            print(f"- {f}", file=out)
        print(f"GUARD FAIL {a.head} {fails[0]}", file=out)
        return 1
    print(f"GUARD PASS {a.head} crates/ +{add} −{dele}", file=out)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
