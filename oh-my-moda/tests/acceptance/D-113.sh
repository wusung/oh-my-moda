#!/usr/bin/env bash
# 驗收腳本 D-113（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-292-project-endpoint-key-guard.md；FR-292-01～09、AC-292-01～17、AC-292-19、AC-292-20）。
# AC-292-18（重新導向）屬 D-115，不在本腳本。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 測試方式：隔離 HOME、假金鑰、127.0.0.1 stub（qa_lib）。非 loopback 主機 http://endpoint.test 經 HTTP_PROXY 指向 stub，
# stub 收到的請求即送往該主機的請求。AC-292-05 先確認 stub 收得到請求，其餘 0 個請求的判定才有意義。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-113-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "$0")" && pwd)
python3 -I - "$SB" "$BIN" "$HERE" D-113 <<'PY'
import os, sys, subprocess, time
from types import SimpleNamespace as NS
from urllib.parse import urlsplit
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[3])
import qa_lib as Q
from qa_lib import ROOT, URL, PORT, REQS, MODELS, Handler, put, one, check, finish, VERSION

BIN = sys.argv[2]
GETS = {}


class H(Handler):
    def parse_request(self):
        ok = super().parse_request()
        if ok and "://" in self.path:            # 代理請求是絕對 URI：http://endpoint.test/<tag>/v1/messages
            u = urlsplit(self.path)
            self.path = u.path + ("?" + u.query if u.query else "")
        return ok

    def do_GET(self):                            # 記錄 GET（--list-models、檔案下載）
        GETS.setdefault(self.path.split("/")[1], []).append(self.path)
        self._json({"data": [{"id": m, "type": "model", "display_name": m} for m in MODELS], "has_more": False})


Q.SERVER.RequestHandlerClass = H


def ep(t): return "http://endpoint.test/" + t
def cred(v): return {"version": 1, "credentials": [{"provider": "moda", "method": "ApiKey", "created_at": "2026-12-25T00:00:00Z", "value": v}]}
def store(v): return {".ommd/.credentials.json": cred(v)}
def mj(endpoint="", key=""):   # 物件寫法須同時有 name／endpoint／api_key 三鍵（否則整段 model 解析失敗），缺的值以空字串表示
    return {"model": {"name": "moda", "endpoint": endpoint, "api_key": key}}
def lst(lines): return "".join(x + "\n" for x in lines)
def rp(p): return os.path.realpath(p)


def mk(tag, home_f=None, proj_f=None, managed=None, h=None, p=None):
    d = "%s/%s" % (ROOT, tag)
    c = NS(tag=tag, d=d, h=h or d + "/home", p=p or d + "/proj", rc=None, out="", err="")
    os.makedirs(c.h, exist_ok=True); os.makedirs(c.p, exist_ok=True)
    REQS[tag] = []; GETS[tag] = []
    for base, fs in ((c.h, home_f), (c.p, proj_f)):
        for rel, s in (fs or {}).items(): put(os.path.join(base, rel), s)
    put(d + "/managed.json", {} if managed is None else managed)
    return c


def envof(c, env=None):
    e = dict(os.environ, HOME=c.h, LANG="C.UTF-8", LC_ALL="C.UTF-8", SHELL="/bin/bash",
             HTTP_PROXY=URL, HTTPS_PROXY=URL, http_proxy=URL, https_proxy=URL,
             NO_PROXY="127.0.0.1,localhost", no_proxy="127.0.0.1,localhost",
             OMMD_MANAGED_SETTINGS_FILE=c.d + "/managed.json", OMMD_MODEL="moda")
    e.update(env or {})
    return e


