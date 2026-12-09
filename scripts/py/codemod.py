#!/usr/bin/env -S python3 -I
"""改檔腳本共用函式庫（使用者 2026-12-09：程式碼與 assets 一律由 LLM 寫 Python 腳本改，腳本自己 precheck，不必 LLM 再檢查一次）。

用法（在 scripts/py/mod_<主題>.py 或一次性腳本中）：
    import sys; sys.path.insert(0, "/home/ubuntu/Workspace/oh-my-moda/scripts/py")
    from codemod import Replace, Create, run
    run([
        Replace("oh-my-moda/crates/x/src/a.rs", "fn old(", "fn new(", count=1),
        Create("oh-my-moda/crates/x/src/b.rs", "pub fn b() {}\\n"),
    ], root="/path/to/worktree")

保證（全有或全無）：
  1. precheck：每個 Replace 的 old 在「套用到該步時的內容」中出現次數必須恰為 count；Create 的目標不得已存在（overwrite=True 除外）。
     任一不符 → 不寫任何檔案，最後一行 CODEMOD FAIL <原因>，exit 1。
  2. 寫入後 postcheck：依副檔名驗語法——.py ast.parse、.json json.loads、.toml tomllib、.sh bash -n、.rs rustfmt 解析（有 rustfmt 時）。
     任一失敗 → 還原所有檔案，CODEMOD FAIL <檔> <錯誤>，exit 1。
  3. 成功：每檔一行 `CHANGED <檔> +<增> -<減>`，最後一行 CODEMOD OK <檔數>。
判讀只看最後一行；OK 即完成，不需再讀檔確認。
"""
import ast
import difflib
import json
import os
import shutil
import subprocess
import sys

try:
    import tomllib
except ImportError:  # pragma: no cover
    tomllib = None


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


def _rust_check(path):
    rf = shutil.which("rustfmt") or os.path.expanduser("~/.cargo/bin/rustfmt")
    if not os.path.exists(rf):
        return None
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


def plan(ops, root="."):
    """precheck：回傳 {相對路徑: (原內容或 None, 新內容)}；不寫檔。"""
    state = {}
    for op in ops:
        full = os.path.join(root, op.path)
        if op.path not in state:
            orig = open(full, encoding="utf-8").read() if os.path.exists(full) else None
            state[op.path] = [orig, orig]
        cur = state[op.path][1]
        if isinstance(op, Create):
            if cur is not None and not op.overwrite:
                raise Fail(f"{op.path} 已存在（Create 需 overwrite=True）")
            state[op.path][1] = op.content
        else:
            if cur is None:
                raise Fail(f"{op.path} 不存在")
            n = cur.count(op.old)
            if n != op.count:
                raise Fail(f"{op.path} 錨點出現 {n} 次，預期 {op.count}：{op.old[:60]!r}")
            state[op.path][1] = cur.replace(op.old, op.new)
    return {p: tuple(v) for p, v in state.items()}


def run(ops, root=".", out=sys.stdout):
    try:
        changes = plan(ops, root)
    except Fail as e:
        print(f"CODEMOD FAIL {e}", file=out)
        return 1
    written = []
    by_path = {op.path: op for op in ops if isinstance(op, Create)}
    allow = {op.path for op in ops if op.allow_text_traps}
    try:
        for p, (orig, new) in changes.items():
            if orig == new:
                continue
            full = os.path.join(root, p)
            os.makedirs(os.path.dirname(full) or ".", exist_ok=True)
            with open(full, "w", encoding="utf-8") as f:
                f.write(new)
            written.append((p, orig))
            err = syntax_error(full, new)
            if not err and os.path.splitext(p)[1] in (".md", ".txt") and p not in allow \
                    and not getattr(by_path.get(p), "overwrite", False):
                err = text_trap(orig, new)
            if err:
                raise Fail(f"{p} 語法錯誤：{err.splitlines()[0][:160]}")
    except Fail as e:
        for p, orig in written:
            full = os.path.join(root, p)
            if orig is None:
                os.unlink(full)
            else:
                with open(full, "w", encoding="utf-8") as f:
                    f.write(orig)
        print(f"CODEMOD FAIL {e}（已還原 {len(written)} 個檔）", file=out)
        return 1
    for p, orig in written:
        new = changes[p][1]
        d = list(difflib.unified_diff((orig or "").splitlines(), new.splitlines(), lineterm="", n=0))
        add = sum(1 for l in d if l.startswith("+") and not l.startswith("+++"))
        rem = sum(1 for l in d if l.startswith("-") and not l.startswith("---"))
        print(f"CHANGED {p} +{add} -{rem}", file=out)
    print(f"CODEMOD OK {len(written)}", file=out)
    return 0
