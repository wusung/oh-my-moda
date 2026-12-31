"""NFR-073-01 與 AC-073-13 實測。用法：python3 -I m.py <ommd> <暫存根目錄>；隔離 HOME、假權杖，只連 127.0.0.1。"""
import json, os, re, socket, statistics as st, subprocess, sys, tempfile, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
OMMD, ROOT = sys.argv[1:3]

def session(sandbox, commands, setup=None):
    base = Path(tempfile.mkdtemp(prefix="m-", dir=ROOT))
    for d in "home/.ommd registry work sessions memory scratch tmp interrupts".split(): (base/d).mkdir(parents=True)
    perms = {"allow": ["Bash"]}
    (base/"home/.ommd/settings.json").write_text(json.dumps({"sandbox": sandbox, "permissions": perms}))
    times, results, sent = [], [], [None]
    class H(BaseHTTPRequestHandler):
        def log_message(self, *a): pass
        def do_GET(self): self.send_error(404)
        def do_POST(self):
            now = time.perf_counter()
            req = json.loads(self.rfile.read(int(self.headers["content-length"])))
            done = [b for m in req["messages"] if isinstance(m["content"], list) for b in m["content"] if b["type"] == "tool_result"]
            n = len(done)
            if n > len(results):
                times.append((now - sent[0]) * 1000); results.append((done[-1]["content"], bool(done[-1].get("is_error"))))
            content, stop = ({"type": "text", "text": "DONE"}, "end_turn")
            if n < len(commands): content, stop = ({"type": "tool_use", "id": f"t{n}", "name": "bash", "input": {"command": commands[n]}}, "tool_use")
            body = json.dumps({"id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [content], "stop_reason": stop,
                               "usage": {"input_tokens": 1, "output_tokens": 1}}).encode()
            self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(body))); self.end_headers()
            sent[0] = time.perf_counter(); self.wfile.write(body)
    srv = ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
    extra = setup(base) if setup else None
    env = {"PATH": "/usr/local/bin:/usr/bin:/bin", "LC_ALL": "C.UTF-8", "HOME": str(base/"home"), "OMMD_TEST_REGISTRY_ROOT": str(base/"registry"),
           "TMPDIR": str(base/"tmp"), "OMMD_SESSIONS_DIR": str(base/"sessions"), "OMMD_MEMORY_DIR": str(base/"memory"), "OMMD_TMPDIR": str(base/"scratch"),
           "OMMD_INTERRUPT_DIR": str(base/"interrupts"), "OMMD_BASE_URL": f"http://127.0.0.1:{srv.server_port}", "OMMD_AUTH_TOKEN": "test-fake-token",
           "OMMD_TRUST_WORKSPACE": "1", "OMMD_MODEL": "moda"}
    r = subprocess.run([OMMD, "-p", "go"], env=env, cwd=base/"work", stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=120)
    srv.shutdown()
    if len(results) != len(commands): sys.exit(f"只收到 {len(results)}/{len(commands)} 個結果：{r.stdout[-500:]}\n{r.stderr[-1500:]}")
    return times, results, extra

def overhead():
    n, times = 12, {False: [], True: []}
    for _ in range(4):
        for on in (False, True):
            t, res, _ = session({"enabled": on}, [f"true {i}" for i in range(n)])
            assert not any(e for _, e in res), res[0]
            times[on] += t[1:]
    base = ["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--unshare-user", "--disable-userns", "--unshare-pid", "--unshare-net", "true"]
    def direct(cmd):
        out = []
        for _ in range(40):
            s = time.perf_counter(); subprocess.run(cmd, check=True); out.append((time.perf_counter() - s) * 1000)
        return st.median(out)
    off, on = st.median(times[False]), st.median(times[True]); bw = direct(["bwrap"] + base) - direct(["true"])
    print(f"每命令中位數：關 {off:.1f} ms，開 {on:.1f} ms，差 {on-off:.1f} ms；bwrap 本身 {bw:.1f} ms；ommd 額外 {on-off-bw:.1f} ms（各 {len(times[True])} 次）")
    print("NFR-073-01", "PASS" if on - off - bw <= 20 else "FAIL")