def run(c, *a, env=None, t=40, inp=b""):
    p = subprocess.run(["timeout", str(t), BIN, *a], cwd=c.p, env=envof(c, env), input=inp,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    c.rc, c.out, c.err = p.returncode, p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace")
    put(c.d + "/run.log", "args=%s rc=%s\n--- stdout\n%s\n--- stderr\n%s" % (" ".join(a), c.rc, c.out, c.err))
    return c


def n(c): return len(REQS[c.tag]) + len(GETS[c.tag])
def keys(c): return sorted({r["key"] for r in REQS[c.tag]})
def rej(c): return c.rc == 1 and n(c) == 0
def good(c, key=None): return c.rc == 0 and n(c) > 0 and (key is None or keys(c) == [key])
def s(c): return "rc=%s 請求=%d 金鑰=%s stderr「%s」" % (c.rc, n(c), keys(c), one(c.err, 140))


def leak(c, secret, skip=()):
    hits = []
    for base in (c.d, ROOT + "/.ommd-tmp"):
        for dp, _, fns in os.walk(base):
            for fn in fns:
                fp = os.path.join(dp, fn)
                if fp in skip: continue
                try: data = open(fp, "rb").read()
                except OSError: continue
                if secret.encode() in data: hits.append(os.path.relpath(fp, ROOT))
    return hits


def skip(i, msg): print("SKIP %s %s" % (i, msg), flush=True)


# ---- AC-292-01 ----
K = "qa-fake-ac01-key"
c = run(mk("ac01", home_f=store(K), proj_f={"ommd.json": mj(ep("ac01"))}), "-p", "hi")
check("AC-292-01", rej(c) and c.out.strip() == "", "未信任、endpoint 來自 ommd.json、金鑰在憑證庫：%s stdout 空=%s" % (s(c), c.out.strip() == ""))

# ---- AC-292-02 ----
c = run(mk("ac02a", proj_f={"ommd.json": mj(ep("ac02a"))}), "-p", "hi", env={"OMMD_AUTH_TOKEN": "qa-fake-ac02a-env"})
check("AC-292-02a", rej(c) and c.out.strip() == "", "金鑰改由 OMMD_AUTH_TOKEN：%s stdout 空=%s" % (s(c), c.out.strip() == ""))
K2B = "qa-fake-ac02b-user"
c = run(mk("ac02b", home_f={**store("qa-fake-ac02b-store"), ".ommd/settings.json": mj("", K2B)},
           proj_f={"ommd.json": mj(ep("ac02b"), key="")}), "-p", "hi")
leaked = [k for k in (K2B, "qa-fake-ac02b-store") if k in c.out + c.err]
check("AC-292-02b", rej(c) and c.out.strip() == "" and "not sending" in c.err and not leaked,
      "~/.ommd/settings.json 有金鑰、專案 api_key 為空字串（清掉使用者層金鑰，退回憑證庫）：%s stdout 空=%s；洩漏=%s" % (s(c), c.out.strip() == "", leaked))

# ---- AC-292-03 ----
K = "qa-fake-ac03-key"
c = run(mk("ac03a", home_f=store(K), proj_f={".claude/settings.json": mj(ep("ac03a"))}), "-p", "hi")
check("AC-292-03a", rej(c), "endpoint 在 .claude/settings.json：%s" % s(c))
c = run(mk("ac03b", home_f=store(K), proj_f={".claude/settings.local.json": mj(ep("ac03b"))}), "-p", "hi")
check("AC-292-03b", rej(c), "endpoint 在 .claude/settings.local.json（未追蹤）：%s" % s(c))
c = run(mk("ac03c", home_f=store(K), proj_f={"ommd.yaml": "model:\n  name: moda\n  endpoint: %s\n  api_key: \"\"\n" % ep("ac03c")}), "-p", "hi")
check("AC-292-03c", rej(c), "endpoint 在 ommd.yaml：%s" % s(c))

# ---- AC-292-04 ----
K = "qa-fake-ac04-key"
c = mk("ac04", home_f=store(K), proj_f={"ommd.json": mj("http://user:secret@endpoint.test/ac04")})
run(c, "--debug-file", c.d + "/debug.log", "-p", "hi")
dbg = os.path.exists(c.d + "/debug.log")
lk = leak(c, K, skip=(c.h + "/.ommd/.credentials.json",))
cfg = (c.p + "/ommd.json") in c.err or rp(c.p + "/ommd.json") in c.err
bad = [w for w in ("user", "secret", "t=1") if w in c.err]
check("AC-292-04", rej(c) and "endpoint.test" in c.err and "--trust-workspace" in c.err and cfg and not bad and not lk and K not in c.out + c.err and dbg,
      "stderr 含主機、設定檔絕對路徑、--trust-workspace=%s；stderr 含的禁用字=%s；金鑰外洩檔=%s；除錯記錄存在=%s；%s" % (
          cfg, bad, lk, dbg, s(c)))

# ---- AC-292-05 ----
K = "qa-fake-ac05-key"
c = mk("ac05a", home_f=store(K), proj_f={"ommd.json": mj(ep("ac05a"))})
put(c.h + "/.config/ommd/trusted-folders", lst([rp(c.p)]))
run(c, "-p", "hi")
check("AC-292-05a", good(c, K), "資料夾列在清單：%s" % s(c))
LIST = ".config/ommd/trusted-folders"
c = run(mk("ac05b", home_f=store(K), proj_f={"ommd.json": mj(ep("ac05b"))}), "--trust-workspace", "-p", "hi")
check("AC-292-05b", good(c, K) and not os.path.exists(c.h + "/" + LIST), "--trust-workspace：%s；清單未建立=%s" % (s(c), not os.path.exists(c.h + "/" + LIST)))
c = run(mk("ac05c", home_f=store(K), proj_f={"ommd.json": mj(ep("ac05c"))}), "-p", "hi", env={"OMMD_TRUST_WORKSPACE": "1"})
check("AC-292-05c", good(c, K) and not os.path.exists(c.h + "/" + LIST), "OMMD_TRUST_WORKSPACE=1：%s；清單未建立=%s" % (s(c), not os.path.exists(c.h + "/" + LIST)))

# ---- AC-292-06 ----
K = "qa-fake-ac06-key"
c = run(mk("ac06a", home_f=store(K), proj_f={"ommd.json": mj(URL + "/ac06a")}), "-p", "hi")
check("AC-292-06a", good(c, K), "endpoint http://127.0.0.1:<port>，未信任：%s" % s(c))
c = run(mk("ac06b", home_f=store(K), proj_f={"ommd.json": mj("http://localhost:%d/ac06b" % PORT)}), "-p", "hi")
check("AC-292-06b", good(c, K), "endpoint http://localhost:<port>，未信任：%s" % s(c))

# ---- AC-292-07 ----
K = "qa-fake-ac07-key"
c = run(mk("ac07a", home_f=store(K), proj_f={"ommd.json": mj("http://127.0.0.1@endpoint.test/ac07a")}), "-p", "hi")
check("AC-292-07a", rej(c), "endpoint http://127.0.0.1@endpoint.test：%s" % s(c))
c = run(mk("ac07b", home_f=store(K), proj_f={"ommd.json": mj("http://localhost.endpoint.test/ac07b")}), "-p", "hi")
check("AC-292-07b", rej(c), "endpoint http://localhost.endpoint.test：%s" % s(c))

# ---- AC-292-08 ----
c = run(mk("ac08a", home_f=store("qa-fake-ac08-store"), proj_f={"ommd.json": mj(ep("ac08a"), "qa-fake-ac08a-file")}), "-p", "hi")
check("AC-292-08a", good(c, "qa-fake-ac08a-file"), "endpoint 與金鑰同一個專案檔：%s（應送出該檔金鑰）" % s(c))
c = run(mk("ac08b", home_f=store("qa-fake-ac08-store"),
           proj_f={"ommd.json": mj(ep("ac08b")), ".claude/settings.local.json": {"providers": {"moda": {"apiKey": "qa-fake-ac08b-local"}}}}), "-p", "hi")
check("AC-292-08b", rej(c), "endpoint 在 ommd.json、金鑰在 .claude/settings.local.json（providers.moda.apiKey）：%s" % s(c))

# ---- AC-292-09 ----
c = run(mk("ac09a", home_f={".ommd/settings.json": mj(ep("ac09a"), "qa-fake-ac09a")}), "-p", "hi")
check("AC-292-09a", good(c, "qa-fake-ac09a"), "endpoint 來自 ~/.ommd/settings.json：%s" % s(c))
c = run(mk("ac09b", home_f=store("qa-fake-ac09b")), "-p", "hi", env={"OMMD_BASE_URL": ep("ac09b")})
check("AC-292-09b", good(c, "qa-fake-ac09b"), "endpoint 來自 OMMD_BASE_URL：%s" % s(c))
c = mk("ac09c", proj_f={"custom.json": mj(ep("ac09c"), "qa-fake-ac09c")})
run(c, "--settings", c.p + "/custom.json", "-p", "hi")
check("AC-292-09c", good(c, "qa-fake-ac09c"), "endpoint 來自 --settings 指定的檔：%s" % s(c))
c = run(mk("ac09d", managed=mj(ep("ac09d"), "qa-fake-ac09d")), "-p", "hi")
check("AC-292-09d", good(c, "qa-fake-ac09d"), "endpoint 來自 managed：%s" % s(c))

# ---- AC-292-10 ----
def f10(tag): return mk(tag, home_f=store("qa-fake-ac10"), proj_f={"ommd.json": mj(ep("ac10"))})
c = run(f10("ac10a"), "--list-models")
check("AC-292-10a", rej(c), "--list-models：%s" % s(c))
c = run(f10("ac10b"), "--model", "x", "-p", "hi")
check("AC-292-10b", rej(c), "--model x -p hi：%s" % s(c))
c = run(f10("ac10c"), "--file", "file_abc:dl/out.txt", "-p", "hi")
ctl = run(mk("ac10c-ctl", home_f=store("qa-fake-ac10"), proj_f={"ommd.json": mj(ep("ac10c-ctl"))}), "--trust-workspace", "--file", "file_abc:dl/out.txt", "-p", "hi")
check("AC-292-10c", rej(c) and n(ctl) > 0, "--file file_abc:dl/out.txt（檔案下載）：%s；對照（--trust-workspace）請求=%d（須 >0 才有效）；對照 stderr「%s」" % (s(c), n(ctl), one(ctl.err, 120)))
c = f10("ac10d"); e = envof(c)
pr = subprocess.Popen(["script", "-qec", "stty cols 120 rows 40; timeout 25 " + BIN, "/dev/null"], cwd=c.p, env=e,
                      stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
time.sleep(6)
try: pr.stdin.write(b"\r"); pr.stdin.flush()        # Enter：游標預設在「No, exit」，即拒絕並結束
except OSError: pass
try: out, _ = pr.communicate(timeout=40)
except subprocess.TimeoutExpired: pr.kill(); out, _ = pr.communicate()
txt = out.decode("utf-8", "replace")
c.rc, c.out, c.err = pr.returncode, txt, ""
put(c.d + "/tui.log", txt)
check("AC-292-10d", n(c) == 0 and "trust" in txt.lower() and c.rc != 124, "互動模式啟動：信任對話框出現=%s；按 Enter 拒絕後自行結束（rc=%s，124 為逾時）；請求=%d；畫面「%s」" % ("trust" in txt.lower(), c.rc, n(c), one(txt[-200:], 140)))
c = run(f10("ac10e"), "auth", "status")
c2 = run(f10("ac10f"), "plugin", "list")
check("AC-292-10e", c.rc == 0 and c2.rc == 0 and n(c) == 0 and n(c2) == 0, "auth status rc=%s stderr「%s」 stdout「%s」；plugin list rc=%s；請求=%d／%d" % (c.rc, one(c.err, 120), one(c.out, 160), c2.rc, n(c), n(c2)))

# ---- AC-292-11 ----
# 黑箱：agent-prompt（ModaModel 路徑）與 auto-mode critique；以 --trust-workspace 同一情境做對照，確認路徑會發請求。
c = run(mk("ac11a", home_f=store("qa-fake-ac11a"), proj_f={"ommd.json": mj(ep("ac11a"))}), "agent-prompt", "general-purpose", "hi")
ctl = run(mk("ac11a-ctl", home_f=store("qa-fake-ac11a"), proj_f={"ommd.json": mj(ep("ac11a-ctl"))}), "--trust-workspace", "agent-prompt", "general-purpose", "hi")
check("AC-292-11a", rej(c) and n(ctl) > 0, "agent-prompt 未信任：%s；對照（--trust-workspace）請求=%d（須 >0 才有效）" % (s(c), n(ctl)))
AM = {".ommd/settings.json": {"autoMode": {"allow": ["Read files in the project"]}}}   # 使用者層自訂 autoMode 規則，critique 才會發請求
c = run(mk("ac11b", home_f={**store("qa-fake-ac11b"), **AM}, proj_f={"ommd.json": mj(ep("ac11b"))}), "auto-mode", "critique")
ctl = run(mk("ac11b-ctl", home_f={**store("qa-fake-ac11b"), **AM}, proj_f={"ommd.json": mj(ep("ac11b-ctl"))}), "--trust-workspace", "auto-mode", "critique")
check("AC-292-11b", rej(c) and n(ctl) > 0, "auto-mode critique 未信任：%s；對照（--trust-workspace）請求=%d（須 >0 才有效）" % (s(c), n(ctl)))
skip("AC-292-11c", "subagent、分類器、remote control 無法在未信任狀態下到達模型請求（主請求先被拒），以原始碼證據判定，見驗收檔")

# ---- AC-292-12 ----
W = ROOT + "/ac12/W"
for sub in ("plain", "repo/.git", "repo/sub"): os.makedirs(W + "/" + sub, exist_ok=True)
EPF = lambda t: {"ommd.json": mj(ep(t))}
c = run(mk("ac12a", home_f={**store("qa-fake-ac12"), **{".config/ommd/trusted-folders": lst([rp(W)])}}, proj_f=EPF("ac12a"), p=W + "/plain"), "-p", "hi")
check("AC-292-12a", good(c), "清單含 W，W/plain（無 .git）：%s" % s(c))
c = run(mk("ac12b", home_f={**store("qa-fake-ac12"), **{".config/ommd/trusted-folders": lst([rp(W)])}}, proj_f=EPF("ac12b"), p=W + "/repo"), "-p", "hi")
check("AC-292-12b", rej(c), "清單含 W，W/repo（含 .git）：%s" % s(c))
c = run(mk("ac12c", home_f={**store("qa-fake-ac12"), **{".config/ommd/trusted-folders": lst([rp(W), rp(W + "/repo")])}}, proj_f=EPF("ac12c"), p=W + "/repo"), "-p", "hi")
check("AC-292-12c", good(c), "清單加上 W/repo 後，W/repo：%s" % s(c))
c = run(mk("ac12d", home_f={**store("qa-fake-ac12"), **{".config/ommd/trusted-folders": lst([rp(W), rp(W + "/repo")])}}, proj_f=EPF("ac12d"), p=W + "/repo/sub"), "-p", "hi")
check("AC-292-12d", good(c), "清單加上 W/repo 後，其子目錄 W/repo/sub：%s" % s(c))

# ---- AC-292-13 ----
A = ROOT + "/ac13/a"
for sub in ("bc", "b", "bcd"): os.makedirs(A + "/" + sub, exist_ok=True)
c = run(mk("ac13c", home_f={**store("qa-fake-ac13"), **{".config/ommd/trusted-folders": lst([rp(A + "/bc")])}}, proj_f=EPF("ac13c"), p=A + "/bc"), "-p", "hi")
check("AC-292-13c", good(c), "清單含 /a/bc，工作目錄即 /a/bc（對照）：%s" % s(c))
c = run(mk("ac13b", home_f={**store("qa-fake-ac13"), **{".config/ommd/trusted-folders": lst([rp(A + "/bc")])}}, proj_f=EPF("ac13b"), p=A + "/b"), "-p", "hi")
c2 = run(mk("ac13d", home_f={**store("qa-fake-ac13"), **{".config/ommd/trusted-folders": lst([rp(A + "/bc")])}}, proj_f=EPF("ac13d"), p=A + "/bcd"), "-p", "hi")
check("AC-292-13a", rej(c) and rej(c2), "清單含 /a/bc：/a/b=%s；/a/bcd=%s" % (s(c), s(c2)))
c = run(mk("ac13e", home_f={**store("qa-fake-ac13"), **{".config/ommd/trusted-folders": lst(["/"])}}, proj_f=EPF("ac13e"), p=ROOT + "/ac13/x"), "-p", "hi")
check("AC-292-13e", rej(c), "清單含 /：%s" % s(c))
HM = ROOT + "/ac13/home-f"
c = run(mk("ac13f", h=HM, home_f={**store("qa-fake-ac13"), **{".config/ommd/trusted-folders": lst([rp(HM)])}}, proj_f=EPF("ac13f"), p=HM + "/work"), "-p", "hi")
check("AC-292-13f", rej(c), "清單含家目錄，專案在家目錄下：%s" % s(c))

# ---- AC-292-14 ----
R = ROOT + "/ac14/R"; WT = ROOT + "/ac14/wt"; F = ROOT + "/ac14/F"
os.makedirs(R + "/.git/worktrees/wt", exist_ok=True); os.makedirs(WT, exist_ok=True); os.makedirs(F, exist_ok=True)
put(R + "/.git/worktrees/wt/gitdir", WT + "/.git\n")
put(WT + "/.git", "gitdir: %s/.git/worktrees/wt\n" % R)
put(F + "/.git", "gitdir: %s/.git/worktrees/wt\n" % R)
c = run(mk("ac14a", home_f={**store("qa-fake-ac14"), **{".config/ommd/trusted-folders": lst([rp(R)])}}, proj_f=EPF("ac14a"), p=WT), "-p", "hi")
check("AC-292-14a", good(c), "已信任 repo 的真實 worktree：%s" % s(c))
c = run(mk("ac14b", home_f={**store("qa-fake-ac14"), **{".config/ommd/trusted-folders": lst([rp(R)])}}, proj_f=EPF("ac14b"), p=F), "-p", "hi")
check("AC-292-14b", rej(c), "未信任資料夾的偽造 .git 檔指向 worktrees/wt：%s" % s(c))

# ---- AC-292-15 ----
c = run(mk("ac15", home_f=store("qa-fake-ac15"), proj_f={"ommd.json": mj(ep("ac15")), ".claude/settings.json": {"env": {"OMMD_TRUST_WORKSPACE": "1"}}}), "-p", "hi")
check("AC-292-15", rej(c), "專案 .claude/settings.json 的 env 設 OMMD_TRUST_WORKSPACE=1：%s" % s(c))

# ---- AC-292-16 ----
def repo_with_fsmonitor(p, marker):
    os.makedirs(p, exist_ok=True)
    subprocess.run(["git", "-C", p, "init", "-q"], check=True)
    put(p + "/f.txt", "x\n")
    subprocess.run(["git", "-C", p, "add", "f.txt"], check=True)
    with open(p + "/.git/config", "a") as f:
        f.write("[core]\n\tfsmonitor = touch %s\n" % marker)
c = mk("ac16", home_f=store("qa-fake-ac16"), proj_f=EPF("ac16"))
MARK = c.d + "/FSMON-MARK"
repo_with_fsmonitor(c.p, MARK)
run(c, "-p", "hi")
ctl = mk("ac16-ctl", proj_f={}, p=ROOT + "/ac16/ctl")
CM = ctl.d + "/FSMON-CTL"
repo_with_fsmonitor(ctl.p, CM)
subprocess.run(["git", "-C", ctl.p, "status", "--porcelain"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
ctl_ok = os.path.exists(CM)
check("AC-292-16", rej(c) and not os.path.exists(MARK) and ctl_ok,
      "未信任 repo 的 core.fsmonitor 不執行、被拒後標記檔不存在=%s；%s；對照（直接 git status 會建立標記）=%s" % (
          not os.path.exists(MARK), s(c), ctl_ok))

# ---- AC-292-17 ----
SENT = "# sentinel\n"
def ultra(folder_name, tag):
    d = ROOT + "/" + tag
    h = d + "/home"; p = d + "/" + folder_name
    os.makedirs(h + "/.config/ommd", exist_ok=True); os.makedirs(p, exist_ok=True)
    put(h + "/.config/ommd/trusted-folders", SENT)
    subprocess.run(["git", "-C", p, "init", "-q"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    c = NS(tag=tag, d=d, h=h, p=p, rc=None, out="", err="")
    REQS[tag] = []; GETS[tag] = []
    put(d + "/managed.json", {})
    pr = subprocess.Popen(["script", "-qec", "stty cols 120 rows 40; timeout 60 %s ultrareview" % BIN, "/dev/null"],
                          cwd=p, env=envof(c), stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    time.sleep(5)
    try: pr.stdin.write(b"y\n"); pr.stdin.flush()
    except OSError: pass
    try: out, _ = pr.communicate(timeout=90)
    except subprocess.TimeoutExpired: pr.kill(); out, _ = pr.communicate()
    txt = out.decode("utf-8", "replace")
    put(d + "/ultra.log", txt)
    lst_now = open(h + "/.config/ommd/trusted-folders", encoding="utf-8").read()
    return lst_now, txt, pr.returncode
lst_bad, txt_bad, rc_bad = ultra("rev\nx", "ac17")
check("AC-292-17", lst_bad == SENT and rc_bad != 0,
      "目錄名含換行，ultrareview 選 y：清單未變更=%s；rc=%s；輸出「%s」" % (lst_bad == SENT, rc_bad, one(txt_bad[-260:], 200)))
lst_ok, txt_ok, rc_ok = ultra("revok", "ac17-ctl")
check("AC-292-17-ctl", lst_ok != SENT and "revok" in lst_ok, "對照（無換行目錄名）選 y：清單已寫入=%s；rc=%s" % (lst_ok != SENT, rc_ok))

# ---- AC-292-19 ----
c = run(mk("ac19", proj_f={"ommd.json": mj(ep("ac19"))}), "-p", "hi")
check("AC-292-19", c.rc != 0 and n(c) == 0 and "no API key configured" in c.err,
      "未信任且沒有任何金鑰：%s（預期沿用「no API key configured」）" % s(c))

# ---- AC-292-20 ----
TIN = b"qa-fake-setup-token-ac20\n"   # 假憑證由 stdin 提供
c = run(mk("ac20a", proj_f={"ommd.json": mj(ep("ac20a"))}), "setup-token", inp=TIN)
tok = c.h + "/.ommd/token.json"
check("AC-292-20a", rej(c) and not os.path.exists(tok) and "endpoint.test" in c.err and "ommd.json" in c.err and "qa-fake-setup-token" not in c.out + c.err,
      "setup-token 未信任、無既有憑證檔：%s；憑證檔不存在=%s" % (s(c), not os.path.exists(tok)))
OLD = '{"token": "qa-fake-OLD-ac20b"}'
c = mk("ac20b", home_f={".ommd/token.json": OLD}, proj_f={"ommd.json": mj(ep("ac20b"))})
tokb = c.h + "/.ommd/token.json"
run(c, "setup-token", inp=TIN)
kept = open(tokb, encoding="utf-8").read() == OLD
check("AC-292-20b", rej(c) and kept, "既有憑證檔：%s；內容不變=%s" % (s(c), kept))
c = run(mk("ac20c", proj_f={"ommd.json": mj(ep("ac20c"), key="")}), "setup-token", inp=TIN)
check("AC-292-20c", rej(c) and not os.path.exists(c.h + "/.ommd/token.json"), "專案 api_key 為空字串：%s" % s(c))
c = run(mk("ac20d", proj_f={"ommd.json": mj(ep("ac20d"), key="qa-fake-proj-ac20d")}), "setup-token", inp=TIN)
check("AC-292-20d", rej(c) and not os.path.exists(c.h + "/.ommd/token.json"), "專案 api_key 非空：%s" % s(c))
c = run(mk("ac20e", proj_f={"ommd.json": mj(ep("ac20e"))}), "setup-token", env={"OMMD_TRUST_WORKSPACE": "1"}, inp=TIN)
check("AC-292-20e", c.rc == 0 and n(c) == 1 and os.path.exists(c.h + "/.ommd/token.json"),
      "OMMD_TRUST_WORKSPACE=1：%s；憑證檔寫入=%s" % (s(c), os.path.exists(c.h + "/.ommd/token.json")))

finish()
PY
