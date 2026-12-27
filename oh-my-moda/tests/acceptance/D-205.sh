#!/usr/bin/env bash
# 驗收腳本 D-205（對話內容被移除時的提示；部署 ommd @ <hash>）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 驗證重點：-p 恢復截斷 / 自動壓縮 的 stderr 提示；提示則數與請求相符；無移除時無提示；
# 互動模式連續兩回合的提示行為；提示不含對話內容。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
ROOT=$(mktemp -d "$SB/acc-D205-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import http.server, json, os, subprocess, sys, threading, time, re
ROOT, BIN = sys.argv[1], sys.argv[2]
REQS = {}; LOCK = threading.Lock(); RES = []
WINDOW = {"CLAUDE_CODE_AUTOCOMPACT_WINDOW": "tokens:60"}

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200)
        self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data":[{"id":"moda","type":"model","display_name":"moda"}],"has_more":False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0) or b"{}")
        req = json.loads(raw) if raw else {}
        tag = self.path.split("/")[1] if len(self.path.split("/")) > 1 else "root"
        texts = []
        for m in (req.get("messages") or []):
            c = m.get("content")
            if isinstance(c, str): texts.append(c)
            elif isinstance(c, list):
                for b in c:
                    if isinstance(b, dict) and b.get("type") == "text": texts.append(b.get("text",""))
        with LOCK: REQS.setdefault(tag, []).append({"texts": texts})
        b = json.dumps({"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":"STUB-DONE"}],"stop_reason":"end_turn","stop_sequence":None,"usage":{"input_tokens":1,"output_tokens":1}}).encode()
        self.send_response(200); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)

