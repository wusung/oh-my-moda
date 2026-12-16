#!/usr/bin/env -S python3 -I
"""禁止新增 bash 邏輯的 lint（規則正本：.claude/skills/oh-my-moda-workflow/reference/scripts.md「撰寫新腳本：預設 Python」）。

用法：bash_lint.py <base> <head> [--repo <path>] [--brief <N>]
  檢查 base..head 之間、提交時間（committer date）>= 生效時間的非 merge commit，逐 commit 比
  `git diff --no-renames -U0 <c>^ <c> -- '*.sh'`。
  生效時間：常數 EFFECTIVE，環境變數 BASH_LINT_EFFECTIVE 可覆寫（ISO 8601，須含時區；測試用）。

merge commit 的處理：一律跳過（rev-list --no-merges），只看非 merge commit。
  理由：PR／批次的 merge commit 對第一親代的 diff 等於整支分支的淨改動，若檢查會把分支上已逐 commit
  檢查過的 bash 再算一次（而且會把生效前的 commit 內容算成生效後）；分支本身的 commit 都在 base..head
  範圍內、會被逐一檢查。代價：在 merge commit 解衝突時手動新增的 bash 不會被抓到（review 負責）。

違規（只看新增行）：
  function    新函式定義 `name() {`／`function name`
  tool        含 sed／awk／jq／perl（指令字）或 grep -P／--perl-regexp
  net         單一 .sh 檔在檢查範圍內淨增行（新增−刪除，不計空行、純註解、允許行）> NET_MAX
  new-file    新增 .sh 檔（新腳本應寫 Python）
  bash-ok     `# bash-ok:` 標記理由為空
允許：刪除；純註解／空行；呼叫 `python3 -I …scripts/py/…` 的行（同一行不得再接 sed／awk／jq／perl／grep -P）；行尾 `# bash-ok: <理由>` 的行（輸出 BASH-OK 行供審查）。
豁免路徑：scripts/hooks/、scripts/git-hooks/、scripts/tests/。

輸出：`VIOLATION <commit7> <檔案>:<行號> <類別> <內容前 80 字>`、`BASH-OK <commit7> <檔案>:<行號> <理由>`；
  最後一行 `BASH-LINT OK <檢查 commit 數>`（exit 0）| `BASH-LINT FAIL <違規數>`（exit 1）| `BASH-LINT ERROR <原因>`（exit 2）。
  --brief N：只印一行；FAIL 時為 `BASH-LINT FAIL <違規數> <前 N 筆違規，以「；」分隔>`（merge-guard 用）。
"""
import argparse
import datetime
import os
import re
import subprocess
import sys

EFFECTIVE = "2026-12-09T15:00:00+08:00"
NET_MAX = 5
EXEMPT_PREFIXES = ("scripts/hooks/", "scripts/git-hooks/", "scripts/tests/", "oh-my-moda/tests/acceptance/")   # 驗收腳本：ACCEPT-procedure-qa.md 規定 qa 產 <ID>.sh（2026-12-15）
EMPTY_TREE = "4b825dc642cb6eb9a060e54bf8d69288fbee4904"

RE_FUNC = re.compile(r"^\s*(function\s+[A-Za-z_][\w:.-]*|[A-Za-z_][\w:.-]*\s*\(\s*\)\s*(\{|\(|$))")
RE_TOOL = re.compile(r"(?<![\w.-])(sed|awk|jq|perl)(?=\s|$)|(?<![\w.-])grep\s+(?:[^|;&]*\s)?(-[A-Za-z]*P[A-Za-z]*|--perl-regexp)\b")
RE_PYCALL = re.compile(r"\bpython3\s+-I\s+\S*scripts/py/")
RE_BASHOK = re.compile(r"#\s*bash-ok:(.*)$")
RE_HUNK = re.compile(r"^@@ -\d+(?:,\d+)? \+(\d+)(?:,\d+)? @@")


class GitError(Exception):
    pass


def git(repo, *args):
    try:
        p = subprocess.run(["git", "-C", repo, "-c", "core.quotePath=false", *args], capture_output=True, text=True,
                           errors="replace", timeout=120, check=False)
    except (OSError, subprocess.TimeoutExpired) as e:
        raise GitError(f"git {args[0]}：{e}") from e
    if p.returncode != 0:
        msg = (p.stderr.strip().splitlines() or ["?"])[-1]
        raise GitError(f"git {' '.join(args[:2])} 失敗：{msg}")
    return p.stdout


def effective_epoch():
    raw = os.environ.get("BASH_LINT_EFFECTIVE") or EFFECTIVE
    try:
        t = datetime.datetime.fromisoformat(raw)
    except ValueError as e:
        raise GitError(f"生效時間格式錯誤：{raw}") from e
    if t.tzinfo is None:
        raise GitError(f"生效時間須含時區：{raw}")
    return int(t.timestamp())


def exempt(path):
    return path.startswith(EXEMPT_PREFIXES)


def is_comment_or_blank(s):
    t = s.strip()
    return not t or t.startswith("#")


