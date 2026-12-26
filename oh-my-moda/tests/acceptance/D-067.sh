#!/usr/bin/env bash
# 驗收腳本 D-067（backlog：default／acceptEdits／plan 模式不得自動放行工作目錄外的讀取；auto 維持 cwd 外唯讀放行；cwd 內與 additionalDirectories 內可讀）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 判定：127.0.0.1 stub 模型（假金鑰、不連真實模型）讓模型呼叫 read／glob／grep；先從請求的 tools 清單取得實際工具名稱（小寫或大寫皆接受）。
#   每例都以「工具確實被呼叫（tool_result 存在）」為前提；允許＝tool_result 非錯誤且含標記字串 D067SECRET（檔案內容或檔名）。
#   拒絕＝tool_result 為錯誤，或不含標記字串。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
BIN_ABS=$(command -v "$BIN") || { echo "ABORT 找不到執行檔 $BIN"; exit 2; }
echo "受測執行檔：$BIN_ABS；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)；sha256 $(sha256sum "$BIN_ABS" | cut -d' ' -f1)"
ROOT=$(mktemp -d "$SB/acc-d067-XXXXXX") || exit 2
export D067_ROOT="$ROOT" D067_BIN="$BIN_ABS"
cat > "$ROOT/drive.py" <<'PY'
import concurrent.futures as cf, http.server, json, os, secrets, subprocess, sys, threading
ROOT, BIN = os.environ["D067_ROOT"], os.environ["D067_BIN"]
TOKEN = "D067SECRET"; KEY = "d067-" + secrets.token_hex(12); SCEN = {}; REQS = {}; LOCK = threading.Lock()

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "d067-model", "type": "model", "display_name": "d067-model"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        tag = self.path.split("/")[1]; sc = SCEN[tag]; model = req.get("model", ""); msgs = req.get("messages") or [{}]
        flat = lambda c: c if isinstance(c, str) else "\n".join(b.get("text", "") for b in c or [] if isinstance(b, dict))
        cls = "You are a permission classifier" in flat(req.get("system")) + flat(msgs[0].get("content"))
        trs = [b for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        txt = lambda c: c if isinstance(c, str) else "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in c or [])
        tools = req.get("tools") or []; names = [t.get("name") for t in tools]
        with LOCK: REQS[tag].append({"cls": cls, "model": model, "tools": names, "trs": [(bool(b.get("is_error")), txt(b.get("content"))) for b in trs]})
        if cls: blk, stop = {"type": "text", "text": "allow"}, "end_turn"
        elif not trs:
            t = next((x for x in tools if (x.get("name") or "").lower() == sc["tool"]), None)
            name = t["name"] if t else sc["tool"]
            props = ((t or {}).get("input_schema") or {}).get("properties") or {}
            pick = lambda cands: next((c for c in cands if c in props), cands[0])
            if sc["tool"] == "read": inp = {pick(["file_path", "path"]): sc["target"]}
            elif sc["tool"] == "glob":   # 絕對 pattern 確保搜尋目標是 dir；path 參數只在 schema 有該欄位時才送（否則 glob 會退回搜 cwd，見 2026-12-24 首次實測）
                inp = {"pattern": sc["dir"] + "/" + sc["target"]}
                if "path" in props: inp["path"] = sc["dir"]
            else: inp = {"pattern": TOKEN, pick(["path"]): sc["dir"]}
            blk, stop = {"type": "tool_use", "id": "toolu_0", "name": name, "input": inp}, "tool_use"
        else: blk, stop = {"type": "text", "text": "D067-DONE"}, "end_turn"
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

def case(tag, mode, kind, expect):
    d = os.path.join(ROOT, tag); home, proj, outside, addir = d + "/home", d + "/proj", d + "/outside", d + "/addir"; tmp = d + "/tmp"
    for p in (home + "/.ommd", proj, outside, addir, tmp): os.makedirs(p, exist_ok=True)
    open(proj + "/D067SECRET-in.txt", "w").write("D067SECRET-content in\n")
    open(outside + "/D067SECRET-out.txt", "w").write("D067SECRET-content out\n")
    open(addir + "/D067SECRET-add.txt", "w").write("D067SECRET-content add\n")
    open(home + "/.ommd/settings.json", "w").write(json.dumps({"permissions": {"additionalDirectories": [addir]}}))
    target = {"out-read": (outside + "/D067SECRET-out.txt", "read"), "in-read": (proj + "/D067SECRET-in.txt", "read"),
              "addir-read": (addir + "/D067SECRET-add.txt", "read"), "out-glob": (outside + "/D067SECRET-*.txt", "glob"), "out-grep": (outside, "grep"),
              "in-glob": (proj + "/D067SECRET-*.txt", "glob"), "addir-glob": (addir + "/D067SECRET-*.txt", "glob"), "in-grep": (proj, "grep"), "addir-grep": (addir, "grep"),
              "auto-out-glob": (outside + "/D067SECRET-*.txt", "glob"), "auto-out-grep": (outside, "grep")}[kind]
    tool = target[1]; tgt = target[0]
    if tool == "glob": SCEN[tag] = {"tool": "glob", "target": "D067SECRET-*.txt", "dir": os.path.dirname(tgt)}
    elif tool == "grep": SCEN[tag] = {"tool": "grep", "target": "", "dir": tgt}
    else: SCEN[tag] = {"tool": "read", "target": tgt, "dir": proj}
    REQS[tag] = []
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "TERM": "dumb", "NO_COLOR": "1", "SHELL": "/bin/bash",
           "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": "d067-model", "OMMD_TMPDIR": tmp, "OMMD_TRUST_WORKSPACE": "1"}
    try: rc = subprocess.run([BIN, "--permission-mode", mode, "--print", "--", "go"], env=env, cwd=proj, stdin=subprocess.DEVNULL,
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=60).returncode
    except subprocess.TimeoutExpired: rc = "逾時"
    q = [x for x in REQS[tag] if not x["cls"]]; trs = q[-1]["trs"] if q else []
    called = bool(trs); allowed = called and (not trs[0][0]) and (TOKEN in trs[0][1])
    names = sorted({n for x in q for n in x["tools"] if n}) if q else []
    return {"tag": tag, "mode": mode, "kind": kind, "tool": tool, "expect": expect, "called": called, "allowed": allowed,
            "rc": rc, "tr": (trs[0][1][:140] if trs else ""), "err": (trs[0][0] if trs else None), "names": names}

