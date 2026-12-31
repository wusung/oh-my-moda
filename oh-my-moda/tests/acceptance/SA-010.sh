#!/usr/bin/env bash
# 驗收腳本 SA-010（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-010-session-resume.md，AC-010-02、AC-010-10）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 模型請求只送 127.0.0.1 stub；每個情境獨立假 HOME、假金鑰（qa_lib.py）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; cd "$SB" || exit 2
export HOME="$SB/SA-010-home"; mkdir -p "$HOME"
exec python3 -I - "$SB" "$BIN" "$HERE" SA-010 <<'PY'
import sys, uuid
sys.path.insert(0, sys.argv[3])
from qa_lib import *

MARK = "PROBE-OMEGA-77"
ASK = "剛才讓你記住的代號是什麼？只回答代號。"
DELAY = {}


def answer(r):
    time.sleep(DELAY.get("s", 0))
    msgs = json.dumps(r["req"]["messages"], ensure_ascii=False)
    return {"text": "代號是 " + MARK if MARK in msgs else "沒有"}


def files(c):
    """假 HOME 內全部 session 相關檔（相對路徑 → 內容）。"""
    out = {}
    for d, _, fs in os.walk(c.home):
        for f in fs:
            p = os.path.join(d, f)
            rel = os.path.relpath(p, c.home)
            if "session" in rel and os.path.isfile(p):
                out[rel] = open(p, errors="replace").read()
    return out


def stored(c):
    """前景會話紀錄（排除背景工作紀錄與 log、暫存檔）。"""
    return sorted(k for k in files(c) if k.startswith((".moda/sessions/", ".ommd/sessions/")) and k.endswith((".json", ".jsonl")))


def roles(rec):
    return [(m["role"], one(text_of(m.get("content")), 40)) for m in rec["req"]["messages"]]


# ---------------- AC-010-02 ----------------
c = Case("r2", answer)
U = str(uuid.uuid4())
c.run("--session-id", U, "--print", "記住：代號是 " + MARK)
info("02", "建立 rc=%s stderr=%s 紀錄檔=%s" % (c.rc, one(c.err, 200), stored(c)))
n0 = len(c.reqs)
c.run("--resume", U, "--print", ASK)
new = c.reqs[n0:]
hist = bool(new) and MARK in json.dumps(new[0]["req"]["messages"], ensure_ascii=False) and [m["role"] for m in new[0]["req"]["messages"]][:2] == ["user", "assistant"]
check("02a", c.rc == 0 and "Session: %s (loaded)" % U in c.err and MARK in c.out and hist,
      "--resume <valid-id> --print：rc=%s stderr=『%s』stdout=『%s』請求訊息=%s" % (c.rc, one(c.err, 90), one(c.out, 60), roles(new[0]) if new else None))
n0 = len(c.reqs)
c.run("--print", ASK)
check("02a-ctl", c.rc == 0 and MARK not in c.out and len(c.reqs) == n0 + 1,
      "對照（只少 --resume）：rc=%s stdout=『%s』請求數+%d" % (c.rc, one(c.out, 60), len(c.reqs) - n0))

bad = str(uuid.uuid4())
for tag, sid, rc, rx in (("02b", bad, 1, "session not found: " + bad), ("02c", "not-a-uuid", 2, r"invalid session id format")):
    n0, s0 = len(c.reqs), stored(c)
    c.run("--resume", sid, "--print", ASK)
    check(tag, c.rc == rc and re.search(rx, c.err) is not None and len(c.reqs) == n0 and stored(c) == s0,
          "--resume %s：rc=%s（預期 %d）stderr=『%s』請求數+%d（對照 02a 有送）新紀錄=%s" % (sid, c.rc, rc, one(c.err, 160), len(c.reqs) - n0, sorted(set(stored(c)) - set(s0))))


# ---------------- AC-010-10 ----------------
def wait_until(f, t=30):
    end = time.time() + t
    while time.time() < end:
        if f():
            return True
        time.sleep(0.2)
    return False


def agents(c):
    return c.run("agents", t=20).out


def done(c, n):
    """等背景請求送到 stub 且回覆寫入會話紀錄。"""
    ok = wait_until(lambda: len(c.reqs) > n, 30)
    time.sleep(3 + DELAY.get("s", 0))
    return ok