PY_C = """import socket; s=socket.socket(socket.AF_UNIX); s.settimeout(3); s.connect("s.sock"); print("CONNECTED")"""
URING = """import ctypes; l=ctypes.CDLL(None,use_errno=True); b=ctypes.create_string_buffer(120); r=l.syscall(425,1,b); print("URING",r,ctypes.get_errno())"""
def q(code, sh=False):
    p = f"python3 -c '{code}' 2>&1"
    return f'''sh -c "{p.replace(chr(34), chr(92)+chr(34))}"''' if sh else p
CMDS = {"curl": "curl -s -m 5 --unix-socket ./s.sock http://x/ && echo CONNECTED || echo FAILED", "python": q(PY_C), "sh python": q(PY_C, True),
        "dgram": q("import socket; socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM); print(\"CREATED\")"),
        "socketpair": q("import socket; socket.socketpair(); print(\"PAIR-OK\")"), "io_uring": q(URING)}

def unix_and_proxy():
    hits = {"unix": 0, "tcp": 0}
    def serve(s, key):
        while True:
            c, _ = s.accept(); hits[key] += 1
            try: c.settimeout(2); c.recv(4096); c.sendall(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nhi")
            except OSError: pass
            c.close()
    tcp = socket.create_server(("127.0.0.1", 0)); port = tcp.getsockname()[1]
    threading.Thread(target=serve, args=(tcp, "tcp"), daemon=True).start()
    outside = {}
    def setup(base):
        w = base/"work"; cwd = os.getcwd(); os.chdir(w); u = socket.socket(socket.AF_UNIX); u.bind("s.sock"); u.listen(8); os.chdir(cwd)
        threading.Thread(target=serve, args=(u, "unix"), daemon=True).start()
        for k, c in CMDS.items(): outside[k] = subprocess.run(["bash", "-c", c], cwd=w, capture_output=True, text=True).stdout.strip()
        outside["hits"] = hits["unix"]; hits["unix"] = 0
    net = lambda host: f"curl -f --noproxy '' -s -m 5 http://{host}:{port}/ >/dev/null && echo NET-OK || echo NET-FAIL"
    cmds = list(CMDS.values()) + [net("127.0.0.1"), net("localhost")]
    _, res, _ = session({"enabled": True, "network": {"allowedDomains": ["127.0.0.1"]}}, cmds, setup)
    ok = True
    def check(name, cond, shown):
        nonlocal ok; ok &= bool(cond); print("ok  " if cond else "FAIL", name, "|", str(shown).replace("\n", " ")[-230:])
    inside = dict(zip(list(CMDS) + ["allowed", "unlisted"], (t for t, _ in res)))
    for k in ("curl", "python", "sh python"): check(f"沙箱外 {k} 連得到", "CONNECTED" in outside[k], outside[k])
    check("沙箱外計數 3", outside["hits"] == 3, outside["hits"])
    check("curl 擋下", "FAILED" in inside["curl"] and "CONNECTED" not in inside["curl"], inside["curl"])
    for k in ("python", "sh python"): check(f"{k} EPERM", "Operation not permitted" in inside[k] and "CONNECTED" not in json.loads(inside[k])["stdout"].splitlines(), inside[k])
    check("dgram 擋下（外面可建立）", "CREATED" in outside["dgram"] and "Operation not permitted" in inside["dgram"], inside["dgram"])
    check("socketpair 可用", "PAIR-OK" in inside["socketpair"], inside["socketpair"])
    if re.search(r"URING \d", outside["io_uring"]): check("io_uring EPERM", "URING -1 1" in inside["io_uring"], inside["io_uring"])
    else: print("無法驗證 io_uring：沙箱外也失敗", outside["io_uring"])
    check("沙箱內 unix 計數 0", hits["unix"] == 0, hits["unix"])
    check("允許的主機可連", "NET-OK" in inside["allowed"], inside["allowed"])
    check("未列入的主機擋下", "NET-FAIL" in inside["unlisted"] and hits["tcp"] == 1, f"{inside['unlisted']} tcp={hits['tcp']}")
    print("AC-073-13", "PASS" if ok else "FAIL")

print(subprocess.run([OMMD, "--version"], capture_output=True, text=True, timeout=30, stdin=subprocess.DEVNULL, env={"PATH": "/usr/bin", "HOME": ROOT}).stdout.strip())
unix_and_proxy(); overhead()
