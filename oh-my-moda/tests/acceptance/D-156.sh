#!/usr/bin/env bash
# 驗收腳本 D-156（REQ：REQ-109 FR-109-10、AC-109-09、AC-109-03；原任務條件見 backlog D-156 Notes）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：以實際 `ommd --print` 對 127.0.0.1 掛住的 stub 執行。
# D-188 起（REQ-109 FR-109-10、AC-109-09）：`-p` 收 SIGINT、或收 SIGTERM，Interrupt hook 執行 0 次，行程結束，沒有殘留子程序；
# 原 D-156 的「hook 執行中送第二個訊號」情境因此不存在。
# 對照（AC-109-03）：同一 hook 設定下 OMMD_TURN_TIMEOUT_SECS=4 的 `-p`，hook 恰執行 1 次（source=system、reason=other、ommd_reason=timeout），
# 證明「0 次」不是因為 hook 沒載入。
# 8 份同時執行（負載上限），每組獨立 HOME、獨立 interrupt 目錄。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-156-home"; mkdir -p "$HOME"
python3 -I - "$SB" "$BIN" <<'PY'
import sys, os, json, signal, subprocess, time, shutil, threading, http.server, concurrent.futures as cf

SB, BIN = sys.argv[1], sys.argv[2]
ROOT = os.environ["HOME"]
PATH = os.environ.get("PATH", "/usr/bin:/bin")
binpath = shutil.which(BIN, path=PATH)
if not binpath:
    print("FAIL 0 找不到執行檔 %s" % BIN)
    sys.exit(1)


class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *a):
        pass

    def do_GET(self):  # ommd 先打 GET /v1/models；404 ＝清單沒有上限
        b = b"{}"
        self.send_response(404)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b)))
        self.send_header("connection", "close")
        self.end_headers()
        self.wfile.write(b)

    def do_POST(self):  # 掛住，使 turn 停在進行中
        n = int(self.headers.get("content-length") or 0)
        self.rfile.read(n)
        SEEN.add(self.path.split("/")[1])
        time.sleep(60)


SEEN = set()  # 已收到模型請求的 run（base URL 的第一段路徑）

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
srv.daemon_threads = True
threading.Thread(target=srv.serve_forever, daemon=True).start()
PORT = srv.server_address[1]


def leftovers(pgid):
    """行程群組內仍存活（非殭屍）的行程。"""
    out = subprocess.run(["ps", "-e", "-o", "pgid=,stat=,pid=,args="], stdout=subprocess.PIPE).stdout.decode(errors="replace")
    return [l.strip() for l in out.splitlines() if l.split()[0] == str(pgid) and not l.split()[1].startswith("Z")]


def run(job):
    name, sigs, ignored, i = job
    d = os.path.join(ROOT, "runs", "%s-%03d" % (name, i))
    home, work, intr = os.path.join(d, "home"), os.path.join(d, "work"), os.path.join(d, "interrupts")
    os.makedirs(os.path.join(home, ".claude")); os.makedirs(work)
    pidf, payload = os.path.join(d, "pid"), os.path.join(d, "interrupt.json")
    hook = "cat >> %s; echo $$ >> %s; true" % (payload, pidf)
    with open(os.path.join(home, ".claude", "settings.json"), "w") as f:
        json.dump({"hooks": {"Interrupt": [{"matcher": "*", "hooks": [{"type": "command", "command": hook}]}]}}, f)
    env = {"PATH": PATH, "LANG": "C.UTF-8", "HOME": home, "OMMD_MEMORY_DIR": home + "/memory",
           "OMMD_BASE_URL": "http://127.0.0.1:%d/%s-%d" % (PORT, name, i),"OMMD_AUTH_TOKEN": "qa-fake-token",
           "OMMD_MODEL": "moda", "OMMD_INTERRUPT_DIR": intr}
    if not sigs:
        env["OMMD_TURN_TIMEOUT_SECS"] = "4"
    pre = (lambda: signal.signal(ignored, signal.SIG_IGN)) if ignored else None
    p = subprocess.Popen([binpath, "--permission-prompts", "auto", "--print", "run the command"],
                         cwd=work, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE, preexec_fn=pre, start_new_session=True)
    t0 = time.time()
    running = False
    while time.time() - t0 < 20:  # 等 stub 收到模型請求（REQ-109 驗收共同條件：確認 stub 已收到請求才中斷）
        if "%s-%d" % (name, i) in SEEN:
            running = True
            break
        time.sleep(0.05)
    if sigs:
        time.sleep(0.3)
        for s in sigs:
            p.send_signal(s)
    try:
        _, err = p.communicate(timeout=3 if sigs else 30)
        rc = p.returncode
    except subprocess.TimeoutExpired:
        p.kill(); _, err = p.communicate(); rc = "逾時"
    err = err.decode(errors="replace")
    time.sleep(0.5)
    left = leftovers(p.pid)
    for l in left:
        subprocess.run(["kill", "-9", l.split()[2]])
    n_hook = len(open(pidf).read().split()) if os.path.exists(pidf) else 0
    base = running and rc != "逾時" and not left
    if not sigs:
        try:
            pl = json.load(open(payload))
        except Exception:
            pl = {}
        got = (pl.get("source"), pl.get("reason"), pl.get("ommd_reason"), pl.get("hook_event_name"))
        ok = base and n_hook == 1 and got == ("system", "other", "timeout", "Interrupt")
        why = "rc=%s hook 次數=%d payload=%s" % (rc, n_hook, got)
    else:
        ok = base and n_hook == 0 and not os.path.exists(payload) and rc != 0
        if signal.SIGTERM in sigs:  # 原 D-156 AC-4：以 SIGTERM 結束
            ok = ok and rc == -signal.SIGTERM
        why = "turn 進行中=%s rc=%s hook 次數=%d 殘留=%s" % (running, rc, n_hook, left[:2])
    if not ok:
        why += " stderr=" + err[-300:]
    return dict(ok=ok, why=why, rc=rc)


