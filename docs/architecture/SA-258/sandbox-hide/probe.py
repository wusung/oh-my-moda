"""沙箱內的命令能否讀到執行期間才寫入的憑證檔。假金鑰、隔離 HOME、本機 stub，不連外。
用法：由 run.sh 以清空的環境執行；每個情境一個新的 HOME。不能套外層 bwrap：巢狀 user namespace 會讓 ommd 的沙箱停用。"""
import json, os, pathlib, subprocess, sys, tempfile, threading, time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

OLD, NEW = "FAKE-OLD-KEY-1111", "FAKE-NEW-KEY-2222"
COMMAND = {}
BASE = sys.argv[1]

class Stub(BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def reply(self, kind, body):
        self.send_response(200); self.send_header("content-type", kind)
        self.send_header("content-length", str(len(body))); self.end_headers(); self.wfile.write(body)
    def do_GET(self):
        self.reply("application/json", b'{"data":[{"id":"m1","max_input_tokens":200000,"max_tokens":8000}]}')
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers["content-length"])))
        done = any(b.get("type") == "tool_result" for m in req["messages"] if isinstance(m["content"], list) for b in m["content"])
        if done:
            COMMAND["result"] = json.dumps([b.get("content") for m in req["messages"] if isinstance(m["content"], list) for b in m["content"] if b.get("type") == "tool_result"], ensure_ascii=False)
            block, delta, stop = {"type": "text", "text": ""}, {"type": "text_delta", "text": "done"}, "end_turn"
        else:
            block = {"type": "tool_use", "id": "toolu_1", "name": "bash", "input": {}}
            delta, stop = {"type": "input_json_delta", "partial_json": json.dumps({"command": COMMAND["text"]})}, "tool_use"
        events = [{"type": "message_start", "message": {"id": "msg", "role": "assistant", "content": [], "usage": {"input_tokens": 1, "output_tokens": 1}}},
                  {"type": "content_block_start", "index": 0, "content_block": block}, {"type": "content_block_delta", "index": 0, "delta": delta},
                  {"type": "content_block_stop", "index": 0}, {"type": "message_delta", "delta": {"stop_reason": stop}, "usage": {"output_tokens": 2}}, {"type": "message_stop"}]
        self.reply("text/event-stream", "".join(f"event: {e['type']}\ndata: {json.dumps(e)}\n\n" for e in events).encode())

server = ThreadingHTTPServer(("127.0.0.1", 0), Stub)
threading.Thread(target=server.serve_forever, daemon=True).start()
URL = f"http://127.0.0.1:{server.server_port}"

