#!/usr/bin/env bash
# 驗收腳本 D-251（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-189-worktree-tools.md 的 AC-189-24、AC-189-25，FR-189-21）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 互動模式（tmux 120x40）；模型是 127.0.0.1 stub，依 TOK 分回合，每回合由 stub 指定一次工具呼叫（EnterWorktreeTool／ExitWorktreeTool／bash／write）。
# 「/clear」「/resume」「/exit」由 TUI 直接送入。判定看工具結果文字、目錄與檔案存在與否，不看模型文字。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
export HOME="$SB/D-251-home"; mkdir -p "$HOME"
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-251 <<'PY'
import sys, glob, signal
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
from qa_lib import *

GE = {"GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid", "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid"}
ENV = {"OMMD_TRUST_WORKSPACE": "1"}   # D-114：視同已信任測試資料夾
TOK, Q = {}, {}


def stub(tag):
    def f(r):
        t = TOK.get(tag, "")
        if t and t in r["last"]:                      # 本回合第一個請求：依佇列發出一次工具呼叫，佇列空則結束
            if Q[tag]:
                name, inp = Q[tag].pop(0)
                return {"tool": name, "input": inp}
            return {"text": "QA-DONE-" + t}
        return {"text": "QA-AFTER-" + t}              # 工具結果之後的請求：結束回合
    return f


