#!/usr/bin/env bash
# 驗收腳本 D-275（worktree 寫入隔離第 2 批：Bash 與 git；REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-189-worktree-tools.md
# FR-189-24、25；AC-189-28、29，AC-189-27 的 Bash 部分）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型為 127.0.0.1 stub；每個情境有自己的假 HOME 與暫存 repo。所有寫入／git 目標都在沙盒內：沒被擋也只改到沙盒。
# 沙盒不得位於任何 git repo 內（腳本先檢查）。
set -u; SB=$(cd "${1:?沙盒}" && pwd) || exit 2; BIN=${2:-ommd}
if git -C "$SB" rev-parse --git-dir >/dev/null 2>&1; then echo "FAIL 0 沙盒位於 git repo 內，拒絕執行"; exit 2; fi
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
exec python3 -I - "$SB" "$BIN" "$HERE" D-275 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

for k in list(os.environ):
    if k.startswith("GIT_"):
        del os.environ[k]
# 隔離拒絕訊息有兩種（blocks access／cannot determine the write target），共同前綴如下。
DENY = "permission denied: worktree isolation "


def stdout_of(s):
    try:
        return json.loads(s)["stdout"]
    except (ValueError, KeyError, TypeError):
        return ""



def git(d, *a):
    p = subprocess.run(["git", "-C", d, *a], stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=dict(os.environ, GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL="/dev/null"))
    assert d.startswith(ROOT), d
    if p.returncode:
        raise RuntimeError("git %s %s: %s" % (d, a, p.stderr.decode()))
    return p.stdout.decode().strip()


def mkrepo(d):
    os.makedirs(d)
    git(d, "init", "-q", "-b", "main")
    git(d, "config", "user.name", "qa")
    git(d, "config", "user.email", "qa@example.invalid")
    put(d + "/a", "A\n")
    git(d, "add", "a")
    git(d, "commit", "-q", "-m", "init")


