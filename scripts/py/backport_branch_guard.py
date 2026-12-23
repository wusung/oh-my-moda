#!/usr/bin/env -S python3 -I
"""git-guard.sh 規則 6 的判定：agent 指令是否自行建立 backport 分支（<TaskID|sha12>-backport-v<X.Y.Z>）。

backport 分支只由 scripts/backport-register.sh 建立與登記（release.sh 只合併登記過、head 相符的分支；skill reference/release.md 原 Git Worktree §6）。
2026-12-22 BACKPORT-pump-task-pr：原規則以 grep 比對整段指令——同一段同時有 `git worktree add --detach …` 與任何含 `-backport-v` 的字
（例：之後 `git merge 84b5ab1c309e-backport-v0.10.0`）就擋，實際沒有建立 backport 分支。改為逐個簡單指令、只看建立分支的子指令與參數。

用法：printf '%s\\n' "${HCL[@]:1:HCN}" | python3 -I backport_branch_guard.py
  stdin：lib-hook.sh hook_lex 的簡單指令，一行一個（欄位以 \\x1e 分隔：可能含 ommd 旗標、輸出上限、字〔以 \\x1f 分隔〕、重導向）。
  建立分支（名稱符合 -backport-v<數字>）的情形：
    git worktree add：-b／-B <名稱>；沒有 -b／-B、沒有 --detach 時，<commit-ish> 是 backport 名稱，或只給 <path> 而 path 的最後一段是 backport 名稱（git 以它建分支）
    git checkout／switch：-b／-B／-c／-C／--orphan／--create／--force-create <名稱>
    git branch：非列出／刪除時的任何 backport 名稱參數（建立、-m／-c 改名或複製成 backport 名稱）
    git update-ref：任何 backport 參數
  不算：--detach 的 worktree、merge／log／diff／cherry-pick 等引用既有分支、backport-register.sh 本身（不是 git 指令）。
  合併短旗標（-fb、-qb、-qc、-bNAME）：逐字元解析，建立旗標之後的字元（或下一個字）是分支名。
  變數（2026-12-23 PR #610 review）：同一則指令內先前的 NAME=值（指令前綴、export／declare／typeset／local／readonly 參數）展開 $NAME／${NAME}；
    同名多次設定時每個值都檢查。展開後的建立參數仍含 $（未知變數、${X:-…}、命令替換 $()）且整段含 -backport-v → 視為建立（fail-closed）。
  第 3 輪 review（2026-12-23）：設定前的 shell 保留字（then／do／else／elif／if／while／until／{／!／time／function 名）略過；
    NAME+=值 以既有各值串接；無法追蹤的改寫（for／select NAME in、read、mapfile／readarray、printf -v、getopts、declare -n、
    NAME[i]=、let／eval 等其他指令參數中的 NAME=）把該名稱記為無法展開。含迴圈或函式時重複推算到穩定（仍變動的名稱記為無法展開）；
    每個 git 指令以整段累積的所有值檢查（先後順序不影響）。
  xargs／parallel／find -exec 執行的 git（分支名無法靜態得知）：整段含 -backport-v 時，建立旗標後的任何名稱、空名稱、{} 都算建立；
    另補一個 {} 代表由 stdin 附加的參數。
輸出：建立 → 一行「BACKPORT-CREATE <子指令> <分支名>」、exit 1；沒有 → exit 0；輸入格式錯誤 → stderr、exit 2（hook fail-closed）。
"""
import os
import re
import sys