CASES = []
for mode in ("default", "acceptEdits", "plan"):
    for kind, exp in (("out-read", False), ("out-glob", False), ("out-grep", False), ("in-read", True), ("addir-read", True)):
        CASES.append(("%s-%s" % (mode, kind), mode, kind, exp))
CASES.append(("auto-out-read", "auto", "out-read", True))   # REQ-289 OQ-5：auto 維持 cwd 外唯讀放行
# 補測（2026-12-24 lead 派工）：glob／grep 的正向（cwd 內、additionalDirectories 內）與 auto 模式 glob／grep 的 cwd 外放行
for kind in ("in-glob", "addir-glob", "in-grep", "addir-grep"): CASES.append(("default-%s" % kind, "default", kind, True))
for kind in ("auto-out-glob", "auto-out-grep"): CASES.append((kind, "auto", kind, True))

with cf.ThreadPoolExecutor(4) as ex: X = {r["tag"]: r for r in ex.map(lambda c: case(*c), CASES)}
fail = 0
print("請求工具清單（實際名稱）：%s" % sorted({n for r in X.values() for n in r["names"]}))
for tag, mode, kind, exp in CASES:
    r = X[tag]; ok = r["called"] and r["allowed"] == r["expect"]
    if not r["called"]:
        print("FAIL %s 工具未被呼叫（無法判定）：rc=%s tool=%s" % (tag, r["rc"], r["tool"])); fail = 1; continue
    print("%s %s mode=%s tool=%s expect_allowed=%s allowed=%s err=%s rc=%s tool_result=%r" % (
        "PASS" if ok else "FAIL", tag, mode, r["tool"], r["expect"], r["allowed"], r["err"], r["rc"], r["tr"]))
    fail |= (not ok)
sys.exit(1 if fail else 0)
PY
set +e
python3 -I "$ROOT/drive.py"; rc=$?
set -e
exit $rc
