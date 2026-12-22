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
CO_ARG_OPTS = {"--conflict", "--pathspec-from-file", "-t", "--track"}   # 其餘帶值選項多為 --x=y 形式
BR_SAFE = {"-d", "-D", "--delete", "-l", "--list", "-a", "--all", "-r", "--remotes", "-v", "-vv", "--verbose",
           "--contains", "--no-contains", "--merged", "--no-merged", "--show-current", "--points-at", "--format", "--sort"}


def bp(name):
    return bool(name) and bool(BP_RE.search(name))


def short_opt(w, opts):
    """-bNAME 形式（短選項後直接接值）→ (選項, 值)；否則 None。"""
    for o in opts:
        if len(o) == 2 and w.startswith(o) and len(w) > 2:
            return o, w[2:]
    return None


def worktree_add(args):
    names, pos, detach, i = [], [], False, 0
    while i < len(args):
        w = args[i]
        if w == "--":
            pos += args[i + 1:]
            break
        if w in ("-b", "-B"):
            names.append(args[i + 1] if i + 1 < len(args) else "")
            i += 2
            continue
        so = short_opt(w, ("-b", "-B"))
        if so:
            names.append(so[1])
        elif w in ("-d", "--detach"):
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
        if w.startswith(("--create=", "--force-create=", "--orphan=")):
            names.append(w.split("=", 1)[1])
        else:
            so = short_opt(w, ("-b", "-B", "-c", "-C"))
            if so:
                names.append(so[1])
            elif w in CO_ARG_OPTS:
                i += 1
        i += 1
    return names


def branch(args):
    if any(w in BR_SAFE or w.split("=", 1)[0] in BR_SAFE for w in args):
        return []
    return [w for w in args if not w.startswith("-")]


def git_creates(words):
    """一個簡單指令的字 → 建立的 backport 分支 (子指令, 名稱)；沒有 → None。"""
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
        hit = next((n for n in names if bp(n)), None)
        if hit:
            return sub, hit
    return None


def main():
    for line in sys.stdin.read().split("\n"):
        if not line:
            continue
        f = line.split("\x1e")
        if len(f) < 3:
            print(f"backport_branch_guard：無法解析 hook_lex 簡單指令（欄位 {len(f)}）", file=sys.stderr)
            return 2
        hit = git_creates([w for w in f[2].split("\x1f") if w != ""])
        if hit:
            print(f"BACKPORT-CREATE {hit[0]} {hit[1]}")
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