BP_RE = re.compile(r"-backport-v\d")
# git 全域選項中帶參數者（分開寫成兩個字時要跳過下一個字）
GIT_ARG_OPTS = {"-C", "-c", "--git-dir", "--work-tree", "--namespace", "--config-env", "--exec-path", "--super-prefix", "--list-cmds"}
WT_ARG_OPTS = {"--reason"}
CO_CREATE = {"-b", "-B", "-c", "-C", "--orphan", "--create", "--force-create"}
CO_ARG_OPTS = {"--conflict", "--pathspec-from-file"}   # -t／--track 的值只能以 = 接（分開寫的下一個字不是它的值）
ASSIGN_RE = re.compile(r"^([A-Za-z_][A-Za-z0-9_]*)(\[[^]]*\])?(\+?)=(.*)$", re.S)
VAR_RE = re.compile(r"\$(?:\{([A-Za-z_][A-Za-z0-9_]*)\}|([A-Za-z_][A-Za-z0-9_]*))")
IDENT_RE = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*$")
DECL = {"export", "declare", "typeset", "local", "readonly"}
RESERVED = {"!", "if", "then", "do", "else", "elif", "while", "until", "{", "}", "time", "case", "in", "fi", "done", "esac"}
REBIND = {"for", "select", "read", "mapfile", "readarray", "getopts"}   # 參數中的名稱被改寫成無法追蹤的值
LOOPY = {"for", "select", "while", "until", "{", "function"}            # 有迴圈／函式 → 設定順序不可信，重複推算
XARGS = {"xargs", "parallel", "find"}                                  # git 的參數由 stdin／檔名附加
PH = "{}"
MAX_PASSES = 4
MAX_COMBOS = 64
BR_SAFE = {"-d", "-D", "--delete", "-l", "--list", "-a", "--all", "-r", "--remotes", "-v", "-vv", "--verbose",
           "--contains", "--no-contains", "--merged", "--no-merged", "--show-current", "--points-at", "--format", "--sort"}


def bp(name):
    return bool(name) and bool(BP_RE.search(name))


def short_flags(args, i, create, other=""):
    """args[i] 是 -xyz 合併短旗標 → (建立的分支名或 None, 是否含 other 中的旗標, 下一個索引)；不是 → None。"""
    w = args[i]
    if not w.startswith("-") or w.startswith("--") or len(w) < 2:
        return None
    hit = False
    for k, ch in enumerate(w[1:], 1):
        if ch in create:
            rest = w[k + 1:]
            if rest:
                return rest, hit, i + 1
            return (args[i + 1] if i + 1 < len(args) else ""), hit, i + 2
        hit = hit or ch in other
    return None, hit, i + 1


def worktree_add(args):
    names, pos, detach, i = [], [], False, 0
    while i < len(args):
        w = args[i]
        if w == "--":
            pos += args[i + 1:]
            break
        sf = short_flags(args, i, "bB", "d")
        if sf:
            names += [sf[0]] if sf[0] is not None else []
            detach = detach or sf[1]
            i = sf[2]
            continue
        if w == "--detach":
            detach = True
        elif w in WT_ARG_OPTS:
            i += 1
        elif not w.startswith("-"):
            pos.append(w)
        i += 1
    if not names and not detach:
        if len(pos) >= 2:
            names.append(pos[1])
        elif len(pos) == 1:
            names.append(pos[0].rstrip("/").rsplit("/", 1)[-1])
    return names


def checkout(args):
    names, i = [], 0
    while i < len(args) and args[i] != "--":
        w = args[i]
        if w in CO_CREATE:
            names.append(args[i + 1] if i + 1 < len(args) else "")
            i += 2
            continue
        sf = short_flags(args, i, "bBcC")
        if sf and sf[0] is not None:
            names.append(sf[0])
            i = sf[2]
            continue
        if w.startswith(("--create=", "--force-create=", "--orphan=")):
            names.append(w.split("=", 1)[1])
        elif w in CO_ARG_OPTS:
            i += 1
        i += 1
    return names


def branch(args):
    if any(w in BR_SAFE or w.split("=", 1)[0] in BR_SAFE for w in args):
        return []
    return [w for w in args if not w.startswith("-")]


def unknown(name, strict, via):
    """strict（整段含 -backport-v）時無法靜態得知的名稱：含 $／`、空字串、{} 佔位，或經 xargs／parallel／find 執行。"""
    return strict and (via or name == "" or "$" in name or "`" in name or PH in name)


def git_creates(words, strict=False):
    """一個簡單指令的字 → 建立的 backport 分支 (子指令, 名稱)；沒有 → None。strict：名稱無法靜態得知也算（見 unknown）。"""
    for i, w in enumerate(words):
        if os.path.basename(w) != "git":
            continue
        via = any(os.path.basename(x) in XARGS or x in ("-exec", "-execdir") for x in words[:i])
        j = i + 1
        while j < len(words) and words[j].startswith("-"):
            j += 2 if words[j] in GIT_ARG_OPTS else 1
        if j >= len(words):
            continue
        sub, args = words[j], words[j + 1:] + ([PH] if via else [])
        if sub == "worktree":
            names = worktree_add(args[1:]) if args[:1] == ["add"] else []
        elif sub in ("checkout", "switch"):
            names = checkout(args)
        elif sub == "branch":
            names = branch(args)
        elif sub == "update-ref":
            names = args
        else:
            names = []
        hit = next((n or "''" for n in names if bp(n) or unknown(n, strict, via)), None)
        if hit:
            return sub, hit
    return None


