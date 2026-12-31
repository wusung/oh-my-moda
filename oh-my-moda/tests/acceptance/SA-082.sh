#!/usr/bin/env bash
# 驗收腳本 SA-082（docs/requirements/sa/REQ-062-background-session-commands.md，AC-062-01～06）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。背景工作階段的列出、輸出、停止、接回、移除、重啟。約 60 秒。
# 2026-12-31：背景行程改由 `ommd agents` 的 PID 欄辨識（原本比對 /proc/<pid>/environ，部署版的背景行程讀不到，3a、5a 因此誤報）。
# 2026-12-23 改寫：原腳本 #1～#5 全部 SKIP，理由是沒有頂層子命令，v0.8.0-rc.18 已有；改為 127.0.0.1 stub 實際建立工作階段。
#   AC-062-01 只用 REQ 的寫法 `--bg "<prompt>"`。其餘條件若該寫法不能用，改用同一執行檔能建立紀錄的寫法（INFO 0 會寫明），才測得到子命令本身。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-082 <<'PY'
import signal, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
if not os.path.realpath(ROOT).startswith(os.path.realpath(SB) + "/"): sys.exit(2)
WAYS = [["--bg"], ["--background"]]
GATE = {}
def answer(r):
    """prompt 含 HOLD 的請求等到放行才回覆；回覆固定為 REPLY-<標記>。"""
    m = re.findall(r"QA-[A-Z0-9-]+", r["last"]); k = m[-1] if m else "NONE"
    if "HOLD" in k: GATE.setdefault(k, threading.Event()).wait(40)
    return {"text": "REPLY-" + k}
PIDS = {}   # HOME → 這個情境在 `ommd agents` 列出過的 PID
def alive(p):
    try: return open("/proc/%d/stat" % p).read().rsplit(")", 1)[1].split()[0] != "Z"
    except OSError: return False
