#!/usr/bin/env -S python3 -I
"""禁止在內層 oh-my-moda/docs/{notes,qa,test-reports,releases,batches}/ 新增檔案（REFAC-docs 批 0，lead 2026-12-24）。

起因：這五類流程紀錄有兩個位置（repo 根目錄 docs/ 與 Rust workspace 內的 oh-my-moda/docs/），腳本寫的是外層；
agent 在 worktree 的 oh-my-moda/ 底下以相對路徑寫 docs/notes/… 會落到內層，近 8 天內層 notes 仍新增 26 檔。
lead 決定這五類只留外層（handoff/REFAC-docs-map-coordinator.md；對照表第 5 節），搬移前先擋新增。
範圍：主 tree、<root>-wt/<名稱>/ 與 <root>/.claude/worktrees/<名稱>/ 底下的內層路徑。
  擋：新建檔案或目錄（目標不存在；cp／mv 到既有目錄時以 目錄/來源檔名 判斷）。
  不擋：改既有檔、刪除、git mv／mv 移出內層、其他內層目錄（requirements、acceptance、bootstrap…）、外層 docs/。
用法（三個呼叫端，規則同一份）：
  inner_docs_guard.py hook [--root R] < hook JSON  path-typo-guard.sh（--root 預設本檔所在 repo）（Write／Edit／MultiEdit／NotebookEdit／Bash 前）
      → exit 0 放行（不印）；exit 1 擋下，stdout 一行理由（含正確的外層路徑）
  inner_docs_guard.py staged [--repo R]            git pre-commit：暫存區新增（--diff-filter=A --no-renames）的內層檔
      → exit 0 放行；exit 1 stderr 列出檔案與外層路徑。合併／cherry-pick／revert 進行中時，已在 MERGE_HEAD 等來源存在的檔案不算新增
  import：task_guard.check() 以 new_inner_paths() 擋 task PR 淨新增的內層檔
只防出錯的 agent（詞法判斷；變數組路徑、腳本內寫檔擋不到，見 guards.md 殘餘風險）。
"""
import json
import os
import re
import shlex
import subprocess
import sys

DIRS = ("batches", "notes", "qa", "releases", "test-reports")
RS = "oh-my-moda"
REL_RE = re.compile(rf"^{RS}/docs/({'|'.join(DIRS)})(/.*)?$")
COPY_CMDS = {"cp", "install", "ln", "mv", "rsync"}
CREATE_CMDS = {"mkdir", "touch"}
WRAPPERS = {"command", "env", "exec", "nice", "nohup", "sudo", "time"}
RE_REDIR = re.compile(r"(?:^|[^<>&0-9])(?:[0-9]?>>?|&>>?)\|?\s*([^\s;&|<>()]+)")
RE_PYOPEN = re.compile(r"\bopen\(\s*[rbuf]*[\"']([^\"']+)[\"']\s*,\s*(?:mode\s*=\s*)?[rbuf]*[\"'][rbt+]*[wax]")
RE_PYPATH = re.compile(r"\bPath\(\s*[rbuf]*[\"']([^\"']+)[\"']\s*\)\s*\.\s*(?:write_text|write_bytes|touch|mkdir)\b")
RE_HEREDOC = re.compile(r"(?<![<\d)])<<(?!<)-?\s*([\"']?)([A-Za-z_][\w]*)\1")


def outer_of(rel):
    """repo 相對路徑 → 外層路徑（不在範圍內 → None）。"""
    m = REL_RE.match(rel)
    return f"docs/{m[1]}{m[2] or ''}" if m else None


def new_inner_paths(paths):
    """repo 相對路徑清單（呼叫端已篩成新增）→ [(內層路徑, 外層路徑)]。"""
    return [(p, outer_of(p)) for p in paths if outer_of(p)]


def _roots_re(root):
    r = re.escape(root.rstrip("/"))
    return re.compile(rf"^({r}(?:-wt/[^/]+|/\.claude/worktrees/[^/]+)?)/{RS}/docs/({'|'.join(DIRS)})(/.*)?$")


def _abs(p, cwd):
    p = os.path.expanduser(re.sub(r"^\$\{?HOME\}?(?=/|$)", "~", p))
    return os.path.normpath(p if os.path.isabs(p) else os.path.join(cwd or "/", p))