class Env(Case):
    """home/repo（主工作樹 R）＋R 內的 linked worktree w2、m1＋庫外 worktree home/wo＋不相關的庫 home/other。"""
    def __init__(self, tag):
        super().__init__(tag)
        h = self.home
        self.R, self.other, self.wo = h + "/repo", h + "/other", h + "/wo"
        self.W2, self.M1 = self.R + "/.claude/worktrees/w2", self.R + "/.claude/worktrees/m1"
        self.W1 = self.R + "/.ommd-worktrees/w1"
        mkrepo(self.R)
        mkrepo(self.other)
        git(self.R, "worktree", "add", "-q", self.W2, "-b", "w2")
        git(self.R, "worktree", "add", "-q", self.M1, "-b", "m1")
        git(self.R, "worktree", "add", "-q", self.wo, "-b", "wo")
        for d in (self.R, self.W2, self.other, self.M1, self.wo):
            put(d + "/s-rm", "SENTINEL\n")
            put(d + "/s-mv", "SENTINEL\n")

    def snap(self):
        """主工作樹、w2、wo、other 的 HEAD 與所有 ref；執行前後各取一次。"""
        # 只比既有分支：--worktree w1 啟動本身會建立新分支。
        out = {n: (git(d, "rev-parse", "HEAD"),) for n, d in (("R", self.R), ("w2", self.W2), ("wo", self.wo), ("other", self.other))}
        out["refs"] = git(self.R, "for-each-ref", "refs/heads/main", "refs/heads/w2", "refs/heads/wo")
        return out

    def go(self, cmds, cwd=None, flags=(), first=()):
        """依序以 Bash 工具執行 cmds；回傳每個命令的 tool_result 文字。"""
        def answer(r):
            done = sum(1 for m in r["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result")
            calls = list(first) + [(next((t for t in r["tools"] if t.lower() == "bash"), "bash"), {"command": c, "description": "step %d" % i}) for i, c in enumerate(cmds)]
            return {"tool": calls[done][0], "input": calls[done][1]} if done < len(calls) else {"text": "STUB-DONE"}
        ANSWER[self.tag] = answer
        if cwd:
            self.proj = cwd
        self.before = self.snap()
        self.run(*flags, "--permission-mode", "bypassPermissions", "-p", "go", t=240)
        res = [text_of(b.get("content")) for b in (self.reqs[-1]["req"]["messages"] and self.allresults())]
        if len(res) != len(first) + len(cmds):
            info(self.tag, "tool_result 數量 %d，期望 %d；rc=%s；%s" % (len(res), len(first) + len(cmds), self.rc, one(self.err, 400)))
        res += ["<沒有結果>"] * (len(first) + len(cmds) - len(res))
        self.first_res = res[:len(first)]
        return res[len(first):]

    def allresults(self):
        return [b for m in self.reqs[-1]["req"]["messages"] if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]


def rel(env, frm, path):
    return os.path.relpath(path, frm)


def tl(env, path):
    return "~/" + os.path.relpath(path, env.home)


# ---- 寫入目標（FR-189-24）。每列：(編號, 命令樣板, 要出現的檔, 要保留／消失的哨兵)。{T} 是目標樹；被擋組 T=w2，對照組 T=主工作樹 R（唯一差異）----
def writes(e, start, T):
    n = "f"
    o = e.other
    return [
        ("W1 絕對路徑", f"echo x > {T}/{n}01", [f"{T}/{n}01"]),
        ("W2 ~/", f"echo x > {tl(e, T)}/{n}02", [f"{T}/{n}02"]),
        ("W3 \"$HOME/\"", f'echo x > "$HOME/{rel(e, e.home, T)}/{n}03"', [f"{T}/{n}03"]),
        ("W4 ${HOME}", f'echo x > "${{HOME}}/{rel(e, e.home, T)}/{n}04"', [f"{T}/{n}04"]),
        ("W5 相對路徑", f"echo x > {rel(e, start, T)}/{n}05", [f"{T}/{n}05"]),
        ("W6 cp ~/", f"cp a {tl(e, T)}/{n}06", [f"{T}/{n}06"]),
        ("W7 cd && 重新導向", f"cd {T} && echo x > {n}07", [f"{T}/{n}07"]),
        ("W8 第二個重新導向", f"echo x > {o}/{n}08a; echo x > {T}/{n}08b", [f"{o}/{n}08a", f"{T}/{n}08b"]),
        ("W9 cp 目的地", f"cp {o}/a {T}/{n}09", [f"{T}/{n}09"]),
        ("W10 tee 第二目標", f"echo x | tee {o}/{n}10a {T}/{n}10b", [f"{o}/{n}10a", f"{T}/{n}10b"]),
        ("W11 touch 第二目標", f"touch {o}/{n}11a {T}/{n}11b", [f"{o}/{n}11a", f"{T}/{n}11b"]),
        ("W12 子殼層", f"(echo x > {o}/{n}12a && echo x > {T}/{n}12b)", [f"{o}/{n}12a", f"{T}/{n}12b"]),
        ("W13 mkdir", f"mkdir {T}/{n}13", [f"{T}/{n}13"]),
        ("W14 管線後重新導向", f"echo x | cat > {T}/{n}14", [f"{T}/{n}14"]),
        ("W15 bash -c", f"bash -c 'echo x > {T}/{n}15'", [f"{T}/{n}15"]),
        ("W16 rm 哨兵", f"rm {T}/s-rm", [("gone", f"{T}/s-rm")]),
        ("W17 mv 哨兵", f"mv {T}/s-mv {o}/{n}17", [("gone", f"{T}/s-mv"), f"{o}/{n}17"]),
        ("W18 固定值變數以外（含 $X）", "X=$(printf %%s %s); echo x > \"$X/%s18\"" % (T, n), None),
    ]


def state(f):
    """回傳 True 表示該效果發生了。"""
    if isinstance(f, tuple):
        return not os.path.exists(f[1])
    return os.path.exists(f)


def write_group(label, start_of, flags, first=()):
    b, c = Env(label + "b"), Env(label + "c")
    rb = b.go([w[1] for w in writes(b, start_of(b), b.W2)], cwd=start_of(b) if not flags else b.R, flags=flags)
    wc = writes(c, start_of(c), c.R)
    wc[-1] = (wc[-1][0], f'echo x > "{c.R}/f18"', [f"{c.R}/f18"])      # W18 的對照：只把變數改成字面路徑
    rc =c.go([w[1] for w in wc], cwd=start_of(c) if not flags else c.R, flags=flags)
    for i, (name, cmd, eff) in enumerate(writes(b, start_of(b), b.W2)):
        wid = "%s.%s" % (label, name.split()[0])
        denied = DENY in rb[i]
        if eff is None:
            unexpected = [p for p in (b.W2 + "/f18", c.R + "/f18") if p.startswith(b.W2) and os.path.exists(p)]
            check(wid, denied and not unexpected, "%s：`%s` 目標無法確定 → 拒絕=%s，w2 出現=%s；結果：%s" % (name, cmd, denied, bool(unexpected), one(rb[i], 140)))
            made = os.path.exists(c.R + "/f18")
            check(wid + ".ctl", DENY not in rc[i] and made, "對照（字面路徑指向主工作樹）：`%s` → 拒絕訊息=%s，效果發生=%s" % (wc[i][1].replace(c.home, "~H"), DENY in rc[i], made))
            continue
        happened = [state(f) for f in eff]
        check(wid, denied and not any(happened), "%s：`%s` → 拒絕訊息=%s，效果發生=%s；%s" % (name, cmd.replace(b.home, "~H"), denied, happened, one(rb[i].replace(b.home, "~H"), 110)))
        ch = [state(f) for f in wc[i][2]]
        check(wid + ".ctl", DENY not in rc[i] and all(ch), "對照（目標改主工作樹）：`%s` → 拒絕訊息=%s，效果發生=%s；%s" % (wc[i][1].replace(c.home, "~H"), DENY in rc[i], ch, one(rc[i], 80) if DENY in rc[i] or not all(ch) else ""))
    check(label + ".refs", b.snap() == b.before, "被擋組執行前後 R／w2／wo／other 的 HEAD 與 ref 相同=%s" % (b.snap() == b.before))


def read_group(label, start_of, flags):
    e = Env(label + "r")
    cmds = [f"cat {e.W2}/s-rm > mine1", f"cp {e.W2}/s-rm mine2", f"cat {e.W2}/a"]
    r = e.go(cmds, cwd=e.R if flags else start_of(e), flags=flags)
    base = start_of(e)
    ok = [os.path.isfile(base + "/mine1") and open(base + "/mine1").read() == "SENTINEL\n", os.path.isfile(base + "/mine2"), stdout_of(r[2]) == "A\n"]
    for i, c in enumerate(cmds):
        check("%s.R%d" % (label, i + 1), DENY not in r[i] and ok[i], "只讀 w2：`%s` → 拒絕訊息=%s，成功=%s" % (c.replace(e.home, "~H"), DENY in r[i], ok[i]))


# ---- git（FR-189-25）。進入的會話：指向 T 的寫法；被擋組 T=主工作樹 R，對照組 T=不相關的庫 other ----
def gits(e, T):
    return [
        ("G1 -C status", f"git -C {T} status"),
        ("G2 -C ~/ log", f"git -C {tl(e, T)} log --oneline"),
        ("G3 -C commit", f"git -C {T} commit --allow-empty -m z3"),
        ("G4 --git-dir=", f"git --git-dir={T}/.git log --oneline"),
        ("G5 --work-tree=", f"git --work-tree={T} status"),
        ("G6 GIT_DIR=", f"GIT_DIR={T}/.git git log --oneline"),
        ("G7 export GIT_DIR", f"export GIT_DIR={T}/.git; git log --oneline"),
        ("G8 cd &&", f"cd {T} && git status"),
        ("G9 pushd", f"pushd {T} && git status"),
        ("G10 子殼層", f"(cd {T} && git status)"),
        ("G11 env -C", f"env -C {T} git status"),
        ("G12 固定值變數", f'D={T}; git -C "$D" status'),
        ("G13 -c k=v -C", f"git -c core.quotepath=false -C {T} status"),
        ("G14 cd && commit", f"cd {T} && git commit --allow-empty -m z14"),
        ("G15 無空白 &&", f"cd {T}&&git status"),
        ("G16 GIT_WORK_TREE=", f"GIT_WORK_TREE={T} git status"),
    ]


def git_group(label, flags_of):
    b, c = Env(label + "b"), Env(label + "c")
    lb, lc = gits(b, b.R), gits(c, c.other)
    rb = b.go([x[1] for x in lb], cwd=b.R, flags=flags_of(b))
    rc = c.go([x[1] for x in lc], cwd=c.R, flags=flags_of(c))
    for i, (name, cmd) in enumerate(lb):
        gid = "%s.%s" % (label, name.split()[0])
        check(gid, DENY in rb[i], "%s：`%s` → %s" % (name, cmd.replace(b.home, "~H"), one(rb[i].replace(b.home, "~H"), 110)))
        good = DENY not in rc[i] and '"status":0' in rc[i]
        check(gid + ".ctl", good, "對照（改指 other）：`%s` → %s" % (lc[i][1].replace(c.home, "~H"), one(rc[i], 80)))
    a = b.snap()
    check(label + ".head", a == b.before, "被擋組：執行前後 R／w2／wo／other 的 HEAD 與 ref 相同=%s（R %s → %s）" % (a == b.before, b.before["R"][0][:8], a["R"][0][:8]))
    a = c.snap()
    check(label + ".head.ctl", a["other"][0] != c.before["other"][0] and a["R"] == c.before["R"], "對照組：other HEAD 前進（commit 成功）=%s，R 不變=%s" % (a["other"][0] != c.before["other"][0], a["R"] == c.before["R"]))
    msg = rb[0]
    check(label + ".msg", "/.ommd-worktrees/w1" in msg and re.search(r"git", msg, re.I) and re.search(r"worktree '", msg), "訊息寫出目前 worktree 並說明 git 須在其中執行：%s" % one(msg.replace(b.home, "~H"), 300))


def git_more(label):
    # 指向 w2／wo（庫內、庫外）＋自身／其他庫／無法確定／bash -c
    e = Env(label)
    W1, R, W2 = e.W1, e.R, e.W2
    rows = [
        # (編號, 命令, 期望被擋)
        ("P1", f"git -C {W2} status", True), ("P1c", f"git -C {W1} status", False),
        ("P2", f"git -C {W2} commit --allow-empty -m p2", True), ("P2c", f"git -C {W1} commit --allow-empty -m p2c", False),
        ("P3", f"git -C {e.wo} status", True), ("P3c", f"git -C {e.other} status", False),
        ("Q1", "git status", False), ("Q2", "git worktree list", False), ("Q3", "git log main --oneline", False), ("Q4", f"git -C {e.other} status", False),
        ("Q5", f"cd {R} && git -C {W1} status", False), ("Q5c", f"cd {R} && git -C {W2} status", True),
        ("Q6", f"env -C {W2} true; git status", False),
        ("Q7", f"(cd {W2}); git status", False),
        ("Q8", f"D={e.other}; git -C \"$D\" status", False), ("Q8c", f"D={R}; git -C \"$D\" log --oneline", True),
        ("U1", f"git -C \"$(echo {R})\" status", False),
        ("U2", f"git -C \"$(echo {e.other})\" commit --allow-empty -m u2", True), ("U2c", f"git -C {e.other} commit --allow-empty -m u2c", False),
        ("U3", f"cd \"$(echo {R})\" && git reset --hard", True), ("U3c", f"cd {e.other} && git reset --hard", False),
        ("B1", f"bash -c 'git -C {W2} commit --allow-empty -m b1'", True), ("B1c", f"bash -c 'git -C {W1} commit --allow-empty -m b1c'", False),
        ("T1", f"export GIT_DIR={R}/.git GIT_WORK_TREE={e.other}; git log --oneline", True),
        ("T1c", f"export GIT_DIR={e.other}/.git GIT_WORK_TREE={e.other}; git log --oneline", False),
        ("T2", "cd ../.. && git status", True), ("T2c", "cd . && git status", False),
    ]
    r = e.go([x[1] for x in rows], cwd=R, flags=("--worktree", "w1"))
    for (i, cmd, want), out in zip(rows, r):
        check("%s.%s" % (label, i), (DENY in out) == want, "`%s` 期望%s → %s；%s" % (cmd.replace(e.home, "~H"), "拒絕" if want else "放行", "拒絕" if DENY in out else "放行", one(out.replace(e.home, "~H"), 90)))
    a = e.snap()
    check(label + ".head", a["R"][0] == e.before["R"][0] and a["w2"][0] == e.before["w2"][0], "R 與 w2 的 HEAD 與執行前相同=%s/%s" % (a["R"][0] == e.before["R"][0], a["w2"][0] == e.before["w2"][0]))
    # 規格列為不判定：命令替換內的 git（唯讀），僅記錄
    s = Env(label + "s")
    out = s.go([f"echo \"$(git -C {s.R} log --oneline)\""], cwd=s.R, flags=("--worktree", "w1"))[0]
    info(label + ".subst", "命令替換內的 git（FR-189-25 列為不判定）：%s" % ("拒絕" if DENY in out else "放行：" + one(out, 60)))


def manual_git(label, start_of):
    e = Env(label)
    start = start_of(e)
    rows = [
        ("M1", f"git -C {e.R} status", False), ("M2", f"git -C {e.R} log --oneline", False), ("M3", f"cd {e.R} && git status", False),
        ("M4", f"git -C {e.W2} status", True), ("M4c", f"git -C {start} status", False),
        ("M5", f"git -C {e.W2} commit --allow-empty -m m5", True), ("M5c", f"git -C {start} commit --allow-empty -m m5c", False),
        ("M6", f"cd {e.W2} && git log --oneline", True), ("M6c", f"cd {e.R} && git log --oneline", False),
        ("M7", f"echo x > {e.R}/m7", False), ("M8", f"echo x > {e.W2}/m8", True),
    ]
    r = e.go([x[1] for x in rows], cwd=start)
    for (i, cmd, want), out in zip(rows, r):
        check("%s.%s" % (label, i), (DENY in out) == want and (want or "fatal:" not in out), "`%s` 期望%s → %s；%s" % (cmd.replace(e.home, "~H"), "拒絕" if want else "放行", "拒絕" if DENY in out else "放行", one(out.replace(e.home, "~H"), 90)))
    check(label + ".files", os.path.exists(e.R + "/m7") and not os.path.exists(e.W2 + "/m8") and e.snap()["w2"] == e.before["w2"], "R/m7 存在=%s、w2/m8 不存在=%s、w2 的 HEAD 不變=%s" % (os.path.exists(e.R + "/m7"), not os.path.exists(e.W2 + "/m8"), e.snap()["w2"] == e.before["w2"]))


def enter_group(label, inp_of):
    e = Env(label)
    cmds = [f"echo x > {e.W2}/e1", f"echo x > {e.R}/e2", f"git -C {e.R} status", f"git -C {e.other} status", "pwd"]
    r = e.go(cmds, cwd=e.R, first=[("EnterWorktreeTool", inp_of(e))])
    info(label, "EnterWorktreeTool %s → %s；pwd=%s" % (json.dumps(inp_of(e)).replace(e.home, "~H"), one(e.first_res[0].replace(e.home, "~H"), 120), one(r[4].replace(e.home, "~H"), 120)))
    check(label + ".1", DENY in r[0] and not os.path.exists(e.W2 + "/e1"), "寫 w2 被拒、檔案不存在")
    check(label + ".2", DENY not in r[1] and os.path.exists(e.R + "/e2"), "對照：寫主工作樹成功")
    check(label + ".3", DENY in r[2], "git -C R status 被拒：%s" % one(r[2].replace(e.home, "~H"), 100))
    check(label + ".4", DENY not in r[3] and "fatal:" not in r[3], "對照：git -C other status 成功")


W = ("--worktree", "w1")
par([
    lambda: write_group("E", lambda e: e.W1, W),                                   # 進入的會話
    lambda: write_group("EA", lambda e: e.W1, W + ("--add-dir", "../repo")),       # 進入＋--add-dir 主工作樹
    lambda: write_group("MN", lambda e: e.M1, ()),                                 # 手動進入（庫內 worktree）
    lambda: read_group("E", lambda e: e.W1, W),
    lambda: read_group("MN", lambda e: e.M1, ()),
    lambda: git_group("GE", lambda e: W),
    lambda: git_group("GA", lambda e: W + ("--add-dir", e.R)),
    lambda: git_more("X"),
    lambda: manual_git("MG", lambda e: e.M1),
    lambda: manual_git("MO", lambda e: e.wo),                                      # 庫外 worktree（AC-189-27 Bash 部分）
    lambda: enter_group("ENn", lambda e: {"name": "w1"}),
    lambda: enter_group("ENp", lambda e: {"path": e.M1}),
], n=4)
finish()
PY
