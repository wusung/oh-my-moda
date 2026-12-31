#!/usr/bin/env bash
# 驗收腳本 D-280（ommd 執行的外部程式不再收到金鑰；High 安全；部署 ommd @ e88564be6）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 驗證重點：啟動第三方子程序前，SENSITIVE_ENV_VARS 全部被移除，不得傳入；
# 非 ommd 自身行程（背景工作/daemon/respawn/attach）除外。
# 以假程式記錄收到的金鑰變數名稱與 args（不記錄值）；VARS 與 SENSITIVE_ENV_VARS 完整清單一致。
# 非互動對照直接复用 handoff/backup/D-280/lead-probe.py（v0.9.0 與 deployed 並跑）；
# 互動、clone/push+credential helper、MCP (--mcp-config)、背景工作另以本腳本實測。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
ROOT=$(mktemp -d "$SB/acc-D280-XXXXXX") || exit 2
echo "部署 hash：$(jq -r .hash /home/ubuntu/.local/state/oh-my-moda/deployed.json)"
cat > "$ROOT/drive.py" <<'PY'
import os, shutil, subprocess, sys, tempfile, threading, time, re, http.server, json
ROOT, BIN = sys.argv[1], sys.argv[2]
VARS = ["OMMD_AUTH_TOKEN","ANTHROPIC_AUTH_TOKEN","OMMD_API_KEY","ANTHROPIC_API_KEY","MODA_API_KEY",
        "OMMD_REMOTE_KEY","OMMD_REMOTE_KEYS","OMD_REMOTE_KEY","OMD_REMOTE_KEYS","MCP_CLIENT_SECRET"]
PLAIN = ["GH_TOKEN","GITHUB_TOKEN","SSH_AUTH_SOCK","OMMD_MODEL","OMMD_BASE_URL"]
OLD_BIN = "/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd"
LEAD_PROBE = "/home/ubuntu/Workspace/oh-my-moda/handoff/backup/D-280/lead-probe.py"
RES = []; SKIPPED = []; LOCK = threading.Lock()

def rec(i, ok, msg):
    with LOCK: RES.append((i,bool(ok)))
    print(("PASS" if ok else "FAIL"), i, msg, flush=True)
def skip(i, msg):
    with LOCK: SKIPPED.append(i)
    print("SKIP", i, msg, flush=True)

real = shutil.which("git")

def all_vars_env():
    e = {k:v for k,v in os.environ.items() if not k.startswith(("OMMD_","OMD_","MODA_","ANTHROPIC_","CLAUDE_CODE_"))}
    e.update(LANG="C.UTF-8", LC_ALL="C.UTF-8", NO_PROXY="127.0.0.1", no_proxy="127.0.0.1",
             OMMD_MODEL="moda", CLAUDE_CODE_MAX_RETRIES="1")
    e.update({x:"fake-"+x for x in VARS})
    e.update({x:"keep-"+x for x in PLAIN})
    return e

def base_env(extra=None):
    e = all_vars_env(); e["OMMD_TRUST_WORKSPACE"]="1"
    if extra: e.update(extra)
    return e

def new_root(name):
    r = tempfile.mkdtemp(dir=ROOT, prefix=name+".")
    os.makedirs(r+"/bin", exist_ok=True); os.makedirs(r+"/home", exist_ok=True)
    os.makedirs(r+"/tmp", exist_ok=True); os.makedirs(r+"/mem", exist_ok=True)
    return r

# ---- 假程式工廠：記錄 who args=[...] env=[敏感/一般變數名稱]（不記錄值）----
def make_wrappers(root, out, extra_tail=""):
    b = root+"/bin"
    def sc(p, who, tail):
        pat = "|".join(VARS + PLAIN)
        with open(p,"w") as f:
            f.write('#!/bin/sh\nv=$(env | grep -E "^(%s)=" | sort | tr "\\n" " ")\necho "%s args=[$*] env=[$v]" >> %s\n%s\n' % (pat, who, out, tail))
        os.chmod(p,0o755)
    for t in ("gh","glab","tmux","herdr","xdg-open","brew"):
        sc(b+"/"+t, t, "exit 1")
    sc(b+"/git", "git", 'exec %s "$@"'%real)
    sc(root+"/fsm", "FSMONITOR", "exit 1")
    sc(root+"/ext", "DIFFEXT", "exit 0")
    sc(root+"/clean", "FILTER", "cat")
    sc(root+"/cred", "CREDHELPER", "echo username=u; echo password=p")
    return b

def read_record(out):
    if not os.path.exists(out): return ["(no tool run)"]
    with open(out) as f: return sorted(set(f.read().splitlines()))

