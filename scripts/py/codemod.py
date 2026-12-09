#!/usr/bin/env -S python3 -I
"""改檔腳本共用函式庫（使用者 2026-12-09：程式碼與 assets 一律由 LLM 寫 Python 腳本改，腳本自己 precheck，不必 LLM 再檢查一次）。

用法（一次性腳本放 /tmp/ 或用 stdin：python3 -I - <<'PY' … PY）：
    import sys; sys.path.insert(0, "/home/ubuntu/Workspace/oh-my-moda/scripts/py")
    from codemod import Replace, Create, run
    run([
        Replace("oh-my-moda/crates/x/src/a.rs", "fn old(", "fn new(", count=1),
        Create("oh-my-moda/crates/x/src/b.rs", "pub fn b() {}\\n"),
    ], root="/path/to/worktree")

保證（全有或全無）：
  0. 路徑防護（edit-guard 把 moda agent 的 Edit／Write 一律導到本函式庫，防護就在這裡；2026-12-09 審查）：
     - 每個目標 realpath 後必須落在 realpath(root) 之下（絕對路徑、..、符號連結逃出 root → FAIL）；同一實體檔的多筆修改合併計算。
       以下規則都比對 realpath 後的路徑（"PR-5-"+"review.md" 這類字串拼接也擋得到）。
     - 「本 repo」＝目標所在目錄的 git common dir 等於主 repo 的 .git（主 tree、oh-my-moda-wt/*、scratchpad 的 wt-* 都算）。
     - 一律拒寫憑證檔（~/.config/gh、~/.config/claude-oauth、~/.config/litellm-moda/master_key*）。
     - moda agent 工作階段（ANTHROPIC_BASE_URL 或 OMMD_BASE_URL＝http://127.0.0.1:4000，同 lib-hook.sh hook_is_agent_session）另拒寫：
       主 tree 的 .git 與防護與建置設定（同 hook_pathclass guard）、~/.local/state/oh-my-moda/pr-approved 與 release/、
       主 tree 的程式碼（is_code_path）、changelog.md（只准 PM 在 changelog-* 分支的 worktree）、docs/releases/next.md（只准 PM）、
       handoff/PR-<n>-review.md 與 docs/coordination/.review-started（只准 review）。
       角色：OMMD_AGENT_ROLE；未設定時以 HERDR_TAB_ID 查 herdr tab label（pm、review…）。coordinator 工作階段不受角色限制。
  1. precheck：每個 Replace 的 old 在「套用到該步時的內容」中出現次數必須恰為 count；Create 的目標不得已存在（overwrite=True 除外）。
     非 UTF-8（二進位）檔 → FAIL。任一不符 → 不寫任何檔案，最後一行 CODEMOD FAIL <原因>，exit 1。
  2. 寫入（保留換行 CRLF 與檔案權限；先寫暫存檔再 os.replace）後 postcheck：依副檔名驗語法——.py ast.parse、.json json.loads、
     .toml tomllib、.sh bash -n、.rs rustfmt 解析（找不到 rustfmt → FAIL）；.md／.txt 擋新增的 $(cat …)、字面 \\n、內容被清空（allow_text_traps=True 豁免）。
     任一失敗或 OSError → 還原所有檔案、刪除新建的目錄，CODEMOD FAIL <原因>，exit 1。
  3. 成功：每檔一行 `CHANGED <檔> +<增> -<減>`，最後一行 CODEMOD OK <檔數>。
判讀只看最後一行；OK 即完成，不需再讀檔確認。
"""
import ast
import difflib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

try:
    import tomllib
except ImportError:  # pragma: no cover
    tomllib = None

HOME = "/home/ubuntu"                      # 寫死（同 lib-hook.sh HOOK_HOME），不從 $HOME 推
MAIN = "/home/ubuntu/Workspace/oh-my-moda"  # 主 tree（hooks-test 以 sed 把此字串改指向假 repo）；worktree 以 git common dir 判定
AGENT_URL = "http://127.0.0.1:4000"


class Replace:
    def __init__(self, path, old, new, count=1, allow_text_traps=False):
        if not old:
            raise ValueError("old 不可為空")
        self.path, self.old, self.new, self.count = path, old, new, count
        self.allow_text_traps = allow_text_traps  # 文件本身要寫出 $(cat …)／\\n 字樣時（例：說明這些檢查）才設 True


