#!/usr/bin/env bash
# 補測 D-101（撞名優先序；僅補測、不判定）。依 handoff/V0110RC3-D101-accept-qa.md 三情境：
#   (a) --plugin-dir 外掛 A 與 registry 外掛 B 含同名技能 → 採用 A，B 略過並警告
#   (b) 同組設定 → 略過警告出現，B 的載入訊息不出現
#   (c) 無撞名 → --plugin-dir 與 registry 兩者都載入
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。HOME＝沙盒假 HOME；模型＝127.0.0.1 stub；不連外網。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
command -v python3 >/dev/null || { echo "需要 python3"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾；沒有 D-114 的版本會忽略
unset HTTPS_PROXY https_proxy HTTP_PROXY http_proxy ALL_PROXY all_proxy
export HOME="$SB/D-101-collision-home"; mkdir -p "$HOME"
ROOT="$SB/acc-D-101c-$$"; mkdir -p "$ROOT" || exit 2
echo "BIN_PATH=$(command -v "$BIN") SHA256=$(sha256sum "$(readlink -f "$(command -v "$BIN")")" | cut -c1-64)"
cat > "$ROOT/t.py" <<'PY'
import http.server, json, os, re, subprocess, sys, threading, time, secrets
ROOT, BIN = sys.argv[1:3]; FAIL = []; REQS = []; LOCK = threading.Lock()
def one(s, n=700): return re.sub(r"\s+", " ", str(s)).strip()[:n]
def check(i, cond, good, bad=None):
    print("%s %s %s" % ("PASS" if cond else "FAIL", i, one(good if cond else (bad or good))), flush=True)
    if not cond: FAIL.append(i)
def info(i, s): print("INFO %s %s" % (i, one(s, 900)), flush=True)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _send(self, body, ctype="application/json"):
        self.send_response(200); self.send_header("content-type", ctype)
        self.send_header("content-length", str(len(body))); self.end_headers(); self.wfile.write(body)
    def do_GET(self):
        self._send(json.dumps({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False}).encode())
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        with LOCK: REQS.append({"path": self.path, "raw": raw.decode("utf-8", "replace")})
        if "count_tokens" in self.path: return self._send(json.dumps({"input_tokens": 1}).encode())
        req = json.loads(raw); txt = "allow" if "permission classifier" in raw.decode("utf-8", "replace") else "STUB-DONE"
        mid = "msg_%d" % time.time_ns()
        if self.path.endswith("/chat/completions"):
            return self._send(json.dumps({"id": mid, "object": "chat.completion", "model": "moda",
                "choices": [{"index": 0, "message": {"role": "assistant", "content": txt}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}}).encode())
        if req.get("stream"):
            body = b"".join(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode() for e, d in [
                ("message_start", {"message": {"id": mid, "type": "message", "role": "assistant", "model": "moda", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}),
                ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": txt}}),
                ("content_block_stop", {"index": 0}),
                ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                ("message_stop", {})])
            return self._send(body, "text/event-stream")
        self._send(json.dumps({"id": mid, "type": "message", "role": "assistant", "model": "moda",
            "content": [{"type": "text", "text": txt}], "stop_reason": "end_turn", "stop_sequence": None,
            "usage": {"input_tokens": 1, "output_tokens": 1}}).encode())
S = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); S.daemon_threads = True
threading.Thread(target=S.serve_forever, daemon=True).start()
URL = "http://127.0.0.1:%d" % S.server_address[1]
def put(p, s):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w") as f: f.write(s)
def jget(p):
    try: return json.load(open(p, encoding="utf-8"))
    except (OSError, ValueError): return None
def plug(name, skill, body):
    d = "%s/src/%s" % (ROOT, name)
    put(d + "/SKILL.md", "---\nname: %s\ndescription: QA collision skill %s\n---\n%s\n" % (skill, name, body)); return d
# A：--plugin-dir 外掛；B：registry 外掛；兩者 (a)(b) 同名技能 qadup，內文識別字串不同
PDA = plug("qapa", "qadup", "Reply QA-A-qadup.")
PDB = plug("qapb", "qadup", "Reply QA-B-qadup.")
# (c) 無撞名：--plugin-dir 外掛 S1、registry 外掛 S2
PDC = plug("qapc", "qas1", "Reply QA-C-qas1.")
PDD = plug("qapd", "qas2", "Reply QA-D-qas2.")
def case(tag, install_src):
    home = "%s/%s/home" % (ROOT, tag); proj = "%s/%s/proj" % (ROOT, tag)
    os.makedirs(home + "/.ommd"); os.makedirs(proj)
    subprocess.run(["git", "-C", proj, "init", "-q", "-b", "main"], check=True)
    env = dict(os.environ, HOME=home, OMMD_BASE_URL=URL, OMMD_API_KEY="qa-" + secrets.token_hex(8),
               OMMD_MODEL="moda", OMMD_DEBUG="1", LANG="C.UTF-8", LC_ALL="C.UTF-8", NO_PROXY="127.0.0.1", no_proxy="127.0.0.1")
    ins = subprocess.run([BIN, "plugin", "install", install_src], cwd=proj, env=env, stdin=subprocess.DEVNULL,
                         stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=60)
    reg = jget(home + "/.ommd/plugins/registry.json") or {}
    regname = reg["plugins"][0]["name"] if reg.get("plugins") else "?"
    return {"home": home, "proj": proj, "env": env, "install_rc": ins.returncode,
            "install_out": (ins.stdout + ins.stderr).decode("utf-8", "replace"), "regname": regname}
def run(c, args):
    n0 = len(REQS)
    p = subprocess.run(["timeout", "60", BIN, *args, "-p", "hello"], cwd=c["proj"], env=c["env"],
                       stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    c["rc"], c["out"], c["err"] = p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")
    c["reqs"] = REQS[n0:]; return c
def dbg(s): return " | ".join(l for l in s.splitlines() if re.search(r"plugin|外掛|Warning|Loaded", l, re.I))[:900] or "（無外掛訊息）"
# ---- (a)(b) 撞名：registry 先安裝 B，再以 --plugin-dir 指定 A ----
cab = case("ab", PDB)
info("ab-install", "install rc=%s registry 外掛名=%s：%s" % (cab["install_rc"], cab["regname"], one(cab["install_out"], 300)))
run(cab, ["--plugin-dir", PDA])
Bn = re.escape(cab["regname"])
info("a-stderr", dbg(cab["err"]))
info("a-stdout", cab["out"])
check("a1", cab["install_rc"] == 0 and cab["rc"] == 0 and "STUB-DONE" in cab["out"]
      and re.search(r"Loaded 1 plugin\(s\) from %s" % re.escape(PDA), cab["err"]),
      "撞名時 --plugin-dir 外掛 A 被載入（Loaded 1 plugin(s) from A）、rc=0、有回覆；採用 A 的依據為 A 的載入訊息：" + dbg(cab["err"]),
      "rc=%s out=%s err=%s" % (cab["rc"], one(cab["out"], 200), dbg(cab["err"])))
# REQ-311 FR-311-03：技能同名只略過衝突的技能，不得略過整個外掛（B 仍載入，但衝突的唯一技能不計入＝0 個元件；對照 c1 無撞名為 1 個元件）。
check("b1", re.search(r"Warning: plugin \"%s\": skill 'qadup' is already loaded, skipped" % Bn, cab["err"]) is not None,
      "registry 外掛 B 的同名技能被略過並警告：" + dbg(cab["err"]), "未見略過警告：" + dbg(cab["err"]))
check("b2", ("已自動載入 '%s'（0 個元件" % cab["regname"]) in cab["err"],
      "B 整個外掛未被略過、同名技能未載入（0 個元件）", "B 載入訊息不符（預期載入且 0 個元件）：" + dbg(cab["err"]))
blob = "\n".join(r["raw"] for r in cab["reqs"])
info("b3-caveat", "請求含 'Reply QA-B-qadup'：%s；請求含 'Reply QA-A-qadup'：%s。注意：技能內文本來不寫入模型請求（D-092 判定），此欄位不可用來區分 A、B，僅記錄。" % ("Reply QA-B-qadup" in blob, "Reply QA-A-qadup" in blob))
# ---- (c) 無撞名：registry 外掛 D（技能 qas2）＋ --plugin-dir 外掛 C（技能 qas1） ----
cc = case("c", PDD)
info("c-install", "install rc=%s registry 外掛名=%s" % (cc["install_rc"], cc["regname"]))
run(cc, ["--plugin-dir", PDC])
info("c-stderr", dbg(cc["err"]))
check("c1", cc["install_rc"] == 0 and cc["rc"] == 0 and "STUB-DONE" in cc["out"]
      and re.search(r"Loaded 1 plugin\(s\) from %s" % re.escape(PDC), cc["err"])
      and ("已自動載入 '%s'（1 個元件" % cc["regname"]) in cc["err"]
      and "already loaded" not in cc["err"],
      "無撞名：--plugin-dir（C）與 registry（D）兩者皆載入、無略過警告、rc=0：" + dbg(cc["err"]),
      "rc=%s err=%s" % (cc["rc"], dbg(cc["err"])))
print("RESULT FAIL=%s" % (",".join(FAIL) or "none"), flush=True)
os._exit(1 if FAIL else 0)
PY
timeout 300 python3 -I "$ROOT/t.py" "$ROOT" "$BIN" </dev/null; rc=$?
echo "產物：$ROOT（exit=$rc）"
exit $rc
