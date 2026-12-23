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
ASSIGN_RE = re.compile(r"^([A-Za-z_][A-Za-z0-9_]*)=(.*)$", re.S)
VAR_RE = re.compile(r"\$(?:\{([A-Za-z_][A-Za-z0-9_]*)\}|([A-Za-z_][A-Za-z0-9_]*))")
DECL = {"export", "declare", "typeset", "local", "readonly"}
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


def git_creates(words, strict=False):
    """一個簡單指令的字 → 建立的 backport 分支 (子指令, 名稱)；沒有 → None。strict：名稱含無法展開的 $ 也算。"""
    for i, w in enumerate(words):
        if os.path.basename(w) != "git":
            continue
        j = i + 1
        while j < len(words) and words[j].startswith("-"):
            j += 2 if words[j] in GIT_ARG_OPTS else 1
        if j >= len(words):
            continue
        sub, args = words[j], words[j + 1:]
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
        hit = next((n for n in names if bp(n) or (strict and "$" in n)), None)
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


def assign(words, env):
    """指令前綴的 NAME=值，與 export／declare… 的 NAME=值參數 → env（值先以目前 env 展開，每個名稱累積所有值）。"""
    i = 0
    while i < len(words) and ASSIGN_RE.match(words[i]):
        i += 1
    decl = [w for w in words[i + 1:] if ASSIGN_RE.match(w)] if i < len(words) and words[i] in DECL else []
    for w in words[:i] + decl:
        name, val = ASSIGN_RE.match(w).groups()
        env.setdefault(name, [])
        env[name] += [v for v in expand(val, env) if v not in env[name]]
        if len(env[name]) > MAX_COMBOS:   # 值太多 → 當成無法展開（strict 時擋）
            env[name] = ["$" + name]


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
    env = {}
    for line in text.split("\n"):
        if not line:
            continue
        f = line.split("\x1e")
        if len(f) < 3:
            print(f"backport_branch_guard：無法解析 hook_lex 簡單指令（欄位 {len(f)}）", file=sys.stderr)
            return 2
        words = [w for w in f[2].split("\x1f") if w != ""]
        cand = combos(words, env)
        if cand is None and strict:
            print("BACKPORT-CREATE ? 變數展開組合過多")
            return 1
        hit = next((h for h in (git_creates(c, strict) for c in cand or [words]) if h), None)
        if hit:
            print(f"BACKPORT-CREATE {hit[0]} {hit[1]}")
            return 1
        assign(words, env)
    return 0


if __name__ == "__main__":
    sys.exit(main())