def bg_case(tag, repo):
    c = Case("t" + tag, answer)
    if repo:
        subprocess.run(["git", "-C", c.proj, "init", "-q", "-b", "main"], check=True)
    label = "10%s（%s）" % (tag, "git repo 內" if repo else "非 git 目錄")

    # 未信任的資料夾：--bg 會拒絕（觀察）；以下案例一律加 --trust-workspace
    n0 = len(c.reqs)
    c.run("--bg", "UNTRUSTED", t=40)
    info("10-untrusted-" + tag, "%s 不帶 --trust-workspace：rc=%s 請求數+%d stderr=『%s』" % (label, c.rc, len(c.reqs) - n0, one(c.err, 250)))

    # 啟動背景會話：立即返回、印 ID
    DELAY["s"] = 6
    n0 = len(c.reqs)
    t0 = time.time()
    c.run("--trust-workspace", "--bg", "背景新工作 " + tag, t=40)
    dt = time.time() - t0
    bg_out, bg_rc = c.out, c.rc
    m = re.search(r"backgrounded · (\S+)", bg_out)
    got = wait_until(lambda: len(c.reqs) > n0, 30)
    listing = agents(c)
    check("10-new-" + tag, bg_rc == 0 and m is not None and dt < 5 and got and m[1] in listing,
          "%s --bg：rc=%s 返回耗時 %.1fs（stub 延遲 6s）首行=『%s』stub 收到請求=%s；agents=『%s』" % (label, bg_rc, dt, one(bg_out.split("\n")[0], 80), got, one(listing, 200)))
    t0 = time.time()
    c.run("--print", "前景對照", t=40)
    check("10-new-ctl-" + tag, time.time() - t0 >= 6, "對照（只少 --bg）：前景 --print 耗時 %.1fs" % (time.time() - t0))
    time.sleep(3)
    DELAY["s"] = 0

    # --session-id U -p 後 --bg --resume U
    U = str(uuid.uuid4())
    c.run("--session-id", U, "--print", "記住：代號是 " + MARK)
    s0 = stored(c)
    n0 = len(c.reqs)
    c.run("--trust-workspace", "--bg", "--resume", U, "BGRESUME " + ASK, t=40)
    out, rc = c.out, c.rc
    m = re.search(r"backgrounded · (\S+)", out)
    got = done(c, n0)
    second = c.reqs[n0] if len(c.reqs) > n0 else None
    s1 = stored(c)
    body = json.dumps(second["req"]["messages"], ensure_ascii=False) if second else ""
    log = c.run("logs", m[1], t=20).out if m else ""
    info("10-resume-" + tag, "輸出=『%s』；logs=『%s』；新增紀錄檔=%s" % (one(out, 300), one(log, 250), sorted(set(s1) - set(s0))))
    check("10-resume-" + tag, rc == 0 and m is not None and got and MARK in body and "BGRESUME" in body,
          "%s --bg --resume U：rc=%s 印 backgrounded=%s；背景請求訊息=%s" % (label, rc, bool(m), roles(second) if second else None))
    check("10-same-" + tag, got and s1 == s0, "不產生新會話：resume 前紀錄檔=%s，之後=%s" % (s0, s1))
    n1 = len(c.reqs)
    c.run("--resume", U, "--print", "列出先前訊息")
    after = json.dumps(c.reqs[n1]["req"]["messages"], ensure_ascii=False) if len(c.reqs) > n1 else ""
    check("10-append-" + tag, "BGRESUME" in after, "相同 ID 續接：事後 --resume U 的請求含背景回合=%s；訊息=%s" % ("BGRESUME" in after, roles(c.reqs[n1]) if len(c.reqs) > n1 else None))

    # 對照：不帶 --resume 的 --bg 會多一個會話紀錄
    s2 = stored(c)
    n0 = len(c.reqs)
    c.run("--trust-workspace", "--bg", "BGPLAIN " + ASK, t=40)
    done(c, n0)
    body = json.dumps(c.reqs[n0]["req"]["messages"], ensure_ascii=False) if len(c.reqs) > n0 else ""
    check("10-ctl-" + tag, MARK not in body and len(set(stored(c)) - set(s2)) >= 1,
          "對照（只少 --resume U）：請求含前文=%s；新增紀錄檔=%s" % (MARK in body, sorted(set(stored(c)) - set(s2))))

    # 無 prompt 的 --bg（觀察，不列判定）
    n0 = len(c.reqs)
    c.run("--trust-workspace", "--bg", t=40)
    o = c.out
    time.sleep(3)
    m = re.search(r"backgrounded · (\S+)", o)
    row = [l for l in agents(c).split("\n") if m and m[1] in l]
    info("10-bare-" + tag, "ommd --bg（無 prompt）rc=%s 首行=『%s』請求數+%d；3 秒後 agents=『%s』；logs=『%s』" % (
        c.rc, one(o.split("\n")[0], 90), len(c.reqs) - n0, one(row, 160), one(c.run("logs", m[1], t=20).out if m else "", 200)))
    for sid in re.findall(r"ID: ([0-9a-f]{8})\b", agents(c)):
        c.run("stop", sid, t=20)


bg_case("a", False)
bg_case("b", True)
finish()
PY