def verdict(path, cwd, root):
    """寫入目標 → 擋下理由（新建內層檔）或 None。"""
    p = _abs(path, cwd)
    m = _roots_re(root).match(p)
    if not m or os.path.lexists(p):
        return None
    return (f"已攔截：{m[2]} 只放外層 docs/（REFAC-docs，lead 2026-12-24）：不得在內層 {m[1]}/{RS}/docs/{m[2]}/ 新增檔案，"
            f"請改寫 {m[1]}/docs/{m[2]}{m[3] or ''}（一律用絕對路徑；cwd 在 {RS}/ 底下時相對路徑 docs/… 會落到內層）。"
            "改既有內層檔、刪除、git mv 移到外層不受限。")


def _strip_heredocs(cmd):
    """→ (去掉 heredoc 本文的指令, heredoc 本文)；本文內的 open()／Path().write_text 另由 bash_targets 對整段比對。"""
    lines, out, bodies, end = cmd.split("\n"), [], [], None
    for ln in lines:
        if end is not None:
            if ln.strip() == end:
                end = None
            else:
                bodies.append(ln)
            continue
        out.append(ln)
        m = RE_HEREDOC.search(ln)
        if m:
            end = m[2]
    return "\n".join(out), "\n".join(bodies)


OPS = set(";&|()<>")


def _clean(cmd):
    """引號外與雙引號內的 \\＋換行（續行）去掉；引號外：去掉註解（字首的 #，到行尾）、重導向前的 fd 編號（2>、1>>），換行 → ;。字中 #（PR#7、${x#y}）不算註解。"""
    out, q, i, n = [], None, 0, len(cmd)
    while i < n:
        c = cmd[i]
        if c == "\\" and q != "'" and cmd[i + 1:i + 2] == "\n":   # 續行（引號外、雙引號內）：整個去掉（PR-750 review 第 3 輪）
            i += 2
            continue
        if q == "'":
            q = None if c == "'" else q
        elif q == '"':
            if c == "\\" and i + 1 < n:
                out.append(c)
                i += 1
                c = cmd[i]
            elif c == '"':
                q = None
        elif c == "\\" and i + 1 < n:
            out.append(c)
            i += 1
            c = cmd[i]
        elif c in "'\"":
            q = c
        elif c == "#" and (not out or out[-1].isspace() or out[-1] in OPS):
            while i < n and cmd[i] != "\n":
                i += 1
            continue
        elif c == "\n":   # 換行 → " ; "，逐字放入，讓下一行行首的 # 也認得是註解（PR-750 review 第 4 輪）
            out.extend(" ; ")
            i += 1
            continue
        elif c.isdigit() and (not out or out[-1].isspace() or out[-1] in OPS):
            j = i
            while j < n and cmd[j].isdigit():
                j += 1
            if j < n and cmd[j] in "<>":
                i = j
                continue
        out.append(c)
        i += 1
    return "".join(out)


def _segments(cmd):
    """shell 指令 → [[token…]…]（以 ; && || | 換行 & 分段）；無法解析 → None。註解與 fd 編號先由 _clean 去掉（PR-750 review）。"""
    lx = shlex.shlex(_clean(cmd), posix=True, punctuation_chars=";&|()<>")
    lx.whitespace_split = True
    lx.commenters = ""
    try:
        toks = list(lx)
    except ValueError:
        return None
    segs, cur = [], []
    for t in toks:
        if t and set(t) <= set(";&|()"):
            segs.append(cur)
            cur = []
        else:
            cur.append(t)
    return segs + [cur]


def _is_redir(t):
    """重導向運算子（>、>>、<、>&、&>、&>>、>|、<<…）。"""
    return bool(t) and set(t) <= set("<>&|") and ("<" in t or ">" in t)


def _redir_target(t, nxt):
    """寫入型重導向的目標；>& 後接 fd 編號或 - 是複製 fd，不是檔案。"""
    if ">" not in t or nxt.startswith("&"):
        return None
    if t.endswith("&") and (nxt.isdigit() or nxt == "-"):
        return None
    return nxt


def _args(seg):
    """去掉重導向（及其目標）與包裝指令、NAME=值 → (指令, 參數)。"""
    words, skip = [], False
    for t in seg:
        if skip:
            skip = False
        elif _is_redir(t):
            skip = True
        else:
            words.append(t)
    while words and (re.match(r"^[A-Za-z_]\w*=", words[0]) or words[0] in WRAPPERS):
        words.pop(0)
    return (words[0].rsplit("/", 1)[-1], words[1:]) if words else ("", [])