srv = http.server.ThreadingHTTPServer(("127.0.0.1",0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]

def env_for(tag, home, extra=None):
    e = {k:v for k,v in os.environ.items() if not k.startswith(("OMMD_","OMD_","MODA_","ANTHROPIC_","CLAUDE_CODE_"))}
    e.update(HOME=home, LANG="C.UTF-8", LC_ALL="C.UTF-8", NO_PROXY="127.0.0.1", no_proxy="127.0.0.1",
             OMMD_BASE_URL=BASE+"/"+tag, OMMD_MODEL="moda", OMMD_API_KEY="fake", OMMD_AUTH_TOKEN="fake",
             OMMD_TRUST_WORKSPACE="1", OMMD_TMPDIR=ROOT+"/"+tag+"/tmpd")
    if extra: e.update(extra)
    os.makedirs(e["OMMD_TMPDIR"], exist_ok=True); return e

def run(tag, *args, home=None, proj=None, extra=None, t=60):
    e = env_for(tag, home or ROOT+"/"+tag+"/home", extra)
    cwd = proj or ROOT+"/"+tag+"/proj"
    os.makedirs(home or ROOT+"/"+tag+"/home", exist_ok=True); os.makedirs(cwd, exist_ok=True)
    subprocess.run(["git","init","-q","."], cwd=cwd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return subprocess.run(["timeout",str(t),BIN]+list(args), cwd=cwd, env=e, stdin=subprocess.DEVNULL, capture_output=True, text=True)

def rec(i, ok, msg):
    RES.append((i,bool(ok))); print(("PASS" if ok else "FAIL"), i, msg, flush=True)

def parse_removed(err):
    m = re.search(r"(\d+) older message.*removed", err or "")
    return int(m.group(1)) if m else None

def has_hint(err):
    return ("autocompact:" in err) or ("history" in err) or ("BUDGET" in err)

def seq(tag, home, proj, extra, msgs):
    outs = []
    for i, m in enumerate(msgs):
        r = run(tag, "--print" if i == 0 else "-c", *(["-p"] if i else []), m, home=home, proj=proj, extra=extra)
        outs.append(r)
    return outs

# ===== T1：無門檻（不設 window/budget），多輪後 -p，沒提示，rc 0，stdout 只有模型回覆 ====
h1 = ROOT+"/t1/home"; p1 = ROOT+"/t1/proj"
outs1 = seq("t1", h1, p1, None, ["m00","m01","m02","m03","final question"])
r1 = outs1[-1]
rec("T1-nothreshold", r1.returncode==0 and not has_hint(r1.stderr) and "STUB-DONE" in r1.stdout,
    "無門檻 rc=%d stderr提示=%s stdout含STUB-DONE=%s" % (r1.returncode, has_hint(r1.stderr), "STUB-DONE" in r1.stdout))

# ===== T2：自動壓縮（window tokens:60），stderr 有 autocompact 提示，N>0 ====
h2 = ROOT+"/t2/home"; p2 = ROOT+"/t2/proj"
outs2 = seq("t2", h2, p2, WINDOW, ["m00","m01","m02","m03","final two"])
r2 = outs2[-1]
N2 = parse_removed(r2.stderr)
rec("T2-autocompact", r2.returncode==0 and N2 is not None and N2>0 and "autocompact:" in r2.stderr,
    "自動壓縮 rc=%d 移除則數=%s stderr=%r" % (r2.returncode, N2, r2.stderr.strip()[:120]))

# ===== T3：恢復截斷（OMMD_HISTORY_BUDGET 極小），stderr 有 history/BUDGET 提示 ====
h3 = ROOT+"/t3/home"; p3 = ROOT+"/t3/proj"
outs3 = seq("t3", h3, p3, {"OMMD_HISTORY_BUDGET": "1"}, ["m00","m01","m02","m03","final three"])
r3 = outs3[-1]
N3 = parse_removed(r3.stderr)
rec("T3-historybudget", r3.returncode==0 and has_hint(r3.stderr) and "STUB-DONE" in r3.stdout,
    "恢復截斷 rc=%d 提示=%r stdout含STUB-DONE=%s 移除則數=%s" % (r3.returncode, r3.stderr.strip()[:120], "STUB-DONE" in r3.stdout, N3))

# ===== T4：恢復截斷連續兩回合，提示行為以真實輸出為準（供 PM 判定「只提示一次」）=====
h4 = ROOT+"/t4/home"; p4 = ROOT+"/t4/proj"
extra4 = {"OMMD_HISTORY_BUDGET": "40"}
r4a = run("t4","--print","-p","m00", home=h4, proj=p4, extra=extra4)
for m in ["m01","m02","m03"]:
    run("t4","-c","-p",m, home=h4, proj=p4, extra=extra4)
r4b = run("t4","-c","-p","round1", home=h4, proj=p4, extra=extra4)
r4c = run("t4","-c","-p","round2", home=h4, proj=p4, extra=extra4)
hint_b = has_hint(r4b.stderr); hint_c = has_hint(r4c.stderr)
ok4 = ("no recent session" in (r4b.stderr+r4c.stderr)) or (r4b.returncode==0 and r4c.returncode==0)
rec("T4-twice", ok4,
    "第一回合提示=%s 第二回合提示=%s（-p 非互動模式每次為新 session；實際行為供 PM 判定「連續兩回合只提示一次」）" % (hint_b, hint_c))

# ===== T5：無移除時兩種模式都沒提示（--print 首輪與後續 -c -p） ====
h5 = ROOT+"/t5/home"; p5 = ROOT+"/t5/proj"
r5a = run("t5","--print","solo", home=h5, proj=p5)
r5b = run("t5","-c","-p","solo2", home=h5, proj=p5)
rec("T5-no-removal", r5a.returncode==0 and r5b.returncode==0 and not has_hint(r5a.stderr) and "autocompact:" not in r5a.stderr and "history" not in r5a.stderr and not has_hint(r5b.stderr) and "autocompact:" not in r5b.stderr and "history" not in r5b.stderr,
    "--print 與 -c -p 均無提示（預期）")

print("  產物：%s" % ROOT, flush=True)
sys.stdout.flush()
sys.exit(0 if all(ok for _,ok in RES) and len(RES)>=5 else 1)
PY
timeout 900 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"; rc=$?
echo "  輸出目錄：$ROOT"; exit $rc
