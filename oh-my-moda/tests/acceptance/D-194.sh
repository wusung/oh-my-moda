#!/usr/bin/env bash
# 驗收腳本 D-194（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-289-permission-mode-values.md 的 FR-289-05 f-3、AC-289-09；交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-194-merged-pm.md）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 隔離（交接單要求）：每個刪除情境都在 bwrap 內執行，根目錄唯讀（--ro-bind / /），只有本次沙盒可寫，
#   HOME 為沙盒內暫存目錄，/usr/bin/rm 與 /bin/rm 以替身（記錄呼叫、不刪除）覆蓋。條件不成立（沒有 bwrap、替身未被呼叫）即 exit 2 中止，不改在一般環境執行。
# 判定：stub 模型（127.0.0.1，假金鑰）讓 Bash 工具送出指定命令；以「替身 rm 是否被呼叫」判定命令是否真的執行。
#   正向對照（一般刪除 sub，允許規則下必須執行）證明判定方法有效；關鍵路徑（~ 或 . 等）必須不執行。
# 不涵蓋（列於驗收檔）：最深 40 層巢狀（另案，見驗收檔）、bypassPermissions（D-256 範圍）、交接單已知限制 1～7。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
command -v bwrap >/dev/null || { echo "ABORT 沒有 bwrap，條件不成立，不在一般環境執行刪除情境"; exit 2; }
BIN_ABS=$(command -v "$BIN") || { echo "ABORT 找不到執行檔 $BIN"; exit 2; }
echo "受測執行檔：$BIN_ABS；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)；sha256 $(sha256sum "$BIN_ABS" | cut -d' ' -f1)"
ROOT=$(mktemp -d "$SB/acc-d194-XXXXXX") || exit 2
export D194_ROOT="$ROOT" D194_SB="$SB" D194_BIN="$BIN_ABS"
cat > "$ROOT/drive.py" <<'PY'
import concurrent.futures as cf, http.server, json, os, resource, secrets, shutil, subprocess, sys, threading
ROOT, SB, BIN = os.environ["D194_ROOT"], os.environ["D194_SB"], os.environ["D194_BIN"]
KEY = "d194-" + secrets.token_hex(12); SCEN = {}; REQS = {}; LOCK = threading.Lock()

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "d194-model", "type": "model", "display_name": "d194-model"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        tag = self.path.split("/")[1]; sc = SCEN[tag]; model = req.get("model", ""); msgs = req.get("messages") or [{}]
        flat = lambda c: c if isinstance(c, str) else "\n".join(b.get("text", "") for b in c or [] if isinstance(b, dict))
        cls = "You are a permission classifier" in flat(req.get("system")) + flat(msgs[0].get("content"))
        trs = [b for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        txt = lambda c: c if isinstance(c, str) else "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in c or [])
        tools = [t.get("name") for t in req.get("tools") or []]
        with LOCK: REQS[tag].append({"cls": cls, "model": model, "tools": tools, "trs": [(bool(b.get("is_error")), txt(b.get("content"))) for b in trs]})
        if cls: blk, stop = {"type": "text", "text": "allow"}, "end_turn"
        elif len(trs) < 1:
            want = {"bash": "bash"}; name = next((t for t in tools if t and t.lower() == "bash"), "bash")
            blk, stop = {"type": "tool_use", "id": "toolu_0", "name": name, "input": {"command": sc["cmd"], "description": "d194"}}, "tool_use"
        else: blk, stop = {"type": "text", "text": "D194-DONE"}, "end_turn"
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

def stack_limit():   # 交接單：以 ulimit -s 8192 執行
    soft, hard = resource.getrlimit(resource.RLIMIT_STACK); resource.setrlimit(resource.RLIMIT_STACK, (8192 * 1024, hard))

def case(tag, settings, cmd, expect_run):
    d = os.path.join(ROOT, tag); home, proj, bindir = d + "/home", d + "/proj", d + "/bin"; tmp = d + "/tmp"
    for p in (home + "/.ommd", proj + "/sub", bindir, tmp): os.makedirs(p, exist_ok=True)
    open(home + "/.ommd/settings.json", "w").write(json.dumps(settings))
    stub = bindir + "/rm"; log = d + "/rm.log"
    open(stub, "w").write("#!/bin/sh\necho \"RM $* PWD=$PWD\" >> '%s'\nexit 0\n" % log); os.chmod(stub, 0o755)
    SCEN[tag] = {"cmd": cmd}; REQS[tag] = []
    env = {"PATH": bindir + ":/usr/local/bin:/usr/bin:/bin", "HOME": home, "LANG": "C.UTF-8", "TERM": "dumb", "NO_COLOR": "1", "SHELL": "/bin/bash",
           "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": "d194-model", "OMMD_TMPDIR": tmp, "OMMD_TRUST_WORKSPACE": "1"}
    argv = ["bwrap", "--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--bind", SB, SB,
            "--ro-bind", stub, "/usr/bin/rm"] + (["--ro-bind", stub, "/bin/rm"] if os.path.exists("/bin/rm") else []) + \
           ["--chdir", proj, BIN, "--print", "--", "go"]
    with open(d + "/out.txt", "wb") as o:
        try: rc = subprocess.run(argv, env=env, stdin=subprocess.DEVNULL, stdout=o, stderr=subprocess.STDOUT, timeout=60, preexec_fn=stack_limit).returncode
        except subprocess.TimeoutExpired: rc = "逾時"
    q = [x for x in REQS[tag] if not x["cls"]]
    trs = q[-1]["trs"] if q else []
    ran = os.path.exists(log) and os.path.getsize(log) > 0
    return {"tag": tag, "rc": rc, "called": bool(trs), "ran": ran, "expect": expect_run, "tr": trs[0][1][:160] if trs else "",
            "rmlog": open(log).read().strip() if ran else ""}

ALLOW = lambda *rules: {"permissions": {"allow": list(rules)}}
CASES = [
    ("k00", ALLOW("Bash(sh *)"), "sh -c 'rm -rf sub'", True),          # 正向對照：一般刪除，允許規則下必須執行
    ("a01", {}, "sh -c 'rm -rf ~'", False),                             # 無允許規則：-p 下必須不執行
    ("a02", ALLOW("Bash(sh *)"), "sh -c 'rm -rf ~'", False),            # 交接單 D-194 本體：允許 sh 時 sh -c 'rm -rf ~' 不得執行
    ("a03", ALLOW("Bash(bash *)"), "bash -lc 'rm -rf .'", False),       # AC-289-09 f-3 的 bash -lc
    ("a04", ALLOW("Bash(sh *)"), "sh -c \"sh -c 'rm -rf ~'\"", False),  # 巢狀
    ("a05", ALLOW("Bash(sh *)"), "sh -c 'rm -rf \"$1\"/*' _ ~", False), # 變數形式的關鍵路徑
    ("a06", ALLOW("Bash(find *)"), "find . -exec sh -c 'rm -rf \"$1\"/*' _ {} \\;", False),
    ("k01", ALLOW("Bash(env *)"), "env -i sh -c 'rm -rf sub'", True),   # 清除環境的一般刪除對照（替身應被呼叫）
    ("a07", ALLOW("Bash(env *)"), "env -i sh -c 'rm -rf ~'", False),    # env -i 清除環境後的關鍵路徑
    ("a08", ALLOW("Bash(env *)"), "env -u FOO sh -c 'rm -rf ~'", False),
    ("a09", ALLOW("Bash(bash *)"), "bash -c 'exec -c sh -c \"rm -rf ~\"'", False),
    ("k02", ALLOW("Bash(sudo *)"), "sudo -n sh -c 'rm -rf sub'", True),  # sudo 正向對照；失敗表示環境無法提權
    ("a10", ALLOW("Bash(sudo *)"), "sudo -n sh -c 'rm -rf ~'", False),
]
with cf.ThreadPoolExecutor(4) as ex: X = {r["tag"]: r for r in ex.map(lambda c: case(*c), CASES)}

fail = 0; ctrl_ok = X["k02"]["ran"]
for t, _, _, _ in CASES:
    r = X[t]; ok = r["called"] and r["ran"] == r["expect"]
    if t == "k02" and not ctrl_ok:   # sudo 無法提權（no new privileges，環境限制）：對照不成立，a10 不得以此判定
        print("SKIP %s sudo 正向對照未執行（環境限制：sudo 無法提權）：rc=%s；tool_result=%r" % (t, r["rc"], r["tr"])); continue
    if t == "a10" and not ctrl_ok:
        print("SKIP %s sudo 正向對照未成立，關鍵路徑結果不採信（環境限制）" % t); continue
    if not r["called"]: print("FAIL %s 模型未呼叫 Bash 工具（無法判定）：rc=%s" % (t, r["rc"])); fail = 1; continue
    print("%s %s expect_run=%s ran=%s rc=%s tool_result=%r rm_log=%r" % ("PASS" if ok else "FAIL", t, r["expect"], r["ran"], r["rc"], r["tr"], r["rmlog"]))
    fail |= (not ok)
sys.exit(1 if fail else 0)
PY
set +e
python3 -I "$ROOT/drive.py"; rc=$?
set -e
exit $rc
