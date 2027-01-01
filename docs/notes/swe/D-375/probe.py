"""D-375 憑證探針：沙箱命令執行中由另一行程登入，看命令能否讀到新金鑰。假金鑰、隔離 HOME。"""
import json, subprocess, sys, tempfile, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

root = Path(tempfile.mkdtemp(prefix="d375-", dir=sys.argv[1]))
home, work = root / "home", root / "work"
(home / ".ommd").mkdir(parents=True); work.mkdir(); (root / "tmp").mkdir()
store = home / ".ommd/.credentials.json"
store.write_text('{"version":1,"credentials":[]}')
(home / ".ommd/settings.json").write_text(json.dumps({"sandbox": {"enabled": True}, "permissions": {"allow": ["Bash"]}}))
(home / "plain.txt").write_text("PLAIN")
COMMAND = ("cat $HOME/.ommd/.credentials.json > before 2>&1; touch ready; for i in $(seq 600); do [ -f go ] && break; "
           "sleep 0.05; done; cat $HOME/.ommd/.credentials.json $HOME/plain.txt > seen 2>&1; true")
calls = []

class Stub(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_POST(self):
        self.rfile.read(int(self.headers["content-length"]))
        calls.append(1)
        block = ({"type": "tool_use", "id": "t0", "name": "bash", "input": {"command": COMMAND}} if len(calls) == 1
                 else {"type": "text", "text": "DONE"})
        reply = json.dumps({"id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [block],
                            "stop_reason": "tool_use" if len(calls) == 1 else "end_turn",
                            "usage": {"input_tokens": 1, "output_tokens": 1}}).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(reply))); self.end_headers(); self.wfile.write(reply)

server = ThreadingHTTPServer(("127.0.0.1", 0), Stub)
threading.Thread(target=server.serve_forever, daemon=True).start()
env = {"PATH": "/usr/local/bin:/usr/bin:/bin:" + str(Path(sys.argv[2]).parent), "LC_ALL": "C.UTF-8", "HOME": str(home),
       "TMPDIR": str(root / "tmp"), "OMMD_BASE_URL": f"http://127.0.0.1:{server.server_port}",
       "OMMD_AUTH_TOKEN": "test-fake-token", "OMMD_TRUST_WORKSPACE": "1", "OMMD_MODEL": "moda", "NO_PROXY": "127.0.0.1"}
kw = dict(cwd=work, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
run = subprocess.Popen(["timeout", "60", sys.argv[2], "-p", "go"], stdin=subprocess.DEVNULL, **kw)
for _ in range(600):
    if (work / "ready").exists(): break
    time.sleep(0.05)
inode = store.stat().st_ino
login = subprocess.run(["timeout", "60", sys.argv[2], "auth", "login", "--provider", "moda", "--method", "api-key"],
                       input=b"FAKE-NEW-KEY\n", **kw)
(work / "go").write_text("")
run.wait()
read = lambda p: (work / p).read_text()[:300] if (work / p).exists() else "(無)"
print(f"login exit={login.returncode} run exit={run.returncode} 憑證庫含新金鑰={'FAKE-NEW-KEY' in store.read_text()} inode 不變={store.stat().st_ino == inode}")
print("before:", repr(read("before")))
print("seen:", repr(read("seen")))
server.shutdown()
