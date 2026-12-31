#!/usr/bin/env bash
# 驗收腳本 SA-053（REQ：docs/requirements/sa/REQ-053-teleport.md AC-053-01～04）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 30 秒。需要 tmux。假 HOME、假金鑰、127.0.0.1 stub 模型。
set -u; SB=$(cd "${1:?沙盒}" && pwd -P) || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-053 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import glob

A, B, C = ("aaaaaaaa-0000-4000-8000-00000000000a", "bbbbbbbb-0000-4000-8000-00000000000b", "cccccccc-0000-4000-8000-00000000000c")


def reply(r):
    if r["results"]:
        return {"text": "REPLY-TO-TOOL"}
    last = r["last"].split("\n")[-1].strip()
    if last == "RUNTOOL":    # 模型要求執行一個命令
        tool = next(t for t in r["tools"] if t.lower() == "bash")
        return {"tool": tool, "input": {"command": "echo RESULT-$((40+2))", "description": "qa"}}
    return {"text": "REPLY-TO-" + last}


def mk(tag):
    """情境：預先建立會話 A、B、C（依序，C 最新）。"""
    c = Case(tag, answer=reply, env={"OMMD_TRUST_WORKSPACE": "1"})
    for sid, m in ((A, "HIST-A"), (B, "HIST-B"), (C, "HIST-C")):
        c.run("--session-id", sid, "-p", m)
        assert c.rc == 0, c.err
        time.sleep(1.1)
    return c


def hist(req):
    t = "\n".join(text_of(m.get("content")) for m in req["req"]["messages"] if m["role"] == "user")
    return sorted(set(re.findall(r"HIST-[ABC]|ORIGIN-MSG", t)))


def sessions(c):
    return sorted(os.path.basename(p) for p in glob.glob(c.home + "/.moda/sessions/*.messages.jsonl"))