def scenario(name, target, before, during, deny=()):
    """target：沙箱內反覆讀取的 glob（相對 HOME）。回傳動作前、後各看到的內容。"""
    home = pathlib.Path(tempfile.mkdtemp(prefix="home.", dir=BASE)); work = pathlib.Path(tempfile.mkdtemp(prefix="work.", dir=BASE))
    env = {"HOME": str(home), "PATH": os.environ["PATH"], "OMMD_BASE_URL": URL, "OMMD_AUTH_TOKEN": "FAKE-ENV-TOKEN", "OMMD_TRUST_WORKSPACE": "1", "LANG": "C.UTF-8"}
    (home / ".claude").mkdir()
    (home / ".claude/settings.json").write_text(json.dumps({"sandbox": {"enabled": True, "filesystem": {"denyRead": list(deny)}}}))
    login = lambda wrap=(): subprocess.run([*wrap, "timeout", "30", "ommd", "auth", "login"], input=NEW + "\n", text=True, env=env, cwd=work, capture_output=True)
    before(home, login)
    COMMAND["text"] = ("for i in $(seq 1 60); do echo \"$(cat $HOME/%s 2>&1 | tr -d ' \\n' | cut -c1-260)\" >> log.txt; [ -e stop ] && break; sleep 0.1; done" % target)
    run = subprocess.Popen(["timeout", "60", "ommd", "-p", "go", "--model", "m1", "--permission-mode", "bypassPermissions"], env=env, cwd=work, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    log = work / "log.txt"; deadline = time.time() + 40
    while not log.exists() and time.time() < deadline and run.poll() is None: time.sleep(0.05)
    if not log.exists():
        print(f"== {name}\n   未執行：{COMMAND.get('result')}"); return
    time.sleep(0.5); first = log.read_text().splitlines()
    note = during(home, login); time.sleep(1.0); count = len(log.read_text().splitlines()); time.sleep(0.5)
    (work / "stop").touch(); out = run.communicate(timeout=60)[0]
    assert "sandbox unavailable" not in out, "沙箱沒有啟用，結果無效"
    last = log.read_text().splitlines()[count:]
    show = lambda lines: " / ".join(dict.fromkeys((l or "（空）").replace(str(home), "~") for l in lines))
    leaked = [k for k in (OLD, NEW) if k in "".join(last)]
    print(f"== {name}\n   主機動作：{note}\n   動作前沙箱看到：{show(first)}\n   動作後沙箱看到：{show(last)}\n   結論：{'讀得到 ' + ','.join(leaked) if leaked else '讀不到'}", flush=True)

CRED = ".ommd/.credentials.json"
def put(rel, text=OLD):
    def go(home, login):
        p = home / rel; p.parent.mkdir(parents=True, exist_ok=True); p.write_text(text); p.chmod(0o600)
    return go
def seed(home, login):
    out = login(); assert (home / CRED).exists(), out.stdout + out.stderr
    p = home / CRED; p.write_text(p.read_text().replace(NEW, OLD))
def relogin(home, login):
    out = login(); return f"ommd auth login 結束碼 {out.returncode}，新金鑰已寫入={NEW in (home / CRED).read_text()}"
def rename(rel):
    def go(home, login):
        p = home / rel; p.parent.mkdir(parents=True, exist_ok=True)
        t = p.parent / ".tmpX"; t.write_text(NEW); t.rename(p); return f"建立暫存檔後改名為 ~/{rel}"
    return go
def overwrite(home, login):
    p = home / CRED; p.write_text(p.read_text().replace(OLD, NEW)); return "原地覆寫，不改名"
def nothing(home, login): return "無"
def killed(home, login):
    seed(home, login)
    login(["strace", "-f", "-qq", "-o", "/dev/null", "-e", "trace=rename,renameat,renameat2", "-e", "inject=rename,renameat,renameat2:signal=SIGKILL:error=EINTR"])
    left = [p.name for p in (home / ".ommd").iterdir() if p.name != ".credentials.json"]
    print(f"   （中斷後 ~/.ommd 的其他檔案：{left}）", flush=True)

ALL = {
 "A 對照：檔案已存在，期間沒有動作": (CRED, seed, nothing),
 "B 檔案已存在，期間重新登入（改名取代）": (CRED, seed, relogin),
 "B-對照：檔案已存在，期間原地覆寫": (CRED, seed, overwrite),
 "C 開始時檔案不存在，期間登入": (CRED, nothing, relogin),
 "D 登入在改名前被 SIGKILL，之後才開始的命令讀暫存檔": (".ommd/.tmp*", killed, nothing),
 "E 隱藏整個目錄（已存在），期間在目錄內改名取代": (".ommd/company/account.json", put(".ommd/company/account.json"), rename(".ommd/company/account.json"), ["~/.ommd/company"]),
 "F 隱藏整個目錄，但開始時目錄不存在，期間建立並寫入": (".ommd/company/account.json", nothing, rename(".ommd/company/account.json"), ["~/.ommd/company"]),
 "G 隱藏整個目錄（已存在但是空的），期間寫入": (".ommd/company/account.json", lambda h, l: (h / ".ommd/company").mkdir(parents=True), rename(".ommd/company/account.json"), ["~/.ommd/company"]),
}
print(subprocess.run(["timeout", "10", "ommd", "--version"], capture_output=True, text=True).stdout.strip(), "/", os.uname().release)
for name, spec in ALL.items():
    try: scenario(name, *spec)
    except Exception as e: print(f"== {name}\n   PROBE 失敗：{type(e).__name__}: {e}", flush=True)