def _targets(cmd_name, args, cwd):
    """單一簡單指令的寫入目標（絕對或相對路徑）；git mv 視同 mv（-C／-c 帶值的全域選項略過）。"""
    if cmd_name == "git":
        while len(args) >= 2 and args[0] in ("-C", "-c"):
            args = args[2:]
        if not args or args[0] != "mv":
            return []
        cmd_name, args = "mv", args[1:]
    plain = [a for a in args if not a.startswith("-")]
    if cmd_name in CREATE_CMDS:
        return plain
    if cmd_name == "tee":
        return plain
    if cmd_name in COPY_CMDS and len(plain) >= 2:
        dest, srcs = plain[-1], plain[:-1]
        d = _abs(dest, cwd)
        if os.path.isdir(d):
            return [os.path.join(d, os.path.basename(s.rstrip("/"))) for s in srcs]
        return [dest]
    return []


def bash_targets(cmd, cwd):
    """Bash 指令 → [(寫入目標, 當時 cwd)]。"""
    main, _ = _strip_heredocs(cmd)
    out = [(m[1], cwd) for m in RE_PYOPEN.finditer(cmd)] + [(m[1], cwd) for m in RE_PYPATH.finditer(cmd)]
    segs = _segments(main)
    if segs is None:   # 引號不成對等：只看重導向
        return out + [(m[1], cwd) for m in RE_REDIR.finditer(main) if not m[1].startswith("&")]
    for seg in segs:
        for i, t in enumerate(seg):
            if _is_redir(t) and i + 1 < len(seg) and _redir_target(t, seg[i + 1]) is not None:
                out.append((seg[i + 1], cwd))
        name, args = _args(seg)
        if name == "cd" and args:
            cwd = _abs(args[0], cwd)
            continue
        out += [(t, cwd) for t in _targets(name, args, cwd)]
    return out


def hook(stdin, root):
    j = json.loads(stdin)
    tool, ti, cwd = j.get("tool_name") or "", j.get("tool_input") or {}, j.get("cwd") or root
    if tool in ("Write", "Edit", "MultiEdit", "NotebookEdit"):
        cands = [(ti.get("file_path") or ti.get("path") or ti.get("notebook_path") or "", cwd)]
    elif tool == "Bash":
        cands = bash_targets(ti.get("command") or "", cwd)
    else:
        return None
    for path, d in cands:
        v = path and verdict(path, d, root)
        if v:
            return v
    return None


def _git(repo, *a):
    return subprocess.run(["git", *(["-C", repo] if repo else []), "-c", "core.quotePath=false", *a],
                          capture_output=True, check=False)


def staged(repo):
    """暫存區新增的內層檔 → [(內層, 外層)]；合併等進行中、來源 commit 已有的檔案除外。"""
    p = _git(repo, "diff", "--cached", "--name-only", "--no-renames", "--diff-filter=A", "-z", "--", f"{RS}/docs")
    added = [f for f in p.stdout.decode("utf-8", "replace").split("\0") if f]
    srcs = [h for h in ("MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD") if _git(repo, "rev-parse", "-q", "--verify", h).returncode == 0]
    added = [f for f in added if not any(_git(repo, "cat-file", "-e", f"{h}:{f}").returncode == 0 for h in srcs)]
    return new_inner_paths(added)


def main(argv):
    if argv[:1] == ["hook"]:
        root = argv[argv.index("--root") + 1] if "--root" in argv[:-1] else os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
        v = hook(sys.stdin.read(), root)
        if v:
            print(v)
            return 1
        return 0
    if argv[:1] == ["staged"]:
        repo = argv[argv.index("--repo") + 1] if "--repo" in argv[:-1] else None
        bad = staged(repo)
        if not bad:
            return 0
        print(f"pre-commit: {'、'.join(DIRS)} 只放外層 docs/（REFAC-docs，lead 2026-12-24），不得在內層 {RS}/docs/ 新增：", file=sys.stderr)
        for inner, outer in bad[:10]:
            print(f"  {inner} → 請改放 {outer}", file=sys.stderr)
        print(f"  處理：git restore --staged <檔案> 後把檔案移到外層（mv {RS}/docs/<類>/<檔> docs/<類>/<檔>）再 git add", file=sys.stderr)
        return 1
    print("用法：inner_docs_guard.py hook --root R < hook JSON｜staged [--repo R]", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