def piped(c, data, *a):
    p = subprocess.run(["timeout", "60", BIN, *a], cwd=c.proj, env=c.env, input=data.encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")


def start(c, *a):
    c.tui(*a)
    assert c.wait(PROMPT, 30), c.screen()
    time.sleep(1)
    return c


def say(c, text):
    n = len(c.reqs)
    c.key(text)
    c.wait("REPLY-TO-" + text, 20)
    time.sleep(1)
    return hist(c.reqs[-1]) if len(c.reqs) > n else None


def cmd(c, text):
    c.key(text)
    time.sleep(2)


def quit_(c):
    c.key("/exit")
    time.sleep(1)


# ---------- AC-053-01：--teleport 不帶值 ----------
c = mk("a1")
before = sessions(c)
start(c, "--teleport")
banner = [l.strip() for l in c.screen().split("\n") if "傳送模式" in l]
h = say(c, "NEXT1")
quit_(c)
check("AC-053-01", banner and C in banner[0] and h == ["HIST-C"] and sessions(c) == before,
      "互動 --teleport：提示=%s；下一輪請求歷史=%s（最近的會話 C）；會話檔沒有增加=%s" % (banner[:1], h, sessions(c) == before))
rc, out, err = piped(c, "PIPED1", "-p", "--teleport")
check("AC-053-01-p", rc == 0 and hist(c.reqs[-1]) == ["HIST-C"] and "REPLY-TO-PIPED1" in out, "echo | -p --teleport：歷史=%s rc=%s stdout=%s" % (hist(c.reqs[-1]), rc, one(out, 60)))
e = Case("a1e", answer=reply, env={"OMMD_TRUST_WORKSPACE": "1"}).run("--teleport", "-p", "x")
check("AC-053-01-無會話", e.rc != 0 and not e.reqs, "沒有任何會話時：rc=%s 請求 %d stderr=%s" % (e.rc, len(e.reqs), one(e.err, 150)))

# ---------- AC-053-02：指定會話 ----------
c = mk("a2")
start(c, "--teleport", A)
h = say(c, "NEXT2")
quit_(c)
check("AC-053-02", h == ["HIST-A"], "互動 --teleport <A>：下一輪請求歷史=%s" % h)
rc, out, err = piped(c, "PIPED2", "-p", "--teleport", B)
check("AC-053-02-pipe", rc == 0 and hist(c.reqs[-1]) == ["HIST-B"] and "REPLY-TO-PIPED2" in out, "echo | -p --teleport <B>：歷史=%s rc=%s" % (hist(c.reqs[-1]), rc))
c.run("--teleport", B, "-p", "ARG2")
check("AC-053-02-arg", c.rc == 0 and hist(c.reqs[-1]) == ["HIST-B"], "-p --teleport <B> 位置參數：歷史=%s" % hist(c.reqs[-1]))
c.run("-p", "CTRL2")
check("AC-053-02-對照", hist(c.reqs[-1]) == [], "不帶 --teleport：歷史=%s" % hist(c.reqs[-1]))
n, before = len(c.reqs), sessions(c)
c.run("--teleport", "dddddddd-0000-4000-8000-00000000000d", "-p", "x")
check("AC-053-02-不存在", c.rc != 0 and len(c.reqs) == n and sessions(c) == before, "不存在的 id：rc=%s 請求增加 %d 沒有建立佔位會話=%s stderr=%s" % (c.rc, len(c.reqs) - n, sessions(c) == before, one(c.err, 150)))
n = len(c.reqs)
c.run("--teleport", A)
check("AC-053-02-無p", not len(c.reqs) - n and c.rc == 0 and "傳送模式" in c.err, "沒有 -p、stdin 不是終端、沒有提示詞：請求增加 %d rc=%s stderr=%s（裁決的對照）" % (len(c.reqs) - n, c.rc, one(c.err, 150)))

# ---------- AC-053-03：傳送後執行命令、看到目標會話的結果 ----------
c = mk("a3")
before = sessions(c)
start(c)
cmd(c, "/teleport " + A)
h = say(c, "NEXT3")
s = c.screen()
c.key("RUNTOOL")
asked = c.wait(r"Allow this action|1\. Yes|\[y/", 15)
if asked:
    c.tm("send-keys", "-t", c.tag, "-l", "y")
    time.sleep(0.5)
    c.tm("send-keys", "-t", c.tag, "Enter")
c.wait("REPLY-TO-TOOL", 20)
time.sleep(1)
s2 = c.screen()
result = " ".join(text_of(b.get("content")) for b in c.results)
quit_(c)
a_log = open(c.home + "/.moda/sessions/%s.messages.jsonl" % A).read()
check("AC-053-03", h == ["HIST-A"] and "REPLY-TO-NEXT3" in s and "NEXT3" in a_log,
      "/teleport <A> 後送訊息：請求歷史=%s、畫面有回覆=%s、新訊息寫入 A=%s" % (h, "REPLY-TO-NEXT3" in s, "NEXT3" in a_log))
check("AC-053-03-命令", "RESULT-42" in result and "RESULT-42" in s2 and hist(c.reqs[-1]) == ["HIST-A"] and "RESULT-42" in a_log,
      "傳送後執行命令：工具結果=%s、畫面有結果=%s、仍是 A 的歷史=%s、寫入 A=%s" % (one(result, 60), "RESULT-42" in s2, hist(c.reqs[-1]), "RESULT-42" in a_log))
info("AC-053-03-畫面", "/teleport <A> 後畫面是否重印 A 先前的對話=%s" % ("HIST-A" in s))

# ---------- AC-053-04：返回 ----------
c = mk("r1")
start(c)
o = say(c, "ORIGIN-MSG")
cmd(c, "/teleport " + B)
cmd(c, "/teleport")
h = say(c, "BACK1")
quit_(c)
check("AC-053-04", h == ["ORIGIN-MSG"], "一般啟動→送訊息→/teleport B→/teleport→送訊息：請求歷史=%s（須為原會話）" % h)
c = mk("r2")
start(c)
say(c, "ORIGIN-MSG")
cmd(c, "/teleport " + B)
h = say(c, "STAY2")
quit_(c)
check("AC-053-04-對照", h == ["HIST-B"], "相同步驟但不返回：請求歷史=%s" % h)
c = mk("r3")
start(c)
cmd(c, "/teleport " + B)
cmd(c, "/teleport")
h = say(c, "BACK3")
quit_(c)
check("AC-053-04-原會話無訊息", h == [], "原會話還沒有訊息就切換再返回：請求歷史=%s（須不含 B）" % h)
c = mk("r4")
start(c, "--teleport", A)
cmd(c, "/teleport " + B)
cmd(c, "/teleport")
h = say(c, "BACK4")
quit_(c)
check("AC-053-04-旗標啟動", h == ["HIST-A"], "--teleport A→/teleport B→/teleport：歷史=%s" % h)
c = mk("r5")
start(c)
for x in (A, B):
    cmd(c, "/teleport " + x)
cmd(c, "/teleport")
h = say(c, "BACK5")
quit_(c)
check("AC-053-04-連續", h == ["HIST-A"], "/teleport A→B→/teleport：歷史=%s（usage.md：返回前一個）" % h)
c = mk("r6")
start(c)
cmd(c, "/teleport")
s = c.screen()
h = say(c, "NONE6")
quit_(c)
info("AC-053-04-未傳送", "尚未傳送就輸入 /teleport：畫面末段=%s；之後請求歷史=%s" % (one([l for l in s.split("\n") if "teleport" in l.lower() or "用法" in l][-2:], 200), h))
finish()
PY