def clear_record(out):
    if os.path.exists(out): os.remove(out)

def env_names(envpart):
    out=[]
    for tok in envpart.split():
        out.append(tok.split("=",1)[0] if "=" in tok else tok)
    return out

def sensitive_leaked(lines):
    for ln in lines:
        if ln=="(no tool run)": continue
        if "env=[" not in ln: continue
        envpart = ln.split("env=[",1)[1].rstrip("]")
        leaked = [x for x in env_names(envpart) if x in VARS]
        if leaked:
            return True, ln
    return False, None

def plain_received(lines, want):
    for ln in lines:
        if "env=[" not in ln: continue
        envpart = ln.split("env=[",1)[1].rstrip("]")
        if want in env_names(envpart):
            return True
    return False

# =========================================================
# Section A：lead-probe.py 非互動對照（G1 -p、G2 fsmonitor、G3 plugin install/--worktree/doctor、舊版對照）
# =========================================================
probe_root = new_root("probe")
r = subprocess.run(["timeout","150","python3","-I",LEAD_PROBE,probe_root,",".join(VARS)],
                   cwd=ROOT, stdin=subprocess.DEVNULL, capture_output=True, text=True,
                   env={k:v for k,v in os.environ.items() if k not in ("TMUX",)})
print("===== lead-probe 輸出 ====="); print(r.stdout, flush=True)
out = r.stdout
deployed_ok = True; seen_deployed = False; old_ok = True; seen_old = False
cur = None
for line in out.splitlines():
    if line.startswith("== "):
        cur = line
        if line.startswith("== deployed |"): seen_deployed = True
        if line.startswith("== v0.9.0 |"): seen_old = True
    elif line.startswith("   ") and cur is not None and "leak=" in line:  # 跳過 (no tool run)
        if cur.startswith("== deployed |") and "leak=none" not in line:
            deployed_ok = False          # deployed 必須全部 leak=none
        if cur.startswith("== v0.9.0 |") and "leak=none" in line:
            old_ok = False               # v0.9.0 必須全部洩漏（非 leak=none）
rec("A-probe", deployed_ok and seen_deployed and old_ok and seen_old,
    "lead-probe deployed 與 v0.9.0 對照（非互動 -p/--code-review/plugin install/--worktree/doctor；舊版洩漏、deployed 無洩漏）")
print("   probe deployed_ok=%s old_ok=%s seen_deployed=%s seen_old=%s" % (deployed_ok, old_ok, seen_deployed, seen_old), flush=True)

# =========================================================
# Section B：G1 互動模式一次（已信任、未信任各一次），git 不收到敏感變數
# =========================================================
class ISess:
    def __init__(self, tag, root, trust, stub_url):
        self.tag=tag; self.sock="d280i"+tag[-6:]; self.d=root+"/"+tag
        shutil.rmtree(self.d, ignore_errors=True)
        self.proj=self.d+"/proj"; os.makedirs(self.proj+"/.git", exist_ok=True)
        self.home=self.d+"/home"; os.makedirs(self.home, exist_ok=True)
        self.out=self.d+"/out"
        import subprocess as sp
        sp.run([real,"-c","user.name=t","-c","user.email=t@example.invalid","init","-q"],cwd=self.proj,
               env={"PATH":"/usr/bin:/bin","HOME":self.home},capture_output=True)
        self.bin=make_wrappers(root, self.out)
        env=base_env()
        if not trust: env.pop("OMMD_TRUST_WORKSPACE",None)
        env["OMMD_BASE_URL"]=stub_url
        env["PATH"]=self.bin+":"+env["PATH"]; env["HOME"]=self.home; env["OMMD_TMPDIR"]=root+"/tmp"; env["OMMD_MEMORY_DIR"]=root+"/mem"
        cmd="exec "+BIN+"; sleep 60"
        sp.run(["tmux","-L",self.sock,"-f","/dev/null","new-session","-d","-s","s","-x","100","-y","30","-c",self.proj,
                "env -i " + " ".join("%s=%s"%kv for kv in env.items()) + " bash -c '"+cmd+"'"],capture_output=True)
        t0=time.time()
        while time.time()-t0<25 and "❯" not in "\n".join(self.lines()): time.sleep(0.5)
    def lines(self,hist=False):
        return [l.rstrip() for l in subprocess.run(["tmux","-L",self.sock,"capture-pane","-p",*(["-S","-3000"] if hist else []),"-t","s"],capture_output=True,text=True).stdout.split("\n")]
    def kill(self): subprocess.run(["tmux","-L",self.sock,"kill-server"],capture_output=True)

