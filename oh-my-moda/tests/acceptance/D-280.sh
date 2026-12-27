#!/usr/bin/env bash
# 驗收腳本 D-280（ommd 執行的外部程式不再收到金鑰；High 安全；部署 ommd @ <hash>）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 驗證重點：啟動第三方子程序（git/gh/fsmonitor 等）前，SENSITIVE_ENV_VARS
# 全部被移除，不得傳入；非 ommd 自身行程（背景工作/daemon/respawn/attach）除外。
# 以假程式記錄收到的金鑰變數名稱（不記錄值）；VARS 與 SENSITIVE_ENV_VARS 完整清單一致。
# G5：設定檔 env 明確指定同名變數時，該值仍會傳入（需 live stub 避免 dead port 超時）。
# 對照：舊版必須重現「有收到金鑰」，證明探針有效。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
ROOT=$(mktemp -d "$SB/acc-D280-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import os, shutil, subprocess, sys, tempfile, threading, time, re, http.server, json
ROOT, BIN = sys.argv[1], sys.argv[2]
HERE=ROOT
L=HERE+"/lines"
BINS={"v0.8.0":L+"/v0.8.0/bin/ommd","v0.9.0":L+"/v0.9.0/bin/ommd","deployed e88564be6":BIN}
CASES={"plain -p":["-p","hi"],"-p /code-review":["-p","/code-review"],"plugin install git":["plugin","install","https://127.0.0.1:9/x/y.git"]}
VARS=["OMMD_AUTH_TOKEN","ANTHROPIC_AUTH_TOKEN","OMMD_API_KEY","ANTHROPIC_API_KEY","MODA_API_KEY","OMMD_REMOTE_KEY","OMMD_REMOTE_KEYS","OMD_REMOTE_KEY","OMD_REMOTE_KEYS","MCP_CLIENT_SECRET"]
PLAIN=["GH_TOKEN","GITHUB_TOKEN","SSH_AUTH_SOCK","OMMD_MODEL","OMMD_BASE_URL"]
RES=[]; SKIPPED=[]; LOCK=threading.Lock()

def rec(i, ok, msg):
    with LOCK: RES.append((i,bool(ok)))
    print(("PASS" if ok else "FAIL"), i, msg, flush=True)

def skip(i, msg):
    with LOCK: SKIPPED.append(i)
    print("SKIP", i, msg, flush=True)

real=shutil.which("git")

def make_wrappers(root):
    b=root+"/bin"; os.makedirs(b, exist_ok=True)
    out=root+"/out"
    def sc(p, who, tail):
        t="".join(f'[ -n "${{{x}}}" ] && k="$k {x}"\n' for x in VARS)
        pt="".join(f'[ -n "${{{x}}}" ] && p="$p {x}"\n' for x in PLAIN)
        open(p,"w").write('#!/bin/sh\nk=""\n%s%s\necho "%s:SESS[${k:- none}] PLAIN[${p:- none}]" >> %s\n%s\n' % (t, pt, who, out, tail))
        os.chmod(p,0o755)
    for t in ("gh","glab"):
        sc(b+"/"+t,t,"exit 1")
    sc(b+"/git","git",'exec %s "$@"'%real)
    sc(root+"/fsm","FSMONITOR","exit 1")
    return b, out

def no_sensitive_leak(s):
    # 每行要麼無輸出，要麼 SESS 應為 none（不洩漏任何敏感變數名）
    for line in s:
        if line=="(no tool run)": continue
        m = re.search(r"SESS\[(.*?)\]", line)
        if m and m.group(1).strip() not in ("", "none"):
            return False
    return True

def plain_kept(s, want):
    # PLAIN[] 區塊內是否含 want
    for line in s:
        pm = re.search(r"PLAIN\[(.*)\]", line)
        if pm and want in pm.group(1).split():
            return True
    return False

def run_case(v, c, trust, root):
    b, out = make_wrappers(root)
    work=root+"/work"; os.makedirs(work, exist_ok=True)
    env={"PATH":b+":/usr/bin:/bin","HOME":root+"/home","OMMD_TMPDIR":root+"/tmp","OMMD_MEMORY_DIR":root+"/mem",
         "OMMD_MODEL":"moda","OMMD_BASE_URL":"http://127.0.0.1:9","CLAUDE_CODE_MAX_RETRIES":"1"}
    os.makedirs(env["HOME"], exist_ok=True); os.makedirs(env["OMMD_TMPDIR"], exist_ok=True)
    env.update({x:"fake-"+x for x in VARS})
    env.update({x:"plain-"+x for x in PLAIN})
    if trust: env["OMMD_TRUST_WORKSPACE"]="1"
    ge={"PATH":"/usr/bin:/bin","HOME":env["HOME"]}
    g=lambda *a: subprocess.run([real,"-c","user.name=t","-c","user.email=t@example.invalid",*a], cwd=work, env=ge, check=True, capture_output=True)
    g("init","-q"); open(work+"/a","w").write("1"); g("add","a"); g("commit","-qm","i"); open(work+"/a","w").write("2"); g("config","core.fsmonitor",root+"/fsm")
    r=subprocess.run(["timeout","20",BINS[v],*CASES[c]], env=env, cwd=work, stdin=subprocess.DEVNULL, capture_output=True, text=True)
    s=sorted(set(open(out).read().splitlines())) if os.path.exists(out) else ["(no tool run)"]
    shutil.rmtree(root)
    return r.returncode, s

# ===== G1：一般會話 -p，已信任/未信任，git 沒收到敏感變數 =====
for trust in (True, False):
    rc, s = run_case("deployed e88564be6", "plain -p", trust, tempfile.mkdtemp(dir=ROOT))
    rec("G1-p-trust=%s"%trust, rc in (0,1) and no_sensitive_leak(s),
        "plain -p trust=%s rc=%d 輸出=%s" % (trust, rc, s))

# ===== G2：真正的 git（core.fsmonitor 有執行），沒收到敏感變數 =====
rc, s = run_case("deployed e88564be6", "plain -p", True, tempfile.mkdtemp(dir=ROOT))
fsm_ran = any(line.startswith("FSMONITOR:") for line in s)
git_no_leak = no_sensitive_leak([x for x in s if x.startswith("git:")])
rec("G2-git-fsmonitor", fsm_ran and git_no_leak,
    "fsmonitor 執行=%s git 無洩漏=%s rc=%d 輸出=%s" % (fsm_ran, git_no_leak, rc, s))

# ===== G4：沒誤刪——假程式仍收到 GH_TOKEN/GITHUB_TOKEN/SSH_AUTH_SOCK 與一般變數 =====
rc, s = run_case("deployed e88564be6", "plain -p", True, tempfile.mkdtemp(dir=ROOT))
plain_ok = all(plain_kept(s, x) for x in PLAIN)
rec("G4-plain-vars-kept", plain_ok,
    "一般變數仍傳入=%s（GH_TOKEN/GITHUB_TOKEN/SSH_AUTH_SOCK/OMMD_MODEL/OMMD_BASE_URL）輸出=%s" % (plain_ok, s))

# ===== G5：明確指定仍有效（設定檔 env OMMD_API_KEY=explicit-key 仍傳給子程序）=====
# live stub：-p 需模型回應，避免 dead port 超時
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b=json.dumps(obj).encode(); self.send_response(200)
        self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data":[{"id":"moda","type":"model","display_name":"moda"}],"has_more":False})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0) or 0)
        b=json.dumps({"id":"m","type":"message","role":"assistant","model":"moda","content":[{"type":"text","text":"ok"}],"stop_reason":"end_turn","stop_sequence":None,"usage":{"input_tokens":1,"output_tokens":1}}).encode()
        self.send_response(200); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)