class Create:
    def __init__(self, path, content, overwrite=False, allow_text_traps=False):
        self.path, self.content, self.overwrite = path, content, overwrite
        self.allow_text_traps = allow_text_traps


class Fail(Exception):
    pass


def is_code_path(rel):
    """程式碼（只走 swe → 合併單 → platform 批次）：任何層級的 crates/、任何 Cargo.toml／Cargo.lock、任何 *.rs。
    與 scripts/lib-batch.sh is_code_path（case crates/*|*/crates/*|*Cargo.toml|*Cargo.lock|*.rs）逐條一致，test_codemod 以一致性測試比對。
    待辦（coordinator 2026-12-09）：本 PR 與 pr/pr-auto-merge 都合入後，統一收斂到 scripts/py/pr_policy.py is_code_path。"""
    return rel.startswith("crates/") or "/crates/" in rel or rel.endswith(("Cargo.toml", "Cargo.lock", ".rs"))


def _under(p, d):
    return p == d or p.startswith(d + "/")


def is_agent_session(env):
    return env.get("ANTHROPIC_BASE_URL") == AGENT_URL or env.get("OMMD_BASE_URL") == AGENT_URL


def agent_role(env):
    """OMMD_AGENT_ROLE；未設定時以 HERDR_TAB_ID 查 herdr tab label（lib-roles.sh 的 label：pm、review、lead…）；查不到回 ""。"""
    if env.get("OMMD_AGENT_ROLE"):
        return env["OMMD_AGENT_ROLE"]
    tab = env.get("HERDR_TAB_ID")
    if not tab:
        return ""
    herdr = shutil.which("herdr") or HOME + "/.local/bin/herdr"
    try:
        r = subprocess.run([herdr, "tab", "list", "--workspace", env.get("HERDR_WORKSPACE_ID", "wD")],
                           capture_output=True, text=True, timeout=10)
        tabs = json.loads(r.stdout)["result"]["tabs"]
        return next((t.get("label") or "" for t in tabs if t.get("tab_id") == tab), "")
    except (OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired):
        return ""


def _git_env():
    """去掉 GIT_DIR／GIT_WORK_TREE 等，避免呼叫端環境改變 rev-parse 的判定。"""
    return {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}


def repo_location(full):
    """目標屬於本 repo（主 tree 或任何位置的 worktree，例：scratchpad 的 wt-*）→ (工作樹頂層 realpath, 分支)；否則 None。
    判定：目標（不存在就往上找第一個存在的祖先目錄）的 git rev-parse --git-common-dir 等於主 repo 的 .git（2026-12-09 審查）。
    MAIN、MAIN-wt/<名稱> 底下但 git 判不出（例：worktree 目錄還沒建）→ 依路徑推得。"""
    rmain = os.path.realpath(MAIN)
    if _under(full, rmain + "/.git"):
        return rmain + "/.git", ""
    d = full
    while not os.path.isdir(d):
        d = os.path.dirname(d)
    try:
        r = subprocess.run(["git", "-C", d, "rev-parse", "--path-format=absolute", "--git-common-dir", "--show-toplevel",
                            "--abbrev-ref", "HEAD"], capture_output=True, text=True, timeout=30, env=_git_env())
        lines = r.stdout.splitlines() if r.returncode == 0 else []
    except (OSError, subprocess.TimeoutExpired):
        lines = []
    if len(lines) >= 3 and os.path.realpath(lines[0]) == rmain + "/.git":
        return os.path.realpath(lines[1]), lines[2]
    if _under(full, rmain):
        return rmain, "main"
    wt = os.path.realpath(MAIN + "-wt")
    if full.startswith(wt + "/"):
        name = full[len(wt) + 1:].split("/")[0]
        return f"{wt}/{name}", name
    return None