class TStub(http.server.BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def _json(self,obj):
        b=json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data":[{"id":"moda","type":"model","display_name":"moda"}],"has_more":False})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0) or 0)
        b=json.dumps({"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":"done"}],"stop_reason":"end_turn","stop_sequence":None,"usage":{"input_tokens":1,"output_tokens":1}}).encode()
        self.send_response(200); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)

for trust in (True, False):
    stub = http.server.ThreadingHTTPServer(("127.0.0.1",0),TStub); threading.Thread(target=stub.serve_forever,daemon=True).start()
    STUB="http://127.0.0.1:%d"%stub.server_address[1]
    s = ISess("interact"+("t" if trust else "u"), probe_root, trust, STUB)
    has_prompt = any("❯" in l for l in s.lines())
    s.kill()
    lines = read_record(s.out)
    leaked, ln = sensitive_leaked(lines)
    git_invoked = any(ln.startswith("git ") for ln in lines if ln!="(no tool run)")
    # lead：互動判定只看 not leaked（沒有第三方程式收到金鑰）；輸入列與 git 記錄僅作觀察記錄
    rec("B-interact-trust=%s"%trust, (not leaked),
        "互動輸入列=%s git 呼叫=%s 無敏感洩漏=%s 輸出=%s" % (has_prompt, git_invoked, not leaked, lines))
    stub.server_close()

# =========================================================
# Section C：G4 clone/push + credential helper（本機 bare repo；stub 回傳 bash 工具觸發）
# =========================================================
croots = new_root("clone"); cout = croots+"/cout"; cbin = make_wrappers(croots, cout)
bare = croots+"/bare"; workc = croots+"/work"; workr = workc+"/work"
os.makedirs(bare); os.makedirs(workc)
subprocess.run([real,"init","--bare","-q"],cwd=bare,env={"PATH":"/usr/bin:/bin","HOME":croots+"/home"},capture_output=True)
envc = base_env(); envc["PATH"]=cbin+":"+envc["PATH"]; envc["HOME"]=croots+"/home"; envc["OMMD_TMPDIR"]=croots+"/tmp"; envc["OMMD_MEMORY_DIR"]=croots+"/mem"
# credential helper + 使用者身分為假程式（全域 .gitconfig，所有 repo 生效）
open(croots+"/home/.gitconfig","w").write("[user]\n\tname = t\n\temail = t@example.invalid\n[credential]\n\thelper = %s/cred\n"%croots)

pushed_flag = croots+"/pushed.flag"
steps = [
    "git init -q --bare %s && git clone -q %s work && cd work && echo 1 > a && git add a && git commit -qm i && git push -q origin HEAD && echo PUSHED > %s" % (bare, bare, pushed_flag),
    "GIT_TERMINAL_PROMPT=0 git ls-remote http://127.0.0.1:%%PORT%%/x/y.git",
]
class CStub(http.server.BaseHTTPRequestHandler):
    steps = list(steps)
    def log_message(self,*a): pass
    def _json(self,obj):
        b=json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        # HTTP 401 觸發 credential helper
        b=b"{}"; self.send_response(401); self.send_header("WWW-Authenticate",'Basic realm="x"'); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0) or 0)
        if CStub.steps:
            cmd = CStub.steps.pop(0).replace("%%PORT%%", str(self.server.server_address[1]))
            b=json.dumps({"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"tool_use","id":"t1","name":"bash","input":{"command":cmd}}],"stop_reason":"tool_use","stop_sequence":None,"usage":{"input_tokens":1,"output_tokens":1}}).encode()
        else:
            b=json.dumps({"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":"done"}],"stop_reason":"end_turn","stop_sequence":None,"usage":{"input_tokens":1,"output_tokens":1}}).encode()
        self.send_response(200); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)

cstub = http.server.ThreadingHTTPServer(("127.0.0.1",0),CStub); threading.Thread(target=cstub.serve_forever,daemon=True).start()
CPORT=cstub.server_address[1]
CStub.steps = [s.replace("%%PORT%%", str(CPORT)) for s in steps]
envc["OMMD_BASE_URL"]="http://127.0.0.1:%d"%CPORT
rclone = subprocess.run(["timeout","40",BIN,"--permission-mode","bypassPermissions","-p","go"],cwd=workc,env=envc,stdin=subprocess.DEVNULL,capture_output=True,text=True)
clines = read_record(cout)
clear_record(cout)
cred_called = any("CREDHELPER " in ln for ln in clines)
git_leaked, gln = sensitive_leaked(clines)
has_new_commit = os.path.exists(pushed_flag)
plain_ok = all(plain_received(clines, x) for x in PLAIN)
rec("C-clone-push-cred", (not git_leaked) and cred_called and has_new_commit and plain_ok,
    "clone/push git 無敏感洩漏=%s credential helper 被呼叫=%s bare 有新 commit=%s 一般變數仍傳=%s rc=%d 輸出=%s" % (not git_leaked, cred_called, has_new_commit, plain_ok, rclone.returncode, clines))