def expand(word, env):
    """$NAME／${NAME} 以 env 中每個值展開 → 候選字串清單；未知變數保留原字（仍含 $）。"""
    m = VAR_RE.search(word)
    if not m:
        return [word]
    vals = env.get(m.group(1) or m.group(2), [m.group(0)])
    return [word[:m.start()] + v + t for v in vals for t in expand(word[m.end():], env)][:MAX_COMBOS + 1]


def lose(name, env):
    """名稱被無法追蹤的方式改寫 → 加一個無法展開的值（strict 時含 $ 即擋）。"""
    env.setdefault(name, [])
    if "$" + name not in env[name]:
        env[name].append("$" + name)


def set_var(word, env):
    """NAME=值／NAME+=值／NAME[i]=值 → env（值先以目前 env 展開，每個名稱累積所有值）。"""
    name, idx, plus, val = ASSIGN_RE.match(word).groups()
    if idx:
        return lose(name, env)
    vals = expand(val, env)
    if plus:
        vals = [o + v for o in env.get(name, [""]) for v in vals]
    env.setdefault(name, [])
    env[name] += [v for v in vals if v not in env[name]]
    if len(env[name]) > MAX_COMBOS:   # 值太多 → 當成無法展開（strict 時擋）
        env[name] = ["$" + name]


def assign(words, env):
    """一個簡單指令的變數設定 → env。略過開頭保留字；前綴 NAME=值、export／declare… 參數追蹤；無法追蹤的改寫記為無法展開。"""
    i = 0
    while i < len(words) and (words[i] in RESERVED or words[i] == "function"):
        i += 2 if words[i] == "function" else 1
    while i < len(words) and ASSIGN_RE.match(words[i]):
        set_var(words[i], env)
        i += 1
    if i >= len(words):
        return
    head, rest = os.path.basename(words[i]), words[i + 1:]
    nameref = head in DECL and any(w.startswith("-") and "n" in w for w in rest)
    for k, w in enumerate(rest):
        m = ASSIGN_RE.match(w)
        if m and head in DECL and not nameref:
            set_var(w, env)
        elif m:
            lose(m.group(1), env)
        elif head in REBIND and IDENT_RE.match(w) or nameref and IDENT_RE.match(w):
            lose(w, env)
        elif head == "printf" and w.startswith("-v"):
            target = w[2:] or (rest[k + 1] if k + 1 < len(rest) else "")
            if IDENT_RE.match(target):
                lose(target, env)


def build_env(cmds):
    """所有簡單指令的設定 → env。含迴圈／函式時重複推算到穩定；仍變動的名稱記為無法展開。"""
    env = {}
    loopy = any(c[:1] and c[0] in LOOPY for c in cmds)
    for _ in range(MAX_PASSES if loopy else 1):
        before = {k: list(v) for k, v in env.items()}
        for c in cmds:
            assign(c, env)
        if env == before:
            return env
    if loopy:
        for k in env:
            if env[k] != before.get(k):
                lose(k, env)
    return env


def combos(words, env):
    """各字展開後的所有組合（超過 MAX_COMBOS → None，呼叫端 fail-closed）。"""
    out = [[]]
    for w in words:
        out = [o + [v] for o in out for v in expand(w, env)]
        if len(out) > MAX_COMBOS:
            return None
    return out


def main():
    text = sys.stdin.read()
    strict = "-backport-v" in text
    cmds = []
    for line in text.split("\n"):
        if not line:
            continue
        f = line.split("\x1e")
        if len(f) < 3:
            print(f"backport_branch_guard：無法解析 hook_lex 簡單指令（欄位 {len(f)}）", file=sys.stderr)
            return 2
        cmds.append([w for w in f[2].split("\x1f") if w != ""])
    env = build_env(cmds)   # 每個 git 指令以整段累積的所有值檢查（迴圈、函式的先後順序不影響）
    for words in cmds:
        cand = combos(words, env)
        if cand is None and strict:
            print("BACKPORT-CREATE ? 變數展開組合過多")
            return 1
        hit = next((h for h in (git_creates(c, strict) for c in cand or [words]) if h), None)
        if hit:
            print(f"BACKPORT-CREATE {hit[0]} {hit[1]}")
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