def git(c, *a):
    return subprocess.run(["git", "-C", c.proj, *a], env=dict(os.environ, HOME=c.home, **GE), stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")


def mk(tag):
    Q[tag], TOK[tag] = [], ""
    c = Case(tag, answer=stub(tag), env=ENV)
    put(c.proj + "/f.txt", "x\n")
    git(c, "init", "-q", "-b", "main"); git(c, "add", "-A"); git(c, "commit", "-q", "-m", "init")
    return c


def start(c, *args):
    c.tui("--permission-mode", "bypassPermissions", *args)
    return c.wait(PROMPT, 30)


def turn(c, tok, tool=None, inp=None):
    """送出一句話（含 tok）；若給 tool，stub 在這回合呼叫一次該工具。回傳這回合的工具結果文字（沒有則 (無結果)）。"""
    TOK[c.tag] = tok
    if tool:
        Q[c.tag].append((tool, inp))
    n = len(c.results)
    c.key(tok)
    c.wait(r"QA-(?:AFTER|DONE)-%s\b" % re.escape(tok), 40)
    time.sleep(0.5)
    if len(c.results) > n:
        return text_of(c.results[n])
    put(c.d + "/missing-%s.txt" % tok, c.screen())
    return "(無結果) 畫面尾：" + one(c.screen()[-500:], 500)


def pwd(c, tok):
    raw = turn(c, tok, "bash", {"command": "pwd"})
    try:
        return json.loads(raw)["stdout"].strip()
    except (ValueError, KeyError, TypeError):
        return raw.strip()


def slash(c, cmd):
    c.key(cmd)
    time.sleep(2)


def sids(c):
    return set(os.path.basename(p)[:-5] for p in glob.glob(c.home + "/.local/state/ommd/worktrees/*.json"))


def linked(c):
    return [l[9:] for l in git(c, "worktree", "list", "--porcelain").splitlines() if l.startswith("worktree ")][1:]


def add_wt(c, name):
    git(c, "worktree", "add", "-q", "-b", name, c.proj + "/.claude/worktrees/" + name)
    return c.proj + "/.claude/worktrees/" + name


def resume_picker(c, sid):
    """/resume 開啟選單，找出 sid 前 8 碼那一列的編號後選取。"""
    slash(c, "/resume")
    c.wait("Resume which session", 10)
    m = re.search(r"\[(\d+)\][^\n]*%s" % sid[:8], c.screen())
    if not m:
        return "選單找不到 " + sid[:8] + "；" + one(c.screen()[-300:], 300)
    c.key(m.group(1))
    time.sleep(2)
    return "選取 [%s]" % m.group(1)


W1 = lambda c: c.proj + "/.claude/worktrees/worktree-w1"   # EnterWorktreeTool name=w1 的實際路徑（probe 實測）
ENTER = ("EnterWorktreeTool", {"name": "w1"})
KEEP = ("ExitWorktreeTool", {"action": "keep"})
REMOVE = ("ExitWorktreeTool", {"action": "remove"})


def s1():   # AC-189-24：name 進入後 /clear；keep
    c = mk("s1"); start(c)
    e = turn(c, "QA-A01", *ENTER)
    A = sids(c)
    slash(c, "/clear")
    p1 = pwd(c, "QA-A02")
    w = turn(c, "QA-A03", "write", {"path": c.proj + "/main-s1-a.txt", "content": "x"})
    check("24-1a", "worktree-w1" in p1 and os.path.isdir(W1(c)) and not os.path.exists(c.proj + "/main-s1-a.txt"),
          "name 進入後 /clear：進入結果「%s」；pwd「%s」；w1 存在=%s；寫入主工作樹的結果「%s」，檔案存在=%s" % (one(e, 90), one(p1, 120), os.path.isdir(W1(c)), one(w, 120), os.path.exists(c.proj + "/main-s1-a.txt")))
    k = turn(c, "QA-A04", *KEEP)
    p2 = pwd(c, "QA-A05")
    w2 = turn(c, "QA-A06", "write", {"path": c.proj + "/main-s1-b.txt", "content": "x"})
    check("24-1b", os.path.isdir(W1(c)) and "worktree-w1" not in p2 and c.proj in p2 and os.path.exists(c.proj + "/main-s1-b.txt"),
          "/clear 後 keep：結果「%s」；w1 存在=%s；pwd「%s」；之後寫入主工作樹「%s」，檔案存在=%s" % (one(k, 90), os.path.isdir(W1(c)), one(p2, 120), one(w2, 80), os.path.exists(c.proj + "/main-s1-b.txt")))


def s2():   # AC-189-24：name 進入後 /clear；remove
    c = mk("s2"); start(c)
    turn(c, "QA-B01", *ENTER)
    slash(c, "/clear")
    r = turn(c, "QA-B02", *REMOVE)
    p = pwd(c, "QA-B03")
    check("24-2", not os.path.isdir(W1(c)) and c.proj in p and "worktree-w1" not in p,
          "/clear 後 remove：結果「%s」；w1 存在=%s；pwd「%s」" % (one(r, 120), os.path.isdir(W1(c)), one(p, 120)))


def s3():   # AC-189-24：--worktree 啟動後 /clear；keep 結果相同
    c = mk("s3"); start(c, "--worktree", "w1")
    wts = linked(c)
    p0 = pwd(c, "QA-C01")
    slash(c, "/clear")
    k = turn(c, "QA-C02", *KEEP)
    p1 = pwd(c, "QA-C03")
    check("24-3", len(wts) == 1 and wts[0] in p0 and all(os.path.isdir(x) for x in wts) and c.proj in p1 and "worktree-w1" not in p1,
          "--worktree 啟動：linked=%s；啟動後 pwd「%s」；/clear 後 keep「%s」；pwd「%s」；worktree 存在=%s" % (wts, one(p0, 100), one(k, 90), one(p1, 100), [os.path.isdir(x) for x in wts]))


def s4():   # AC-189-24：path 進入後 /clear；remove 回傳錯誤、留在原地；keep 回原目錄
    c = mk("s4"); WP = add_wt(c, "wp"); start(c)
    e = turn(c, "QA-D01", "EnterWorktreeTool", {"path": WP})
    slash(c, "/clear")
    r = turn(c, "QA-D02", *REMOVE)
    p1 = pwd(c, "QA-D03")
    stay = os.path.isdir(WP) and p1 == WP
    k = turn(c, "QA-D04", *KEEP)
    p2 = pwd(c, "QA-D05")
    check("24-4", stay and os.path.isdir(WP) and c.proj in p2 and WP not in p2,
          "path 進入（結果「%s」）後 /clear：remove「%s」；pwd 不變=%s（pwd「%s」）；keep「%s」；wp 存在=%s；keep 後 pwd「%s」" % (one(e, 80), one(r, 120), stay, one(p1, 100), one(k, 90), os.path.isdir(WP), one(p2, 100)))


def s5():   # AC-189-24：/clear 後結束行程，以新會話 id --resume，仍可離開並移除
    c = mk("s5"); start(c)
    turn(c, "QA-E01", *ENTER)
    A = sids(c)
    slash(c, "/clear")
    B = list(sids(c) - A)
    slash(c, "/exit")
    time.sleep(2)
    c.tm("kill-session", "-t", c.tag)
    ok_start = c.tui("--resume", B[0] if len(B) == 1 else "none", "--permission-mode", "bypassPermissions") and c.wait(PROMPT, 30)
    r = turn(c, "QA-E02", *REMOVE)
    p = pwd(c, "QA-E03")
    check("24-5", len(B) == 1 and ok_start and not os.path.isdir(W1(c)) and c.proj in p and "worktree-w1" not in p,
          "/clear 後結束，--resume %s：恢復後 TUI 就緒=%s；remove「%s」；w1 存在=%s；pwd「%s」" % (B[:1], ok_start, one(r, 120), os.path.isdir(W1(c)), one(p, 100)))


def s6():   # AC-189-25：name 進入、/clear 後 /resume 舊會話 → 可離開並移除
    c = mk("s6"); start(c)
    turn(c, "QA-F01", *ENTER)
    A = sids(c)
    slash(c, "/clear")
    pick = resume_picker(c, list(A)[0])
    p1 = pwd(c, "QA-F02")
    r = turn(c, "QA-F03", *REMOVE)
    p2 = pwd(c, "QA-F04")
    check("25-1", "worktree-w1" in p1 and not os.path.isdir(W1(c)) and c.proj in p2,
          "/resume 舊會話（%s）：pwd「%s」；remove「%s」；w1 存在=%s；移除後 pwd「%s」" % (pick, one(p1, 100), one(r, 120), os.path.isdir(W1(c)), one(p2, 100)))


def s7():   # AC-189-25：新會話 keep 後，/resume 舊會話仍可移除
    c = mk("s7"); start(c)
    turn(c, "QA-G01", *ENTER)
    A = sids(c)
    slash(c, "/clear")
    k = turn(c, "QA-G02", *KEEP)
    kept = os.path.isdir(W1(c))
    pick = resume_picker(c, list(A)[0])
    p1 = pwd(c, "QA-G03")
    r = turn(c, "QA-G04", *REMOVE)
    # AC 只要求「仍可移除」；resume 後的目前目錄不在判定內（FR-189-18：目前目錄不在 worktree 內時才採用狀態）
    check("25-2", kept and "error" not in r and "Returned to original" in r and not os.path.isdir(W1(c)),
          "新會話 keep（「%s」，w1 存在=%s）後 /resume 舊會話（%s）：resume 後 pwd「%s」；remove「%s」；w1 存在=%s" % (one(k, 80), kept, pick, one(p1, 100), one(r, 120), os.path.isdir(W1(c))))


def s8():   # AC-189-25：新會話已移除 worktree → 舊會話離開報錯、目前目錄存在、其他 worktree 不受影響
    c = mk("s8"); start(c)
    WO = add_wt(c, "wo")
    turn(c, "QA-H01", *ENTER)
    A = sids(c)
    slash(c, "/clear")
    r1 = turn(c, "QA-H02", *REMOVE)
    gone = not os.path.isdir(W1(c))
    pick = resume_picker(c, list(A)[0])
    p1 = pwd(c, "QA-H03")
    r2 = turn(c, "QA-H04", *REMOVE)
    p2 = pwd(c, "QA-H05")
    check("25-3", gone and os.path.isdir(p1) and os.path.isdir(WO) and "worktree-w1" not in p1,
          "新會話 remove（「%s」，w1 已移除=%s）後 /resume 舊會話（%s）：pwd「%s」（目錄存在=%s）；舊會話離開「%s」；wo 存在=%s；之後 pwd「%s」" % (
              one(r1, 80), gone, pick, one(p1, 100), os.path.isdir(p1), one(r2, 160), os.path.isdir(WO), one(p2, 100)))


def guard(f):
    try:
        f()
    except Exception as e:
        check(f.__name__, False, "情境例外：%r" % (e,))


signal.signal(signal.SIGALRM, lambda *_: (check("0", False, "超過 280 秒仍未完成"), finish()))
signal.alarm(280)
ONLY = os.environ.get("D251_ONLY", "")
par([lambda f=f: guard(f) for f in (s1, s2, s3, s4, s5, s6, s7, s8) if not ONLY or f.__name__ in ONLY.split(",")], 4)
finish()
PY