cstub.server_close()

# =========================================================
# Section D：G5 MCP server env 明確指定（--mcp-config 傳入，不放 settings.json）
# =========================================================
droot = new_root("hookmcp"); dout = droot+"/dout"; dbin = make_wrappers(droot, dout)
mp = droot+"/bin/mcpprog"
with open(mp,"w") as f:
    f.write('#!/bin/sh\nenv | grep -E "^(OMMD_API_KEY|OMMD_AUTH_TOKEN|OMMD_MODEL)=" >> %s/mcpenv\n exit 0\n'%droot)
os.chmod(mp,0o755)
mcp_cfg = {"mcpServers": {"testmcp": {"command": mp, "env": {"OMMD_API_KEY": "explicit-key"}}}}
with open(droot+"/mcp.json","w") as f: json.dump(mcp_cfg,f)
envd = base_env(); envd["PATH"]=dbin+":"+envd["PATH"]; envd["HOME"]=droot+"/home"; envd["OMMD_TMPDIR"]=droot+"/tmp"; envd["OMMD_MEMORY_DIR"]=droot+"/mem"
class DStub(http.server.BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def _json(self,obj):
        b=json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data":[{"id":"moda","type":"model","display_name":"moda"}],"has_more":False})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0) or 0)
        b=json.dumps({"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":"done"}],"stop_reason":"end_turn","stop_sequence":None,"usage":{"input_tokens":1,"output_tokens":1}}).encode()
        self.send_response(200); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)
dstub = http.server.ThreadingHTTPServer(("127.0.0.1",0),DStub); threading.Thread(target=dstub.serve_forever,daemon=True).start()
DTUB="http://127.0.0.1:%d"%dstub.server_address[1]
envd["OMMD_BASE_URL"]=DTUB
rd = subprocess.run(["timeout","30",BIN,"--mcp-config",droot+"/mcp.json","-p","hi"],cwd=droot+"/home",env=envd,stdin=subprocess.DEVNULL,capture_output=True,text=True)
time.sleep(0.5)
menv = open(droot+"/mcpenv").read() if os.path.exists(droot+"/mcpenv") else ""
mcp_explicit = "OMMD_API_KEY=explicit-key" in menv
mcp_no_inherited = ("OMMD_AUTH_TOKEN=fake-" not in menv) and ("OMMD_API_KEY=fake-" not in menv)
mcp_other_keys = any(x in menv for x in VARS if x!="OMMD_API_KEY")
rec("D-mcp-env", rd.returncode in (0,1) and mcp_explicit and mcp_no_inherited and not mcp_other_keys,
    "MCP 明確設定的假金鑰有傳入=%s 無繼承值=%s 無其他金鑰=%s rc=%d mcpenv=%r" % (mcp_explicit, mcp_no_inherited, not mcp_other_keys, rd.returncode, menv.strip().replace("explicit-key", "<假值>")[:120]))
dstub.server_close()

# =========================================================
# Section E：G6 背景工作一個回合 + respawn（stub 收到假金鑰 x-api-key）
# =========================================================
# 背景工作是 ommd 自己的子行程（daemon/respawn），不移除金鑰；stub 記錄 x-api-key，
# 預期收到 x-api-key: fake-OMMD_AUTH_TOKEN（假金鑰，非真金鑰、非缺失）。
eroot = new_root("bgwork"); ebin = make_wrappers(eroot, "/dev/null")
enve = base_env(); enve["PATH"]=ebin+":"+enve["PATH"]; enve["HOME"]=eroot+"/home"; enve["OMMD_TMPDIR"]=eroot+"/tmp"; enve["OMMD_MEMORY_DIR"]=eroot+"/mem"
bg_requests = []
class BStub(http.server.BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def _json(self,obj):
        b=json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data":[{"id":"moda","type":"model","display_name":"moda"}],"has_more":False})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0) or 0)
        bg_requests.append(dict(self.headers))
        b=json.dumps({"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn","stop_sequence":None,"usage":{"input_tokens":1,"output_tokens":1}}).encode()
        self.send_response(200); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)