def classify(line):
    """回傳 (類別或 None, bash-ok 理由或 None, 是否計入淨增)。"""
    if is_comment_or_blank(line):
        return None, None, False
    m = RE_BASHOK.search(line)
    if m:
        reason = m.group(1).strip()
        if not reason:
            return "bash-ok", None, True
        return None, reason, False
    if RE_FUNC.search(line):
        return "function", None, True
    if RE_TOOL.search(line):
        # 呼叫 scripts/py 的行也不得夾帶 sed／awk／jq／perl／grep -P（例：python … | sed …）
        return "tool", None, True
    if RE_PYCALL.search(line):
        return None, None, False
    return None, None, True


def parse_diff(text):
    """逐檔：{path: {"new": bool, "added": [(行號, 內容)], "deleted": [內容]}}。"""
    files = {}
    cur = None
    newno = 0
    in_hunk = False  # 檔頭（---／+++）只在第一個 @@ 之前解析：內容以「++ 」「-- 」開頭的行不會被誤認成檔頭
    for raw in text.split("\n"):
        if raw.startswith("diff --git "):
            cur = {"new": False, "deleted_file": False, "added": [], "deleted": [], "path": None}
            files[len(files)] = cur
            in_hunk = False
            continue
        if cur is None:
            continue
        if raw.startswith("@@"):
            m = RE_HUNK.match(raw)
            newno = int(m.group(1)) if m else 0
            in_hunk = True
        elif not in_hunk:
            if raw.startswith("new file mode"):
                cur["new"] = True
            elif raw.startswith("deleted file mode"):
                cur["deleted_file"] = True
            elif raw.startswith("+++ ") and raw[4:] != "/dev/null":
                cur["path"] = raw[6:] if raw.startswith("+++ b/") else raw[4:]
            elif raw.startswith("--- ") and raw[4:] != "/dev/null" and cur["path"] is None:
                cur["path"] = raw[6:] if raw.startswith("--- a/") else raw[4:]
        elif raw.startswith("+"):
            cur["added"].append((newno, raw[1:]))
            newno += 1
        elif raw.startswith("-"):
            cur["deleted"].append(raw[1:])
    return {f["path"]: f for f in files.values() if f["path"]}


def lint(repo, base, head):
    for ref in (base, head):
        try:
            git(repo, "rev-parse", "--verify", "-q", f"{ref}^{{commit}}")
        except GitError as e:
            raise GitError(f"無效的 commit：{ref}") from e
    eff = effective_epoch()
    log = git(repo, "log", "--no-merges", "--reverse", "--format=%H %ct %P", f"{base}..{head}")
    violations, oks, net, net_hit = [], [], {}, set()
    checked = 0
    for row in log.splitlines():
        parts = row.split()
        if len(parts) < 2:
            continue
        sha, ct, parents = parts[0], int(parts[1]), parts[2:]
        if ct < eff:
            continue
        checked += 1
        c7 = sha[:7]
        parent = parents[0] if parents else EMPTY_TREE
        diff = git(repo, "diff", "--no-renames", "--no-color", "--no-ext-diff", "-U0",
                   parent, sha, "--", "*.sh")
        for path, f in parse_diff(diff).items():
            if exempt(path) or f["deleted_file"]:
                continue
            if f["new"]:
                violations.append((c7, path, 1, "new-file", "新增 .sh 檔（新腳本請寫 Python：scripts/py/）"))
                continue
            delta = 0
            first = None
            for no, text in f["added"]:
                cat, reason, counts = classify(text)
                if reason is not None:
                    oks.append((c7, path, no, reason))
                if cat:
                    violations.append((c7, path, no, cat, text.strip()))
                if counts:
                    delta += 1
                    first = first if first is not None else no
            delta -= sum(1 for t in f["deleted"] if not is_comment_or_blank(t))
            net[path] = net.get(path, 0) + delta
            if net[path] > NET_MAX and path not in net_hit:
                net_hit.add(path)
                violations.append((c7, path, first or 0, "net", f"淨增 {net[path]} 行（上限 {NET_MAX}）"))
    return checked, violations, oks


def main(argv):
    ap = argparse.ArgumentParser(prog="bash_lint.py", add_help=True)
    ap.add_argument("base")
    ap.add_argument("head")
    ap.add_argument("--repo", default=".")
    ap.add_argument("--brief", type=int, default=0)
    a = ap.parse_args(argv)
    try:
        checked, violations, oks = lint(a.repo, a.base, a.head)
    except GitError as e:
        print(f"BASH-LINT ERROR {e}")
        return 2
    lines = [f"VIOLATION {c} {p}:{n} {cat} {t[:80]}" for c, p, n, cat, t in violations]
    if a.brief:
        if violations:
            print(f"BASH-LINT FAIL {len(violations)} " + "；".join(x[len('VIOLATION '):] for x in lines[:a.brief]))
            return 1
        print(f"BASH-LINT OK {checked}")
        return 0
    for x in lines:
        print(x)
    for c, p, n, r in oks:
        print(f"BASH-OK {c} {p}:{n} {r}")
    if violations:
        print(f"BASH-LINT FAIL {len(violations)}")
        return 1
    print(f"BASH-LINT OK {checked}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