def procs(c):
    """這個情境仍在執行的背景行程 PID。取自 `ommd agents` 的 PID 欄：背景行程不可傾印，/proc/<pid>/environ 讀不到。"""
    q = subprocess.run(["timeout", "20", BIN, "agents"], cwd=c.proj, env=c.env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")
    with LOCK: known = PIDS.setdefault(c.home, set()); known.update(int(x) for x in re.findall(r"PID: (\d+)", q))
    return {p for p in set(known) if alive(p)}
def spawn(c, way, name, mark):
    o, e = open(c.d + "/%s.out" % name, "w"), open(c.d + "/%s.err" % name, "w")
    p = subprocess.Popen([BIN, "--name", name, *way, mark], cwd=c.proj, env=c.env, stdin=subprocess.DEVNULL, stdout=o, stderr=e)
    try: rc = p.wait(20)
    except subprocess.TimeoutExpired: p.kill(); rc = "逾時"
    end = time.time() + 10
    while rc == 0 and time.time() < end and not seen(c, mark): time.sleep(0.1)
    return rc, one(open(c.d + "/%s.out" % name).read() + " " + open(c.d + "/%s.err" % name).read(), 200)
def seen(c, mark): return len([1 for r in c.reqs if r["last"].strip().endswith(mark)])
def row(c, key):
    """agents 輸出中含 key 的那一列；沒有為空字串。"""
    c.run("agents"); return next((l.strip() for l in c.out.split("\n") if key in l), "")
def sid(l): return (re.search(r"\b[0-9a-f]{8}\b", l) or [""])[0]
def status(l): return (re.search(r"\b(running|stopped|exited|idle|waiting)\b", l, re.I) or [""])[0].lower()
def cli(c, *a):
    """執行子命令，回傳摘要；完整輸出在 c.out、c.err。"""
    c.run(*a); return "rc=%s %s" % (c.rc, one(c.out + " " + c.err, 220))
def until(f, t=12):
    end = time.time() + t
    while time.time() < end:
        if f(): return True
        time.sleep(0.2)
    return False
def settle(c):
    """放行並結束這個情境的工作階段；不影響同時執行的其他情境。"""
    for k in [k for k in GATE if seen(c, k)]: GATE[k].set()
    for p in procs(c):
        try: os.kill(p, signal.SIGKILL)
        except OSError: pass

# 1：REQ 的寫法
c1 = Case("a1", answer=answer); rc, out = spawn(c1, WAYS[0], "qaone", "QA-HOLD-1"); l = row(c1, "qaone")
check("1", rc == 0 and sid(l) and status(l) == "running" and c1.rc == 0 and seen(c1, "QA-HOLD-1") == 1,
      '`ommd --bg "<prompt>"` → rc=%s、輸出：%s；stub 收到 %d 則；`ommd agents` rc=%s、該列：%s' % (rc, out, seen(c1, "QA-HOLD-1"), c1.rc, l or "（沒有）"))
settle(c1)
# 其餘條件的建立方式
WAY, tried = None, []
for i, w in enumerate(WAYS):
    c = Case("w%d" % i, answer=answer); rc, out = spawn(c, w, "qaway", "QA-HOLD-W%d" % i); l = row(c, "qaway")
    tried.append("%s：rc=%s、agents 有列出=%s" % (" ".join(w), rc, bool(l))); settle(c)
    if l: WAY = w; break
info("0", "建立方式試驗：%s → 2～5 採用 %s" % ("；".join(tried), " ".join(WAY) if WAY else "（都不能用）"))
if not WAY:
    for i in "2345": check(i, False, "沒有任何寫法能建立可管理的背景工作階段")
def ac2():
    c = Case("a2", answer=answer); spawn(c, WAY, "qalog", "QA-HOLD-2"); i = sid(row(c, "qalog")); n = len(procs(c))
    a = cli(c, "logs", i); st, m = status(row(c, "qalog")), len(procs(c))
    GATE["QA-HOLD-2"].set(); until(lambda: not procs(c)); b = cli(c, "logs", i); has = "REPLY-QA-HOLD-2" in c.out
    term = open(c.d + "/qalog.out").read()
    check("2", a.startswith("rc=0") and st == "running" and m == n >= 1 and has,
          "執行中 `logs %s` → %s，之後狀態=%s、行程 %d→%d 個；回覆完成後 `logs` 含回覆 REPLY-QA-HOLD-2=%s：%s；同一回覆出現在工作階段的終端輸出=%s" % (i, a, st, n, m, has, b, "REPLY-QA-HOLD-2" in term))
def ac3():
    c = Case("a3", answer=answer); spawn(c, WAY, "qastop", "QA-HOLD-3"); i = sid(row(c, "qastop")); n = procs(c)
    a = cli(c, "stop", i); gone = until(lambda: not procs(c), 5); st = status(row(c, "qastop"))
    check("3a", a.startswith("rc=0") and n and gone and st == "stopped", "`stop %s` → %s；agents 狀態=%s；背景行程已結束=%s（停止前 %d 個）" % (i, a, st, gone, len(n)))
    settle(c); k = len(c.reqs); c.tui("attach", i); up = c.wait(PROMPT, 12)
    if up: c.key("QA-ATT"); until(lambda: seen(c, "QA-ATT"), 10); time.sleep(1); c.key("/exit"); c.wait("Pane is dead", 8)
    s = c.screen(); r = [r for r in c.reqs[k:] if r["last"].strip().endswith("QA-ATT")]; hist = bool(r) and "QA-HOLD-3" in json.dumps(r[0]["req"]["messages"])
    prc = re.search(r"Pane is dead \(status (\d+)", s)
    check("3b", up and hist and prc and prc[1] == "0", "`attach %s`（tmux）→ 出現輸入提示=%s、接回後的輸入送到模型且帶原對話=%s、結束碼=%s；畫面：%s" % (i, up, hist, prc[1] if prc else "未結束", one(s[-260:])))
def ac4():
    c = Case("a4", answer=answer); spawn(c, WAY, "qarm", "QA-DONE-4"); i = sid(row(c, "qarm")); until(lambda: not procs(c), 6); st = status(row(c, "qarm"))
    a = cli(c, "rm", i); first = a
    if not a.startswith("rc=0"): cli(c, "stop", i); a = cli(c, "rm", i)
    left = row(c, "qarm"); k = len(c.reqs); b = cli(c, "--resume", i, "-p", "QA-MORE"); r = c.reqs[k:]
    hist = bool(r) and "QA-DONE-4" in json.dumps(r[0]["req"]["messages"])
    check("4a", first.startswith("rc=0") and i and not left, "工作階段的行程已結束（agents 狀態=%s），`rm %s` → %s%s；agents 還有列出=%s" % (st, i, first, "" if first == a else "；先 stop 再 rm → " + a, bool(left)))
    check("4b", b.startswith("rc=0") and hist, "移除後 `--resume %s -p QA-MORE` → %s；送出的請求帶原對話=%s" % (i, b, hist))
    k = len(c.reqs); d = cli(c, "--resume", "qarm", "-p", "QA-NAME"); r = c.reqs[k:]
    info("4c", "改以名稱 `--resume qarm` → %s；帶原對話=%s（對話檔是否保留的佐證）" % (d, bool(r) and "QA-DONE-4" in json.dumps(r[0]["req"]["messages"])))
def ac5():
    c = Case("a5", answer=answer); M = {"qax": "QA-HOLD-5X", "qay": "QA-HOLD-5Y", "qaz": "QA-HOLD-5Z"}
    for n, m in M.items(): spawn(c, WAY, n, m)
    ids = {n: sid(row(c, n)) for n in M}; cli(c, "stop", ids["qaz"]); time.sleep(1)
    def snap(): return {n: (status(row(c, n)), seen(c, m)) for n, m in M.items()}
    old, before = set(procs(c)), snap(); a = cli(c, "respawn", "--all"); until(lambda: all(seen(c, M[n]) > before[n][1] for n in ("qax", "qay")), 6)
    after, new = snap(), set(procs(c)); zsame = before["qaz"] == after["qaz"]
    check("5a", a.startswith("rc=0") and all(after[n][1] > before[n][1] and after[n][0] == "running" for n in ("qax", "qay")) and len(new - old) >= 2 and zsame,
          "兩個執行中、一個已停止，`respawn --all` → %s；（狀態, 請求數）前=%s 後=%s；新行程 %d 個；已停止者不變=%s" % (a, before, after, len(new - old), zsame))
    k = len(c.reqs); d = cli(c, "respawn", "--all", ids["qax"]); time.sleep(1)
    check("5b", d.startswith("rc=2") and len(c.reqs) == k and a.startswith("rc=0"), "`respawn --all %s` → %s；新請求 %d 則（前提：單獨 `respawn --all` 可用=%s）" % (ids["qax"], d, len(c.reqs) - k, a.startswith("rc=0")))
    for n in ("qax", "qay"): cli(c, "stop", ids[n])
    time.sleep(1); e = cli(c, "respawn", "--all")
    check("5c", e.startswith("rc=0") and "No running background sessions to respawn" in e, "只剩已停止者時 `respawn --all` → %s" % e)
    f0 = snap(); f = cli(c, "background", "respawn", "--all"); time.sleep(2); f1 = snap()
    info("5d", "另有 `background respawn --all` → %s；三個都已停止時（狀態, 請求數）前=%s 後=%s" % (f, f0, f1)); settle(c)
if WAY: par([ac2, ac3, ac4, ac5], 4)
c = Case("a6"); L = [(a, cli(c, a, "nonexistent-id")) for a in ("attach", "logs", "stop", "kill", "rm", "respawn")]
def nf(s): return not s.startswith("rc=0 ") and re.search(r'Error: .*"nonexistent-id" not found', s)
check("6a", nf(L[0][1]), "`attach nonexistent-id` → " + L[0][1])
check("6b", all(nf(s) for _, s in L), "FR-062-07 其餘子命令：" + "；".join("%s %s" % x for x in L[1:]))
for p in [p for k in PIDS.values() for p in k if alive(p)]:
    try: os.kill(p, signal.SIGKILL)
    except OSError: pass
finish()
PY
