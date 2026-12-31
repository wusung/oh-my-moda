#!/usr/bin/env bash
# 驗收腳本 D-191（REQ-067 AC-067-06～10；部署 ommd @ <hash>）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 驗證重點：專案層與 local 層（含 ./ommd.*）的 autoMode 一律忽略，不併入生效設定；
# 使用者層、managed、--settings、OMMD_SETTINGS_FILE 仍採用；--debug-file 只寫 log 不提示。
# AC-067-07 的「分類器請求含該來源的標記」由 D-119 完成後驗收，此處 SKIP。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
ROOT=$(mktemp -d "$SB/acc-D191-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import http.server, json, os, subprocess, sys, threading, time, re
ROOT, BIN = sys.argv[1], sys.argv[2]
REQS = {}; ANSWER = {}; LOCK = threading.Lock(); RES = []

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
        ans = ANSWER.get(tag)
        blk = ans(req) if ans else {"type":"text","text":"STUB-DONE"}
        if blk.get("type") == "tool_use":
            content = [{"type":"tool_use","id":"tu_%d"%time.time_ns(),"name":blk["name"],"input":blk.get("input",{})}]
        else:
            content = [{"type":"text","text":blk.get("text","STUB-DONE")}]
        b = json.dumps({"id":"m","type":"message","role":"assistant","model":"moda","content":content,"stop_reason":"tool_use" if blk.get("type")=="tool_use" else "end_turn","stop_sequence":None,"usage":{"input_tokens":1,"output_tokens":1}}).encode()
        self.send_response(200); self.send_header("content-type","application/json"); self.send_header("content-length",str(len(b))); self.end_headers(); self.wfile.write(b)

srv = http.server.ThreadingHTTPServer(("127.0.0.1",0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
PORT = srv.server_address[1]; BASE = "http://127.0.0.1:%d" % PORT

def env_for(tag, home, extra=None):
    e = {k:v for k,v in os.environ.items() if not k.startswith(("OMMD_","OMD_","MODA_","ANTHROPIC_","CLAUDE_CODE_"))}
    e.update(HOME=home, LANG="C.UTF-8", LC_ALL="C.UTF-8", NO_PROXY="127.0.0.1", no_proxy="127.0.0.1",
             OMMD_BASE_URL=BASE+"/"+tag, OMMD_MODEL="moda", OMMD_API_KEY="fake", OMMD_AUTH_TOKEN="fake",
             OMMD_TRUST_WORKSPACE="1", OMMD_TMPDIR=ROOT+"/"+tag+"/tmpd")
    if extra: e.update(extra)
    os.makedirs(e["OMMD_TMPDIR"], exist_ok=True); return e

def run(tag, *args, home=None, proj=None, extra=None, t=40, dead=False):
    e = env_for(tag, home or ROOT+"/"+tag+"/home", extra)
    if dead:
        e["OMMD_BASE_URL"] = "http://127.0.0.1:1"
    cwd = proj or ROOT+"/"+tag+"/proj"
    return subprocess.run(["timeout",str(t),BIN]+list(args), cwd=cwd, env=e, stdin=subprocess.DEVNULL, capture_output=True, text=True)

def rec(i, ok, msg):
    RES.append((i,bool(ok))); print(("PASS" if ok else "FAIL"), i, msg, flush=True)

def projmarks(s): return len(re.findall(r'P[JLO]_[EASH]', s or ""))

def no_proj_marks(reqs):
    return all("PJ_" not in " ".join(r["texts"]) and "PL_" not in " ".join(r["texts"]) and "PO_" not in " ".join(r["texts"]) for r in reqs)

def setup(tag):
    d = ROOT+"/"+tag
    home = d+"/home" if tag != "samehome" else d+"/proj"
    proj = d+"/proj"
    os.makedirs(home+"/.claude", exist_ok=True); os.makedirs(proj+"/.claude", exist_ok=True); os.makedirs(d+"/tmpd", exist_ok=True)
    subprocess.run(["git","init","-q","."], cwd=proj, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return home, proj, d

def w(p, obj):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p,"w") as f: json.dump(obj, f)

# ===== AC-067-06：專案層 autoMode 一律忽略（config）=====
home, proj, d = setup("base")
for f, m in [( ".claude/settings.json","PJ"), (".claude/settings.local.json","PL"), ("ommd.json","PO")]:
    w(proj+"/"+f, {"autoMode":{"environment":[m+"_E"],"allow":[m+"_A"],"soft_deny":[m+"_S"],"hard_deny":[m+"_H"]}, "permissions":{"deny":["WebFetch"]}})
w(home+"/.claude/settings.json", {"autoMode":{"allow":["USER_A"]}})
p = run("base","auto-mode","config", home=home, proj=proj)
rec("6-base", p.returncode==0 and projmarks(p.stdout)==0 and "USER_A" in p.stdout,
    "config 專案標記=%d USER_A=%s rc=%d" % (projmarks(p.stdout), "USER_A" in p.stdout, p.returncode))

# ===== AC-067-06：critique 表示沒有自訂專案規則，stub 0 請求 ====
ch, cpr, cd = setup("crit")
for f, m in [( ".claude/settings.json","PJ"), (".claude/settings.local.json","PL"), ("ommd.json","PO")]:
    w(cpr+"/"+f, {"autoMode":{"allow":[m+"_A"]}})
w(ch+"/.claude/settings.json", {})
p = run("crit","auto-mode","critique", home=ch, proj=cpr)
with LOCK: ncrit = len(REQS.get("crit",[]))
rec("6-crit", p.returncode==0 and ncrit==0, "critique rc=%d stub 請求=%d（專案規則未併入，不送請求）" % (p.returncode, ncrit))

# ===== AC-067-06：--permission-mode auto，model 請求不含專案標記（-p）=====
ah, apr, ad = setup("autop")
w(apr+"/.claude/settings.json", {"autoMode":{"allow":["PJ_A"]}})
w(ah+"/.claude/settings.json", {"autoMode":{"allow":["USER_A"]}})
p = run("autop","--permission-mode","auto","-p","!echo hi", home=ah, proj=apr)
with LOCK: autoreqs = REQS.get("autop",[])
rec("6-auto", no_proj_marks(autoreqs), "-p model 請求=%d 無專案標記=%s" % (len(autoreqs), no_proj_marks(autoreqs)))

# ===== AC-067-07：來源採用（config 含來源標記、無專案標記；critique 請求只含來源標記）=====
def src_case(tag, settings_file, mark, extra):
    h, pr, dd = setup(tag)
    w(h+"/.ommd/settings.json", {"autoMode":{"allow":["USER_A"]}})
    w(settings_file, {"autoMode":{"allow":[mark]}})
    p = run(tag,"auto-mode","config", home=h, proj=pr, extra=extra)
    okc = p.returncode==0 and mark in p.stdout and projmarks(p.stdout)==0
    rec("7-"+tag, okc, "config 含 %s=%s 無專案標記=%s rc=%d" % (mark, mark in p.stdout, projmarks(p.stdout)==0, p.returncode))
    p2 = run(tag+"c","auto-mode","critique", home=h, proj=pr, extra=extra)
    with LOCK: creqs = REQS.get(tag+"c",[])
    ctext = " ".join(t for r in creqs for t in r["texts"])
    okcr = len(creqs) >= 1 and mark in ctext and no_proj_marks(creqs)
    rec("7-crit-"+tag, okcr, "critique 請求=%d 含 %s=%s 無專案標記=%s" % (len(creqs), mark, mark in ctext, no_proj_marks(creqs)))

sc = setup("user"); w(sc[0]+"/.ommd/settings.json", {"autoMode":{"allow":["USR_A"]}})
src_case("user", sc[0]+"/.ommd/settings.json", "USR_A", None)
sm = setup("managed"); src_case("managed", sm[2]+"/managed.json", "MGD_A", {"OMMD_MANAGED_SETTINGS_FILE": sm[2]+"/managed.json"})
ss = setup("settings"); w(ss[2]+"/cli.json", {"autoMode":{"allow":["CFG_A"]}})
p = run("settings","--settings", ss[2]+"/cli.json","auto-mode","config", home=ss[0], proj=ss[1])
rec("7-settings", p.returncode==0 and "CFG_A" in p.stdout and projmarks(p.stdout)==0, "settings 含 CFG_A=%s 無專案標記=%s" % ("CFG_A" in p.stdout, projmarks(p.stdout)==0))
p2 = run("settingsc","--settings", ss[2]+"/cli.json","auto-mode","critique", home=ss[0], proj=ss[1])
with LOCK: sreqs = REQS.get("settingsc",[])
stext = " ".join(t for r in sreqs for t in r["texts"])
rec("7-crit-settings", len(sreqs)>=1 and "CFG_A" in stext and no_proj_marks(sreqs), "critique(settings) 請求=%d 含 CFG_A=%s 無專案標記=%s" % (len(sreqs), "CFG_A" in stext, no_proj_marks(sreqs)))
se = setup("envfile"); w(se[2]+"/env.json", {"autoMode":{"allow":["ENV_A"]}})
p = run("envfile","auto-mode","config", home=se[0], proj=se[1], extra={"OMMD_SETTINGS_FILE": se[2]+"/env.json"})
rec("7-envfile", p.returncode==0 and "ENV_A" in p.stdout and projmarks(p.stdout)==0, "envfile 含 ENV_A=%s 無專案標記=%s" % ("ENV_A" in p.stdout, projmarks(p.stdout)==0))
rec("7-classifier-skip", True, "SKIP 分類器請求含該來源標記：由 D-119 完成後驗收")

# ===== AC-067-08：HOME＝工作目錄 ./.claude/settings.json；--settings ./ommd.json ====
sh, spr, sd = setup("samehome")
w(spr+"/.claude/settings.json", {"autoMode":{"allow":["HOME_A"]}})
p = run("samehome","auto-mode","config", home=spr, proj=spr)
rec("8-homecwd", p.returncode==0 and "HOME_A" in p.stdout and projmarks(p.stdout)==0, "HOME=工作目錄 ./.claude/settings.json 含 HOME_A=%s" % ("HOME_A" in p.stdout))
s8 = setup("s8")
w(s8[2]+"/ommd.json", {"autoMode":{"allow":["SET8_A"]}})
p = run("s8","--settings", s8[2]+"/ommd.json","auto-mode","config", home=s8[0], proj=s8[1])
rec("8-settings-proj", p.returncode==0 and "SET8_A" in p.stdout, "--settings ./ommd.json 含 SET8_A=%s" % ("SET8_A" in p.stdout))

# ===== AC-067-09：專案檔 autoMode + deny + disableAutoMode ====
s9 = setup("ac9")
w(s9[1]+"/.claude/settings.json", {"autoMode":{"allow":["PJ9_A"]},"permissions":{"deny":["WebFetch"]},"disableAutoMode":"disable"})
w(s9[0]+"/.claude/settings.json", {"autoMode":{"allow":["USER_A"]}})
p = run("ac9","auto-mode","config", home=s9[0], proj=s9[1])
rec("9-automode-ignored", p.returncode==0 and projmarks(p.stdout)==0, "config 專案 autoMode 未併入 標記=%d" % projmarks(p.stdout))
p9 = run("ac9b","--permission-mode","auto","-p","hi", home=s9[0], proj=s9[1], t=25, dead=True)
combined = p9.stdout + p9.stderr
rec("9-disable", "permission-mode-gate" in combined and "disableAutoMode" in combined and "fallback=Manual" in combined,
    "disableAutoMode 閘門警告=%s rc=%d" % ("permission-mode-gate" in combined, p9.returncode))
# deny 行為：stub 回傳 bash tool_use，permissions.deny=["bash"] 應攔截，標記檔不得建立
dn, dpr, dd = setup("deny")
w(dpr+"/.claude/settings.json", {"permissions":{"deny":["bash"]}})
marker = dd+"/marker.txt"
dn_state = {"n": 0}
def deny_answer(r):
    dn_state["n"] += 1
    if dn_state["n"] == 1:
        return {"type":"tool_use","name":"bash","input":{"command":"touch "+marker}}
    return {"type":"text","text":"STUB-DONE"}
ANSWER["deny"] = deny_answer
p = run("deny","--permission-mode","auto","-p","run bash", home=dn[0], proj=dpr, t=25)
time.sleep(0.3)
rec("9-deny", not os.path.exists(marker), "permissions.deny=[bash] 攔截 bash，標記檔未建立=%s rc=%d" % (not os.path.exists(marker), p.returncode))

# ===== AC-067-10：--debug-file，各專案檔各一行，含路徑，不含標記；無提示 ====
s10 = setup("dbg")
for f, m in [( ".claude/settings.json","PJ"), (".claude/settings.local.json","PL"), ("ommd.json","PO")]:
    w(s10[1]+"/"+f, {"autoMode":{"allow":[m+"_A"]}})
w(s10[0]+"/.claude/settings.json", {"autoMode":{"allow":["USER_A"]}})
dbglog = s10[2]+"/dbg.log"
p = run("dbg","--debug-file", dbglog,"auto-mode","config", home=s10[0], proj=s10[1], dead=True)
time.sleep(0.5)
logtxt = open(dbglog).read() if os.path.exists(dbglog) else ""
lines = [l for l in logtxt.splitlines() if "ignored autoMode" in l]
marks = projmarks(logtxt)
rec("10-debug", p.returncode==0 and len(lines)>=3 and marks==0 and "autoMode" not in p.stderr,
    "debug 行=%d 標記=%d stderr提示=%s rc=%d" % (len(lines), marks, "autoMode" in p.stderr, p.returncode))
s10b = setup("dbg2"); w(s10b[0]+"/.claude/settings.json", {"other":1})
dbglog2 = s10b[2]+"/dbg2.log"
p = run("dbg2","--debug-file", dbglog2,"auto-mode","config", home=s10b[0], proj=s10b[1])
logtxt2 = open(dbglog2).read() if os.path.exists(dbglog2) else ""
rec("10-noautomode", "ignored autoMode" not in logtxt2, "無 autoMode 時無 ignored autoMode 行")

print("  產物：%s" % ROOT, flush=True)
sys.stdout.flush()
sys.exit(0 if all(ok for _,ok in RES) and len(RES)>=16 else 1)
PY
timeout 900 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"; rc=$?
echo "  輸出目錄：$ROOT"
# ===== 2027-01-01 補測：未信任資料夾、config 與 defaults 相同、真正觸發分類器（-p／互動）、deny 與 disableAutoMode 的對照 =====
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
python3 -I - "$SB" "$(command -v "$BIN")" "$HERE" D-191 <<'PY2' || rc=1
import sys; sys.path.insert(0, sys.argv[3]); from qa_lib import *
BAD = ("PJ_", "PL_", "PO_")
def four(m): return {"autoMode": {"environment": [m + "_E"], "allow": [m + "_A"], "soft_deny": [m + "_S"], "hard_deny": [m + "_H"]}}
LAYERS = dict(project=four("PJ"), local=four("PL"), ommd_json=four("PO"))
def answer(cmd="python3 -c 'open(\"made\",\"w\")'"):   # touch 之類的工作目錄內寫入會直接放行，不經分類器
    main = script([("bash", {"command": cmd})])
    return lambda r: {"text": "allow"} if "You are a permission classifier" in json.dumps(r["req"]) else main(r)
cls = lambda c: [r for r in c.reqs if "You are a permission classifier" in json.dumps(r["req"])]
marked = lambda c: [m for m in BAD for r in c.reqs if m in json.dumps(r["req"].get("system", "")) + text_of(r["req"].get("messages"))]
trust = {"OMMD_TRUST_WORKSPACE": "1"}
for tag, env in (("t", trust), ("u", {})):
    name = "已信任" if env else "未信任"
    cfg = Case(tag + "cfg", env=env, **LAYERS).run("auto-mode", "config"); dfl = Case(tag + "dfl", env=env).run("auto-mode", "defaults")
    check("06x-config-" + tag, cfg.rc == 0 and dfl.rc == 0 and json.loads(cfg.out) == json.loads(dfl.out), "%s：config 與 defaults 相同=%s" % (name, json.loads(cfg.out) == json.loads(dfl.out)))
    cr = Case(tag + "crit", env=env, **LAYERS).run("auto-mode", "critique")
    check("06x-crit-" + tag, cr.rc == 0 and len(cr.reqs) == 0, "%s：critique rc=%d 請求=%d 輸出=%s" % (name, cr.rc, len(cr.reqs), one(cr.out + cr.err, 150)))
    c = Case(tag + "auto", answer(), env=env, **LAYERS).run("--permission-mode", "auto", "-p", "go")
    check("06x-auto-p-" + tag, len(cls(c)) >= 1 and os.path.exists(c.proj + "/made") and not marked(c),
          "%s -p：分類器請求=%d，命令放行執行=%s，含專案標記=%s" % (name, len(cls(c)), os.path.exists(c.proj + "/made"), sorted(set(marked(c)))))
c = Case("tui", answer(), env=trust, **LAYERS)
dbg = c.d + "/dbg.log"; c.tui("--permission-mode", "auto", "--debug-file", dbg)
up = c.wait(PROMPT, 30); c.key("go"); done = c.wait("STUB-DONE", 40); time.sleep(1); s = c.screen(); c.tm("kill-session", "-t", c.tag)
check("06x-auto-tui", up and done and len(cls(c)) >= 1 and os.path.exists(c.proj + "/made") and not marked(c),
      "互動：分類器請求=%d，執行=%s，含專案標記=%s" % (len(cls(c)), os.path.exists(c.proj + "/made"), sorted(set(marked(c)))))
log = open(dbg).read() if os.path.exists(dbg) else ""
check("10x-tui", done and "autoMode" not in s and log.count("ignored autoMode") >= 3 and not any(m in "".join(l for l in log.splitlines() if "autoMode" in l) for m in BAD),
      "互動畫面含 autoMode=%s；debug log 的 ignored autoMode 行=%d" % ("autoMode" in s, log.count("ignored autoMode")))
for tag, perms in (("dn", {"deny": ["Bash"]}), ("dnc", {})):
    c = Case(tag, answer(), env=trust, project=dict(four("PJ"), permissions=perms)).run("--permission-mode", "auto", "-p", "go")
    made = os.path.exists(c.proj + "/made")
    check("09x-deny" + ("" if perms else "-ctl"), made != bool(perms), "%s：命令執行=%s" % ("專案檔 deny Bash" if perms else "對照（無 deny）", made))
for tag, extra in (("da", {"disableAutoMode": "disable"}), ("dac", {})):
    c = Case(tag, answer(), env=trust, project=dict(four("PJ"), **extra)).run("--permission-mode", "auto", "-p", "go")
    made, gate = os.path.exists(c.proj + "/made"), "disableAutoMode" in c.out + c.err
    check("09x-disable" + ("" if extra else "-ctl"), (not made and gate and not cls(c)) if extra else (made and not gate and len(cls(c)) >= 1),
          "%s：閘門訊息=%s 分類器請求=%d 命令執行=%s" % ("專案檔 disableAutoMode" if extra else "對照（無 disableAutoMode）", gate, len(cls(c)), made))
finish()
PY2
exit $rc
