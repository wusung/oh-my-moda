#!/usr/bin/env bash
# 驗收腳本 D-156（REQ：無；驗收條件見 backlog D-156 Notes 與 handoff/D-156-swe-20262258.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 黑箱：以實際 `ommd --print` 對 127.0.0.1 掛住的 stub 執行。turn 進行中送第一次 SIGINT（啟動 Interrupt hook），
# hook 子程序寫出 pid 後，送第二個訊號；檢查 ommd 以該訊號結束（returncode == -signo）、hook 子程序已不存在、第一次中斷的 hook payload 正確。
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
        time.sleep(60)


srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
srv.daemon_threads = True
threading.Thread(target=srv.serve_forever, daemon=True).start()
PORT = srv.server_address[1]


def alive(pid):
    out = subprocess.run(["ps", "-o", "stat=", "-p", pid], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode().strip()
    return bool(out) and not out.startswith("Z")


def run(job):
    name, sig, ignored, i = job
    d = os.path.join(ROOT, "runs", "%s-%s-%03d" % (name, "ign" if ignored else "std", i))
    home, work, intr = os.path.join(d, "home"), os.path.join(d, "work"), os.path.join(d, "interrupts")
    os.makedirs(os.path.join(home, ".claude")); os.makedirs(work)
    pidf, payload = os.path.join(d, "pid"), os.path.join(d, "interrupt.json")
    hook = "cat > %s; sh -c 'echo $$ > %s; exec sleep 5'; true" % (payload, pidf)
    with open(os.path.join(home, ".claude", "settings.json"), "w") as f:
        json.dump({"hooks": {"Interrupt": [{"matcher": "*", "hooks": [{"type": "command", "command": hook}]}]}}, f)
    env = {"PATH": PATH, "LANG": "C.UTF-8", "HOME": home, "OMMD_MEMORY_DIR": home + "/memory",
           "OMMD_BASE_URL": "http://127.0.0.1:%d" % PORT, "OMMD_AUTH_TOKEN": "qa-fake-token",
           "OMMD_MODEL": "moda", "OMMD_INTERRUPT_DIR": intr}
    pre = (lambda: signal.signal(sig, signal.SIG_IGN)) if ignored else None
    p = subprocess.Popen([binpath, "--permission-prompts", "auto", "--print", "run the command"],
                         cwd=work, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                         stderr=subprocess.PIPE, preexec_fn=pre)
    t0 = time.time()
    while time.time() - t0 < 20:  # 等 turn 登記
        if os.path.isdir(intr) and any(x.endswith(".running") for x in os.listdir(intr)):
            break
        time.sleep(0.05)
    time.sleep(0.3)
    p.send_signal(signal.SIGINT)  # 第一次：Ctrl+C
    t1 = time.time()
    pid = ""
    while time.time() - t1 < 20:  # 等 hook 子程序寫出 pid
        if os.path.exists(pidf):
            s = open(pidf).read()
            if s.endswith("\n"):
                pid = s.strip(); break
        time.sleep(0.02)
    if not pid:
        p.kill(); p.wait()
        return dict(ok=False, why="hook 子程序未啟動")
    p.send_signal(sig)  # 第二次：同一訊號或 SIGTERM
    try:
        rc = p.wait(timeout=3)
    except subprocess.TimeoutExpired:
        p.kill(); p.wait(); rc = "逾時"
    err = p.stderr.read().decode(errors="replace")
    hook_gone = not alive(pid)
    if not hook_gone:
        subprocess.run(["kill", "-9", pid])
    pl_ok = False
    try:
        pl = json.load(open(payload))
        pl_ok = pl.get("source") == {"type": "person", "channel": "signal"} and pl.get("hook_event_name") == "Interrupt"
    except Exception:
        pass
    ok = (rc == -sig) and hook_gone and pl_ok
    why = "rc=%s（預期 %d）hook 子程序已結束=%s 第一次中斷 payload 為 person/signal=%s" % (rc, -sig, hook_gone, pl_ok)
    if not ok:
        why += " stderr=" + err[-300:]
    return dict(ok=ok, why=why)


GROUPS = [
    ("sigint", signal.SIGINT, False, 100),  # AC-2：100 次
    ("sigint", signal.SIGINT, True, 20),    # 啟動時 SIGINT 已被忽略（shell `&`）
    ("sigterm", signal.SIGTERM, False, 10),  # AC-4：第二個訊號為 SIGTERM
    ("sigterm", signal.SIGTERM, True, 10),
]
jobs = [(n, s, ig, i) for (n, s, ig, cnt) in GROUPS for i in range(cnt)]
t_start = time.time()
with cf.ThreadPoolExecutor(max_workers=8) as ex:
    results = list(ex.map(run, jobs))
elapsed = time.time() - t_start

fails = {}
counts = {}
idx = 0
for (n, s, ig, cnt) in GROUPS:
    key = (n, ig)
    rs = results[idx: idx + cnt]
    idx += cnt
    f = [r["why"] for r in rs if not r["ok"]]
    counts[key] = (cnt, len(f))
    fails[key] = f

fail = 0
def line(tag, label, key):
    global fail
    cnt, nf = counts[key]
    if nf == 0:
        print("PASS %s %s：%d 次 0 失敗" % (tag, label, cnt))
    else:
        fail = 1
        print("FAIL %s %s：%d 次中 %d 次失敗" % (tag, label, cnt, nf))
        for w in fails[key][:3]:
            print("    " + w)

print("負載：8 份同時執行，總耗時 %.1f 秒" % elapsed)
line(2, "第二次 SIGINT 以 SIGINT 結束、kill hook（連續 100 次）", ("sigint", False))
line("2b", "啟動時 SIGINT 已被忽略，第二次 SIGINT 仍以 SIGINT 結束", ("sigint", True))
print("SKIP 1 修正前必失敗、修正後必通過的回歸測試屬 cargo 測試，本機不能編譯（原始碼證據，未黑箱：rg -n 'second_sigint_ends_process_when_sigint_was_ignored_at_start' oh-my-moda/crates/oh-my-moda-cli/tests/sa118_interrupt.rs）")
print("SKIP 3 sa118_interrupt、turn_interrupt 既有測試屬 cargo 測試，本機不能編譯（以 CI 為準）")
line(4, "第二個訊號為 SIGTERM，以 SIGTERM 結束、kill hook", ("sigterm", False))
line("4b", "啟動時 SIGTERM 已被忽略，第二個 SIGTERM 仍以 SIGTERM 結束", ("sigterm", True))
srv.shutdown()
sys.exit(fail)
PY