I, T = signal.SIGINT, signal.SIGTERM
GROUPS = [  # (tag, 說明, 名稱, 依序送出的訊號, 啟動時忽略的訊號, 次數)
    ("2", "-p 連送兩次 SIGINT：hook 0 次、行程結束、無殘留（AC-109-09）", "int2", (I, I), None, 100),
    ("2b", "啟動時 SIGINT 已被忽略，同上（AC-109-09）", "int2ign", (I, I), I, 20),
    ("2c", "-p 單次 SIGINT：hook 0 次、行程結束、無殘留（AC-109-09）", "int1", (I,), None, 10),
    ("4", "單次 SIGTERM：以 SIGTERM 結束、hook 0 次（AC-109-09）", "term", (T,), None, 10),
    ("4c", "SIGINT 後接 SIGTERM：以 SIGTERM 結束、hook 0 次（AC-109-09）", "intterm", (I, T), None, 10),
    ("4b", "啟動時 SIGTERM 已被忽略，SIGTERM 仍以 SIGTERM 結束、hook 0 次", "termign", (T,), T, 10),
    ("C", "對照：-p turn 逾時時 hook 恰 1 次（AC-109-03）", "timeout", (), None, 5),
]
jobs = [(n, s, ig, i) for (_, _, n, s, ig, cnt) in GROUPS for i in range(cnt)]
t_start = time.time()
with cf.ThreadPoolExecutor(max_workers=8) as ex:
    results = list(ex.map(run, jobs))
print("負載：8 份同時執行，總耗時 %.1f 秒" % (time.time() - t_start))

fail = 0
idx = 0
for (tag, label, name, sigs, ig, cnt) in GROUPS:
    rs = results[idx: idx + cnt]
    idx += cnt
    f = [r["why"] for r in rs if not r["ok"]]
    if not f:
        print("PASS %s %s：%d 次 0 失敗" % (tag, label, cnt))
    else:
        fail = 1
        print("FAIL %s %s：%d 次中 %d 次失敗" % (tag, label, cnt, len(f)))
        for w in f[:3]:
            print("    " + w)
    if I in sigs:
        print("INFO %s 結束狀態分布（REQ-109 只要求行程結束，不判定）：%s" % (tag, {str(r["rc"]): sum(1 for x in rs if x["rc"] == r["rc"]) for r in rs}))
print("SKIP 1 修正前必失敗、修正後必通過的回歸測試屬 cargo 測試，本機不能編譯（原始碼證據，未黑箱）")
print("SKIP 3 sa118_interrupt、turn_interrupt 既有測試屬 cargo 測試，本機不能編譯（以 CI 為準）")
srv.shutdown()
sys.exit(fail)
PY