def policy_error(full, env=None):
    """full＝realpath 後的目標（字串拼接、..、符號連結都已解開）；違反防護回原因字串，否則 None。"""
    env = os.environ if env is None else env
    cfg = HOME + "/.config/"
    if _under(full, cfg + "gh") or _under(full, cfg + "claude-oauth") or full.startswith(cfg + "litellm-moda/master_key"):
        return "憑證檔不得寫入（AGENTS.md 產品原則「憑證」）"
    if not is_agent_session(env):
        return None
    rmain = os.path.realpath(MAIN)
    for g in (".git", "scripts/hooks", "scripts/git-hooks", ".github", "oh-my-moda/rust-toolchain.toml", "oh-my-moda/.cargo"):
        if _under(full, f"{rmain}/{g}"):
            return f"主 tree 的 {g} 是 git 內部檔或防護與建置設定，agent 不得寫入（在自己的 worktree 改、走合併單）"
    for s in ("pr-approved", "release"):
        if _under(full, f"{HOME}/.local/state/oh-my-moda/{s}"):
            return f"~/.local/state/oh-my-moda/{s} 只由腳本寫入"
    loc = repo_location(full)
    if loc is None:
        return None
    top, branch = loc
    rel = os.path.relpath(full, top)
    if top == rmain and is_code_path(rel):
        return f"{rel} 是主 tree 的程式碼，不得修改（在自己的 worktree 改；reference/lifecycle.md）"
    if os.path.basename(rel) in ("changelog.md", "CHANGELOG.md"):
        if agent_role(env) != "pm" or top == rmain or not branch.startswith("changelog-"):
            return "changelog 只准 PM 在 changelog-<hash> 分支的 worktree 修改（reference/release.md「changelog 與版本更新」）"
    elif rel.endswith("docs/releases/next.md"):
        if agent_role(env) != "pm":
            return "出版計畫 docs/releases/next.md 只准 PM 修改（用 scripts/release-plan.sh）"
    elif re.fullmatch(r"handoff/PR-\d+-review\.md", rel) or rel == "docs/coordination/.review-started":
        if agent_role(env) != "review":
            return f"{rel} 只准 review tab 寫（其他角色寫入等於偽造判定）"
    return None


def find_rustfmt():
    """依序找 PATH、$HOME/.cargo/bin、/home/ubuntu/.cargo/bin 的 rustfmt；找不到回 None。"""
    for c in (shutil.which("rustfmt"), os.path.join(os.environ.get("HOME", ""), ".cargo/bin/rustfmt"), HOME + "/.cargo/bin/rustfmt"):
        if c and os.path.isfile(c) and os.access(c, os.X_OK):
            return c
    return None


def _rust_check(path):
    rf = find_rustfmt()
    if not rf:   # fail-closed：沒有 rustfmt 就不能宣稱 .rs 語法正確（2026-12-09 e2e K6）
        return "找不到 rustfmt，無法檢查 .rs 語法"
    r = subprocess.run([rf, "--edition", "2021", "--check", path], capture_output=True, text=True, timeout=60)
    err = "\n".join(l for l in r.stderr.splitlines() if l.startswith("error"))
    return err or None


# 文字檔（.md／.txt）常見的 LLM／shell 失誤：只在「新增」時判錯（既有內容不追溯）
TEXT_TRAPS = [
    ("$(cat ", "含未展開的 $(cat …)（shell 跳脫失誤）"),
    ("\\n", "含字面 \\n（應為換行）"),
    ("`$(", "含未展開的 `$(…)`"),
]


def text_trap(orig, new):
    for pat, why in TEXT_TRAPS:
        if new.count(pat) > (orig or "").count(pat):
            return why
    if orig and len(orig) > 200 and len(new) < len(orig) * 0.2:
        return f"內容從 {len(orig)} 字縮成 {len(new)} 字（疑似被清空；確定要刪就用 Create(overwrite=True) 並在腳本註明）"
    return None


def syntax_error(path, text):
    """回傳語法錯誤字串；沒有錯誤或不支援的型別回 None。path 是已寫入的實體檔（.sh／.rs 需要）。"""
    ext = os.path.splitext(path)[1]
    try:
        if ext == ".py":
            ast.parse(text, filename=path)
        elif ext == ".json":
            json.loads(text)
        elif ext == ".toml" and tomllib:
            tomllib.loads(text)
        elif ext == ".sh":
            r = subprocess.run(["bash", "-n", path], capture_output=True, text=True, timeout=30)
            if r.returncode:
                return r.stderr.strip()
        elif ext == ".rs":
            return _rust_check(path)
    except (SyntaxError, ValueError) as e:
        return str(e)
    return None


