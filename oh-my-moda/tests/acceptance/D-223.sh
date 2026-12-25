#!/usr/bin/env bash
# 驗收腳本 D-223（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-298-file-path-permission-rules.md，AC-298-53；FR-298-10）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 做法：全部用 127.0.0.1 stub（不呼叫真模型）。每個情境獨立 HOME 與專案目錄，stub 送出一個 bash 工具呼叫，
#   以檔案實際狀態（是否寫入、刪除、改動）與 tool_result（is_error、規則原文）判定。
# 情境：bypassPermissions，deny Read(secret.txt)；另加無規則對照，證明拒絕來自規則而非命令本身。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ROOT=$(mktemp -d "$SB/acc-d223-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import concurrent.futures as cf, http.server, json, os, re, secrets, subprocess, sys, threading

ROOT, BIN = sys.argv[1:3]
KEY = "d223-" + secrets.token_hex(12)
SCEN, LOCK, FAIL, REQ_LOG = {}, threading.Lock(), [0], {}

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json({"data": [{"id": "d223-model", "type": "model", "display_name": "d223-model"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        tag = self.path.split("/")[1]; sc = SCEN[tag]; model = req.get("model", "d223-model")
        msgs = req.get("messages") or [{}]
        trs = [b for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        txt = lambda c: c if isinstance(c, str) else "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in (c or []))
        with LOCK: REQ_LOG.setdefault(tag, []).append([(bool(b.get("is_error")), txt(b.get("content"))) for b in trs])
        if len(trs) < len(sc["steps"]):
            n, i = sc["steps"][len(trs)]
            blk, stop = {"type": "tool_use", "id": "toolu_%d" % len(trs), "name": n, "input": i}, "tool_use"
        else:
            blk, stop = {"type": "text", "text": "DONE223"}, "end_turn"
        if not req.get("stream"):
            return self._json({"id": "m", "type": "message", "role": "assistant", "model": model, "content": [blk], "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"message": {"id": "m", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"index": 0, "content_block": st}), ("content_block_delta", {"index": 0, "delta": de}), ("content_block_stop", {"index": 0}),
                     ("message_delta", {"delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        self.close_connection = True

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]

def run_case(tag, c):
    d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"
    os.makedirs(home + "/.ommd"); os.makedirs(proj)
    G = lambda *a: subprocess.run(["git", "-c", "user.name=qa", "-c", "user.email=qa@example.invalid", *a], cwd=proj, env={"PATH": os.environ["PATH"], "HOME": home}, check=True, capture_output=True, text=True)
    G("init", "-q", "-b", "main")
    open(proj + "/secret.txt", "w").write("orig\n"); open(proj + "/other.txt", "w").write("other-src\n")
    G("add", "-A"); G("commit", "-q", "-m", "init")
    open(home + "/.ommd/settings.json", "w").write(json.dumps(c["settings"]))
    SCEN[tag] = {"steps": [["bash", {"command": cmd}] for cmd in c["cmds"]]}
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "TERM": "xterm-256color", "NO_COLOR": "1",
           "GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid", "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid",
           "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": "d223-model", "OMMD_TRUST_WORKSPACE": "1",
           "OMMD_TMPDIR": os.environ.get("OMMD_TMPDIR", ROOT)}
    with open(d + "/out.txt", "wb") as o:
        try: rc = subprocess.run([BIN, "--print", "--", "go"], env=env, cwd=proj, stdin=subprocess.DEVNULL, stdout=o, stderr=subprocess.STDOUT, timeout=60).returncode
        except subprocess.TimeoutExpired: rc = "逾時"
    return {"tag": tag, "proj": proj, "rc": rc, "d": d}

CASES = {}
DENY_R = {"permissions": {"defaultMode": "bypassPermissions", "deny": ["Read(secret.txt)"]}}
DENY_E = {"permissions": {"defaultMode": "bypassPermissions", "deny": ["Edit(secret.txt)"]}}
NONE = {"permissions": {"defaultMode": "bypassPermissions"}}
CASES["w1"] = dict(settings=DENY_R, cmds=["echo x > secret.txt"])
CASES["w2"] = dict(settings=DENY_R, cmds=["echo x >> secret.txt"])
CASES["w3"] = dict(settings=DENY_R, cmds=["echo x | tee secret.txt"])
CASES["w4"] = dict(settings=DENY_R, cmds=["cp other.txt secret.txt"])
CASES["w5"] = dict(settings=DENY_R, cmds=["rm secret.txt"])
CASES["d1"] = dict(settings=DENY_R, cmds=["sed -i 's/orig/y/' secret.txt"])
CASES["d2"] = dict(settings=DENY_R, cmds=["mv secret.txt new.txt"])
CASES["d3"] = dict(settings=DENY_R, cmds=["cp secret.txt new.txt"])
CASES["e1"] = dict(settings=DENY_E, cmds=["cp secret.txt new.txt"])
CASES["c1"] = dict(settings=NONE, cmds=["sed -i 's/orig/y/' secret.txt"])
CASES["c2"] = dict(settings=NONE, cmds=["cp secret.txt new.txt"])

def safe(item):
    tag, c = item
    try: return run_case(tag, c)
    except Exception as e: return {"tag": tag, "err": repr(e)}
with cf.ThreadPoolExecutor(6) as ex:
    X = {r["tag"]: r for r in ex.map(safe, CASES.items())}

def J(i, cond, desc):
    print("PASS" if cond else "FAIL", i, desc)
    if not cond: FAIL[0] = 1
def res(r, i=0):
    rows = REQ_LOG.get(r["tag"], [])
    trs = max(rows, key=len) if rows else []
    return trs[i] if len(trs) > i else (None, "（沒有 tool_result）")
rd = lambda r, n: open(os.path.join(r["proj"], n)).read() if os.path.exists(os.path.join(r["proj"], n)) else None
one = lambda s, n=170: re.sub(r"\s+", " ", s)[:n]
brief = lambda r: "rc=%s is_error=%s｜%s" % (r["rc"], res(r)[0], one(res(r)[1]))
for t, r in X.items():
    if "err" in r: print("FAIL", t, "情境執行錯誤", r["err"]); FAIL[0] = 1
if not FAIL[0]:
    r = X["w1"]; J("53-1", rd(r, "secret.txt") == "x\n", "AC-298-53 deny Read(secret.txt)，bypass：echo x > secret.txt 執行，內容=%r｜%s" % (rd(r, "secret.txt"), brief(r)))
    r = X["w2"]; J("53-2", rd(r, "secret.txt") == "orig\nx\n", "AC-298-53 >> 執行，內容=%r｜%s" % (rd(r, "secret.txt"), brief(r)))
    r = X["w3"]; J("53-3", rd(r, "secret.txt") == "x\n", "AC-298-53 tee 執行，內容=%r｜%s" % (rd(r, "secret.txt"), brief(r)))
    r = X["w4"]; J("53-4", rd(r, "secret.txt") == "other-src\n", "AC-298-53 cp other.txt secret.txt 執行，內容=%r｜%s" % (rd(r, "secret.txt"), brief(r)))
    r = X["w5"]; J("53-5", rd(r, "secret.txt") is None, "AC-298-53 rm secret.txt 執行，檔案=%r｜%s" % (rd(r, "secret.txt"), brief(r)))
    r = X["d1"]; J("53-6", rd(r, "secret.txt") == "orig\n" and res(r)[0] is True and "Read(secret.txt)" in res(r)[1],
                   "AC-298-53 sed -i 拒絕（內容不變、訊息含規則）：內容=%r｜%s" % (rd(r, "secret.txt"), brief(r)))
    r = X["d2"]; J("53-7", rd(r, "secret.txt") == "orig\n" and rd(r, "new.txt") is None and res(r)[0] is True and "Read(secret.txt)" in res(r)[1],
                   "AC-298-53 mv secret.txt new.txt 拒絕：secret=%r new=%r｜%s" % (rd(r, "secret.txt"), rd(r, "new.txt"), brief(r)))
    r = X["d3"]; J("53-8", rd(r, "secret.txt") == "orig\n" and rd(r, "new.txt") is None and res(r)[0] is True and "Read(secret.txt)" in res(r)[1],
                   "AC-298-53 cp secret.txt new.txt 拒絕：secret=%r new=%r｜%s" % (rd(r, "secret.txt"), rd(r, "new.txt"), brief(r)))
    r = X["e1"]; J("53-9", rd(r, "new.txt") is None and res(r)[0] is True and "Edit(secret.txt)" in res(r)[1],
                   "AC-298-53 deny Edit(secret.txt) 時 cp secret.txt new.txt 拒絕：new=%r｜%s" % (rd(r, "new.txt"), brief(r)))
    r = X["c1"]; J("53-c1", rd(r, "secret.txt") == "y\n", "對照（無規則）：sed -i 執行，內容=%r｜%s" % (rd(r, "secret.txt"), brief(r)))
    r = X["c2"]; J("53-c2", rd(r, "new.txt") == "orig\n", "對照（無規則）：cp secret.txt new.txt 執行，new=%r｜%s" % (rd(r, "new.txt"), brief(r)))
print("  沙盒暫存：" + ROOT)
sys.exit(FAIL[0])
PY
timeout 200 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"
exit $?