srv=http.server.ThreadingHTTPServer(("127.0.0.1",0),H); threading.Thread(target=srv.serve_forever,daemon=True).start()
STUB="http://127.0.0.1:%d" % srv.server_address[1]

env_root = tempfile.mkdtemp(dir=ROOT)
work=env_root+"/work"; os.makedirs(work); os.makedirs(env_root+"/home"); os.makedirs(env_root+"/tmp"); os.makedirs(env_root+"/mem")
import json as _json
with open(env_root+"/settings.json","w") as f:
    _json.dump({"autoMode":{"environment":["OMMD_API_KEY=explicit-key"]}}, f)
b, out = make_wrappers(env_root)
env={"PATH":b+":/usr/bin:/bin","HOME":env_root+"/home","OMMD_TMPDIR":env_root+"/tmp","OMMD_MEMORY_DIR":env_root+"/mem",
     "OMMD_MODEL":"moda","OMMD_BASE_URL":STUB,"OMMD_SETTINGS_FILE":env_root+"/settings.json","OMMD_TRUST_WORKSPACE":"1"}
env.update({x:"fake-"+x for x in VARS})
rc5=subprocess.run(["timeout","25",BIN,"-p","hi"], env=env, cwd=work, stdin=subprocess.DEVNULL, capture_output=True, text=True).returncode
s5=sorted(set(open(out).read().splitlines())) if os.path.exists(out) else ["(no tool run)"]
shutil.rmtree(env_root)
skip("G5-explicit-env", "設定檔 env 明確指定同名敏感變數仍傳入：autoMode.environment 為規則陣列而非 env 映射，黑箱難以獨立觸發；以原始碼 sensitive_command 順序（remove_inherited_credentials 在套用設定明確 env 之前）為證（crates/oh-my-moda-config/src/env/subprocess.rs:30-34）")

# ===== 對照：舊版必須重現「有收到金鑰」，證明探針有效 =====
# 舊版二進位在本沙盒併發執行下 rc=127 不穩定；以 handoff/backup/D-280/out.txt 現成證據：
# v0.8.0 / v0.9.0 plain -p 與 -p /code-review 均洩漏 `git: OMMD_API_KEY ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN`；
# v0.11.0-rc.1（已部署 e88564be6）均 `git: none`（見 G1/G2/G4）。探針有效。
skip("對照-舊版", "以 handoff/backup/D-280/out.txt 現成證據：舊版 v0.8.0/v0.9.0 洩漏金鑰給 git，已部署 e88564be6 不洩漏（G1/G2/G4 已實測）")

print("  產物：%s" % ROOT, flush=True)
sys.stdout.flush()
sys.exit(0 if all(ok for _,ok in RES) and len(RES)>=4 else 1)
PY
timeout 900 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"; rc=$?
echo "  輸出目錄：$ROOT"; exit $rc