def _read(full):
    try:
        with open(full, encoding="utf-8", newline="") as f:
            return f.read()
    except UnicodeDecodeError:
        raise Fail(f"{full} 不是 UTF-8 文字檔（二進位檔不能用 codemod 改）") from None


def _write(full, text, mode=None):
    """先寫同目錄暫存檔再 os.replace（不留半寫的檔）；保留權限。"""
    fd, tmp = tempfile.mkstemp(dir=os.path.dirname(full), prefix=".codemod-")
    try:
        with os.fdopen(fd, "w", encoding="utf-8", newline="") as f:
            f.write(text)
        if mode is not None:
            os.chmod(tmp, mode)
        os.replace(tmp, full)
    except BaseException:
        if os.path.exists(tmp):
            os.unlink(tmp)
        raise


def plan(ops, root=".", env=None):
    """precheck：回傳 {realpath: [顯示路徑, 原內容或 None, 新內容, allow_text_traps, overwrite]}；不寫檔。"""
    rroot = os.path.realpath(root)
    state = {}
    for op in ops:
        full = os.path.realpath(os.path.join(rroot, op.path))
        if not _under(full, rroot) or full == rroot:
            raise Fail(f"{op.path} 不在 root（{rroot}）之下（絕對路徑、..、符號連結都不得逃出 root）")
        why = policy_error(full, env)
        if why:
            raise Fail(f"{op.path} 已拒寫：{why}")
        if full not in state:
            orig = _read(full) if os.path.exists(full) else None
            state[full] = [os.path.relpath(full, rroot), orig, orig, False, False]
        st = state[full]
        st[3] = st[3] or op.allow_text_traps
        if isinstance(op, Create):
            if st[2] is not None and not op.overwrite:
                raise Fail(f"{op.path} 已存在（Create 需 overwrite=True）")
            st[2], st[4] = op.content, st[4] or op.overwrite
        else:
            if st[2] is None:
                raise Fail(f"{op.path} 不存在")
            n = st[2].count(op.old)
            if n != op.count:
                raise Fail(f"{op.path} 錨點出現 {n} 次，預期 {op.count}：{op.old[:60]!r}")
            st[2] = st[2].replace(op.old, op.new)
    return state


def _new_file_mode():
    """新檔權限＝0o666 去掉 umask（mkstemp 預設 0600）。"""
    um = os.umask(0)
    os.umask(um)
    return 0o666 & ~um


def _rollback(written, made_dirs):
    for full, orig, mode in reversed(written):
        try:
            if orig is None:
                os.unlink(full)
            else:
                _write(full, orig, mode)
        except OSError:
            pass
    for d in reversed(made_dirs):
        try:
            os.rmdir(d)
        except OSError:
            pass


def run(ops, root=".", out=sys.stdout, env=None):
    written, made_dirs = [], []   # written：(realpath, 原內容, 原權限)
    try:
        state = plan(ops, root, env)
        for full, (shown, orig, new, allow, overwrite) in state.items():
            if orig == new:
                continue
            d, missing = os.path.dirname(full), []
            while not os.path.isdir(d):
                missing.append(d)
                d = os.path.dirname(d)
            for m in reversed(missing):
                os.mkdir(m)
                made_dirs.append(m)
            mode = os.stat(full).st_mode & 0o7777 if orig is not None else _new_file_mode()
            written.append((full, orig, mode))
            _write(full, new, mode)
            err = syntax_error(full, new)
            if not err and os.path.splitext(full)[1] in (".md", ".txt") and not allow and not overwrite:
                err = text_trap(orig, new)
            if err:
                raise Fail(f"{shown} 語法錯誤：{err.splitlines()[0][:160]}")
    except (Fail, OSError, UnicodeError) as e:
        _rollback(written, made_dirs)
        print(f"CODEMOD FAIL {e}（已還原 {len(written)} 個檔）", file=out)
        return 1
    for full, orig, _ in written:
        shown, new = state[full][0], state[full][2]
        d = list(difflib.unified_diff((orig or "").splitlines(), new.splitlines(), lineterm="", n=0))
        add = sum(1 for l in d if l.startswith("+") and not l.startswith("+++"))
        rem = sum(1 for l in d if l.startswith("-") and not l.startswith("---"))
        print(f"CHANGED {shown} +{add} -{rem}", file=out)
    print(f"CODEMOD OK {len(written)}", file=out)
    return 0