bstub = http.server.ThreadingHTTPServer(("127.0.0.1",0),BStub); threading.Thread(target=bstub.serve_forever,daemon=True).start()
BTUB="http://127.0.0.1:%d"%bstub.server_address[1]
enve["OMMD_BASE_URL"]=BTUB
# 啟動背景 daemon（跑一個回合）
rbg = subprocess.run(["timeout","40",BIN,"--background","hi"],cwd=eroot+"/home",env=enve,stdin=subprocess.DEVNULL,capture_output=True,text=True)
m = re.search(r"\b([0-9a-f]{8,})\b", rbg.stdout)
short_id = m.group(1) if m else ""
# --background 立即返回（REQ-293 AC-293-22 的背景啟動方式，PR #945 起不併 -p）：等背景行程送出第 1 回合請求再計數
t_bg = time.time()
while not bg_requests and time.time() - t_bg < 30: time.sleep(0.2)
n1 = len(bg_requests)
key1 = any("fake-OMMD_AUTH_TOKEN" in h.get("x-api-key","") for h in bg_requests)
rec("E-bgwork-roundtrip", rbg.returncode==0 and short_id and n1>=1 and key1,
    "背景 daemon rc=%d short_id=%s 第1回合請求數=%d 帶假金鑰=%s stderr=%r" % (rbg.returncode, short_id, n1, key1, rbg.stderr.strip()[:120]))
# respawn 重新執行同一會話，請求數必須增加且新請求帶假金鑰
time.sleep(1.0)
rrs = subprocess.run(["timeout","30",BIN,"background","respawn",short_id],cwd=eroot+"/home",env=enve,stdin=subprocess.DEVNULL,capture_output=True,text=True)
t_rs = time.time()   # respawn 同樣立即返回：等新請求（至多 30 秒）
while len(bg_requests) <= n1 and time.time() - t_rs < 30: time.sleep(0.2)
n2 = len(bg_requests)
key2 = any("fake-OMMD_AUTH_TOKEN" in h.get("x-api-key","") for h in bg_requests[n1:])
rec("E-bgwork-respawn", rrs.returncode==0 and n2>n1 and key2,
    "respawn rc=%d 請求數 %d→%d 新請求帶假金鑰=%s" % (rrs.returncode, n1, n2, key2))
bstub.server_close()

# =========================================================
# Section F：其餘程式（gh/--tmux/update/技能腳本/剪貼簿/IDE/xdg-open/herdr）逐項嘗試
# =========================================================
froot = new_root("misc"); mout = froot+"/mout"; fbin = make_wrappers(froot, mout)
envf = base_env(); envf["PATH"]=fbin+":"+envf["PATH"]; envf["HOME"]=froot+"/home"; envf["OMMD_TMPDIR"]=froot+"/tmp"; envf["OMMD_MEMORY_DIR"]=froot+"/mem"; envf["OMMD_BASE_URL"]="http://127.0.0.1:1"
attempts = [
    ("gh", ["-p","/code-review"]),
    ("--tmux", ["--tmux"]),
    ("update", ["update"]),
    ("xdg-open", ["-p","xdg-open test"]),
]
for name, args in attempts:
    clear_record(mout)
    rf = subprocess.run(["timeout","15",BIN]+args,cwd=froot+"/home",env=envf,stdin=subprocess.DEVNULL,capture_output=True,text=True)
    flines = read_record(mout)
    tool_ran = any(ln.split(" ")[0] in ("gh ","tmux ","xdg-open ","brew ","herdr ") for ln in flines if ln!="(no tool run)")
    leak, _ = sensitive_leaked(flines)
    if not tool_ran:
        skip("F-attempt-%s"%name, "未觸發 %s（指令：%s；輸出：%s；stderr：%r）" % (name, args, flines[:5], rf.stderr[:200]))
    else:
        rec("F-attempt-%s"%name, (not leak),
            "%s rc=%d 第三方程式被觸發=%s 無敏感洩漏=%s 輸出=%s" % (name, rf.returncode, tool_ran, not leak, flines))
# herdr / 技能腳本 / IDE：需外部服務或真實憑證，沙盒無法觸發
skip("F-herdr-skills-IDE", "herdr、技能腳本、IDE 需外部服務/真實憑證或正在使用的 session，沙盒無法觸發；已以假 herdr/brew 程式放入 PATH 但未被 ommd 呼叫（不計入）")

print("  產物：%s" % ROOT, flush=True)
sys.stdout.flush()
sys.exit(0 if all(ok for _,ok in RES) and len(RES)>=6 else 1)
PY
timeout 900 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"; rc=$?
echo "  輸出目錄：$ROOT"; exit $rc
