#!/usr/bin/env bash
# 驗收腳本 D-366（defect，無 REQ；依據 backlog D-366 列與 /home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-083/design.md 2、3.6 節）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。不連外網；模型＝127.0.0.1 stub；marketplace＝沙盒內自建目錄；
# 每個情境獨立假 HOME；managed 設定以 OMMD_MANAGED_SETTINGS_FILE 指到沙盒內檔案。
# FAIL 的 E 條件＝缺陷重現（pluginRedirects 生效後原外掛與目標都沒有作用）。
if git rev-parse >/dev/null 2>&1; then echo "中止：目前目錄在 git repo 內"; exit 2; fi
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
if git rev-parse >/dev/null 2>&1; then echo "中止：沙盒在 git repo 內"; exit 2; fi
[ ! -e /etc/oh-my-moda/managed-settings.json ] || { echo "SKIP 0 系統 managed 檔存在，OMMD_MANAGED_SETTINGS_FILE 不生效"; exit 0; }
export HOME="$SB/D-366-home"; mkdir -p "$HOME"
ROOT=$(mktemp -d "$SB/d366.XXXXXX") || exit 2
python3 -I - "$ROOT" "$BIN" <<'PY'
import http.server, json, os, subprocess, sys, threading
ROOT, BIN = os.path.realpath(sys.argv[1]), sys.argv[2]
REQS = {}; FAIL = []

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _send(self, body, ctype):
        self.send_response(200); self.send_header("content-type", ctype); self.send_header("content-length", str(len(body))); self.end_headers(); self.wfile.write(body)
    def do_GET(self):
        self._send(json.dumps({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False}).encode(), "application/json")
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        req = json.loads(raw)
        if "count_tokens" in self.path:
            return self._send(b'{"input_tokens":1}', "application/json")
        REQS.setdefault(self.path.split("/")[1], []).append(json.dumps(req, ensure_ascii=False))
        msg = {"id": "msg_1", "type": "message", "role": "assistant", "model": "moda", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}
        if not req.get("stream"):
            msg.update(content=[{"type": "text", "text": "STUB-DONE"}], stop_reason="end_turn")
            return self._send(json.dumps(msg).encode(), "application/json")
        ev = [("message_start", {"message": msg}), ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}),
              ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": "STUB-DONE"}}), ("content_block_stop", {"index": 0}),
              ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]
        self._send("".join("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e))) for e, d in ev).encode(), "text/event-stream")

S = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); S.daemon_threads = True
threading.Thread(target=S.serve_forever, daemon=True).start()
URL = "http://127.0.0.1:%d" % S.server_address[1]

def put(p, v):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    with open(p, "w") as f: f.write(v if isinstance(v, str) else json.dumps(v))
def get(p):
    try:
        with open(p, errors="replace") as f: return f.read()
    except OSError: return ""

class Case:
    """一個情境：獨立假 HOME、managed 檔、專案目錄、自建 marketplace（aa＝原外掛來源，corp＝組織核可）。"""
    def __init__(s, tag, repo=False, trust=True):
        s.tag = tag; s.d = "%s/%s" % (ROOT, tag); s.home = s.d + "/home"; s.proj = s.d + "/proj"; s.managed = s.d + "/managed.json"; s.hooklog = s.d + "/hook.log"
        os.makedirs(s.home + "/.ommd"); os.makedirs(s.proj)
        if repo:
            subprocess.run(["git", "-C", s.proj, "init", "-q"], check=True)
        s.leg = s.plugin("aa", "legacy-plugin", "LEG"); s.tgt = s.plugin("corp", "legacy-plugin", "TGT"); s.vet = s.plugin("corp", "vetted-plugin", "VET")
        s.mk = {m: {"source": {"source": "directory", "path": "%s/mk/%s" % (s.d, m)}} for m in ("aa", "corp")}
        for m, names in (("aa", ["legacy-plugin"]), ("corp", ["legacy-plugin", "vetted-plugin"])):
            put("%s/mk/%s/.claude-plugin/marketplace.json" % (s.d, m), {"name": m, "owner": {"name": "qa"}, "plugins": [{"name": n, "source": "./" + n} for n in names]})
        put(s.home + "/.ommd/settings.json", {"extraKnownMarketplaces": s.mk})
        s.redirect(None)
        s.env = {"PATH": os.environ["PATH"], "HOME": s.home, "SHELL": "/bin/bash", "LANG": "C.UTF-8", "OMMD_BASE_URL": URL + "/" + tag,
                 "OMMD_API_KEY": "qa-stub", "OMMD_MODEL": "moda", "OMMD_MANAGED_SETTINGS_FILE": s.managed, "OMMD_DEBUG": "1", "NO_PROXY": "127.0.0.1"}
        if trust: s.env["OMMD_TRUST_WORKSPACE"] = "1"
        if "OMMD_TMPDIR" in os.environ: s.env["OMMD_TMPDIR"] = os.environ["OMMD_TMPDIR"]
    def plugin(s, market, name, tok):
        p = "%s/mk/%s/%s" % (s.d, market, name)
        put(p + "/.claude-plugin/plugin.json", {"name": name, "version": "1.0.0"})
        put(p + "/skills/greet/SKILL.md", "---\nname: greet\ndescription: SKILLDESC-%s\n---\nSKILLBODY-%s\n" % (tok, tok))
        put(p + "/commands/hi.md", "---\ndescription: CMDDESC-%s\n---\nCMDBODY-%s\n" % (tok, tok))
        put(p + "/hooks/hooks.json", {"hooks": {"UserPromptSubmit": [{"hooks": [{"type": "command", "command": "echo %s >> '%s'" % (tok, s.hooklog)}]}]}})
        return p
    def redirect(s, m):
        v = {"extraKnownMarketplaces": s.mk}
        if m: v["pluginRedirects"] = m
        put(s.managed, v)
    def run(s, *a):
        p = subprocess.run(["timeout", "60", BIN, *a], cwd=s.proj, env=s.env, stdin=subprocess.DEVNULL, capture_output=True, text=True, errors="replace")
        return p.returncode, p.stdout, p.stderr
    def cmd(s, *a):
        rc, out, err = s.run("plugin", *a)
        print("INFO %s `plugin %s` rc=%d %s" % (s.tag, " ".join(x.replace(s.d, "<case>") for x in a), rc, " / ".join((out + err).replace(s.d, "<case>").split("\n"))[:300]))
        return out + err
    def reg(s):
        try: v = json.loads(get(s.home + "/.ommd/plugins/registry.json"))
        except ValueError: return "（無）"
        return "; ".join("%s en=%s src=%s path=%s%s" % (p["name"], p["enabled"], p["source"].replace(s.d, "<case>"), (p.get("path") or "無").replace(s.d, "<case>"),
                         " ->" + p["redirected_to"] if p.get("redirected_to") else "") for p in v["plugins"])
    def probe(s, label, skill="legacy-plugin:greet", cmd="legacy-plugin:hi"):
        """開三個新會話，回傳實際生效的項目（技能內文、命令內文有送進模型；hook 有執行）。"""
        eff = {}; errs = []
        before = len(get(s.hooklog).split())
        for kind, prompt, mark in (("技能", "/" + skill, "SKILLBODY-"), ("命令", "/" + cmd, "CMDBODY-")):
            n = len(REQS.get(s.tag, []))
            rc, out, err = s.run("-p", prompt)
            body = "".join(REQS.get(s.tag, [])[n:])
            eff[kind] = sorted({t for t in ("LEG", "TGT", "VET") if mark + t in body})
            errs.append("%s rc=%d 請求=%d" % (kind, rc, len(REQS.get(s.tag, [])) - n))
        rc, out, err = s.run("-p", "plain prompt")
        hooks = sorted(set(get(s.hooklog).split()[before:]))
        eff["hook"] = hooks
        warn = sorted({l.replace(s.d, "<case>") for l in err.split("\n") if "plugins" in l or "外掛" in l})
        print("INFO %s [%s] 生效 技能=%s 命令=%s hook=%s（%s）" % (s.tag, label, eff["技能"], eff["命令"], eff["hook"], "、".join(errs)))
        print("INFO %s [%s] registry: %s" % (s.tag, label, s.reg()))
        print("INFO %s [%s] 會話 stderr: %s" % (s.tag, label, " / ".join(warn)[:500] or "（無外掛相關行）"))
        return eff

def check(i, cond, msg):
    print("%s %s %s" % ("PASS" if cond else "FAIL", i, msg))
    if not cond: FAIL.append(i)
# 生效以技能與 hook 判定；命令（commands/*.md）只記錄不判定。
def only(e, tok): return all(e[k] == [tok] for k in ("技能", "hook"))
def none(e): return not (e["技能"] or e["hook"])
def anyeff(e): return bool(e["技能"]) and bool(e["hook"])
BARE = {"legacy-plugin": "legacy-plugin@corp"}

# ---- 對照 ----
c = Case("c1")
rc, out, err = c.run("plugin", "install", c.leg)
print("INFO c1 `plugin install` rc=%d" % rc)
for l in (out + err).split("\n"):
    if "does not" in l: print("INFO c1 安裝警告全文: " + l.replace(c.d, "<case>"))
check("C1", only(c.probe("未設導向"), "LEG"), "對照：只裝原外掛、不設 pluginRedirects，技能與 hook 生效（LEG）")
c = Case("c2"); c.cmd("install", c.tgt)
check("C2", only(c.probe("目標由路徑安裝"), "TGT"), "對照：目標單獨由目錄安裝，技能與 hook 生效（TGT）")
c = Case("c3"); c.cmd("install", "legacy-plugin@corp")
e = c.probe("目標由 marketplace 安裝")
check("C3", only(e, "TGT"), "對照：`plugin install legacy-plugin@corp`（導向目標的寫法）單獨安裝後生效；實際 技能=%s 命令=%s hook=%s" % (e["技能"], e["命令"], e["hook"]))

# ---- 導向（裸名鍵，SA-273 支援的寫法；marketplace 由 managed 與使用者設定宣告）----
c = Case("r1"); c.cmd("install", c.leg)
check("R0", only(c.probe("導向前"), "LEG"), "同一 HOME 導向前原外掛生效")
c.redirect(BARE)
e = c.probe("已設導向、尚未執行任何 plugin 命令")
print("INFO r1 設定導向後、未執行 plugin 命令時原外掛仍生效=%s" % only(e, "LEG"))
c.cmd("list")
e = c.probe("執行 plugin list 之後")
check("E1", anyeff(e), "導向套用後原外掛或目標至少一者生效；實際 技能=%s 命令=%s hook=%s" % (e["技能"], e["命令"], e["hook"]))
# 使用者自行補裝目標
c.cmd("install", "legacy-plugin@corp")
e1 = c.probe("補裝 legacy-plugin@corp 之後")
c.cmd("list")
e2 = c.probe("補裝後再執行 plugin list")
check("E2", anyeff(e1) and anyeff(e2), "補裝目標後外掛恢復生效；實際 補裝後=%s list 後=%s" % (e1["技能"], e2["技能"]))

c = Case("r2"); c.cmd("install", c.leg); c.redirect(BARE); c.cmd("list")
c.redirect(None); c.cmd("list")
e = c.probe("移除 pluginRedirects 之後")
check("E3", only(e, "LEG"), "移除 pluginRedirects 後原外掛自動恢復；實際 技能=%s 命令=%s hook=%s" % (e["技能"], e["命令"], e["hook"]))
c.cmd("enable", "legacy-plugin")
check("R9", only(c.probe("移除導向後手動 enable"), "LEG"), "移除導向後以 `plugin enable legacy-plugin` 可手動復原")

c = Case("r3"); c.cmd("install", c.leg); c.redirect(BARE); c.cmd("list"); c.cmd("enable", "legacy-plugin")
e = c.probe("導向存在時手動 enable 原外掛")
print("INFO r3 導向存在時手動 enable 後原外掛生效=%s（enable 本身是 plugin 命令，之後未再執行其他 plugin 命令）" % only(e, "LEG"))
c.cmd("list")
e = c.probe("enable 後再執行 plugin list")
print("INFO r3 enable 後再 list：技能=%s 命令=%s hook=%s" % (e["技能"], e["命令"], e["hook"]))

# ---- 設計情境表：鍵與目標都是 外掛@marketplace，目標 marketplace 由 managed 宣告 ----
FULL = {"legacy-plugin@aa": "legacy-plugin@corp"}
c = Case("m1"); c.cmd("install", c.leg); c.redirect(FULL); c.cmd("list")
e = c.probe("managed 宣告、外掛@marketplace 鍵、原外掛由路徑安裝")
print("INFO m1 原外掛仍生效=%s 目標生效=%s" % (only(e, "LEG"), only(e, "TGT")))
c = Case("m2"); c.cmd("install", "legacy-plugin@aa"); c.redirect(FULL); c.cmd("list")
e = c.probe("managed 宣告、外掛@marketplace 鍵、原外掛由 marketplace 安裝")
print("INFO m2 任何外掛生效=%s" % (not none(e)))
c = Case("m3"); c.cmd("install", c.leg)
put(c.home + "/.ommd/settings.json", {}); c.redirect(BARE); c.cmd("list")
e = c.probe("marketplace 只由 managed 宣告、裸名鍵")
check("E4", anyeff(e), "managed 宣告 marketplace 的導向後至少一者生效；實際 技能=%s 命令=%s hook=%s" % (e["技能"], e["命令"], e["hook"]))

# ---- 目標已由路徑安裝 ----
c = Case("v1"); c.cmd("install", c.leg); c.cmd("install", c.vet); c.redirect({"legacy-plugin": "vetted-plugin@corp"}); c.cmd("list")
e = c.probe("目標 vetted-plugin 已由路徑安裝、導向寫 vetted-plugin@corp", "vetted-plugin:greet", "vetted-plugin:hi")
print("INFO v1 目標寫 name@marketplace：目標生效=%s" % only(e, "VET"))
c = Case("v2"); c.cmd("install", c.leg); c.cmd("install", c.vet); c.redirect({"legacy-plugin": "vetted-plugin"}); c.cmd("list")
e = c.probe("目標 vetted-plugin 已由路徑安裝、導向寫裸名", "vetted-plugin:greet", "vetted-plugin:hi")
check("R10", only(e, "VET"), "正向對照：目標已安裝且以裸名指定時，目標生效、原外掛停用")

# ---- git repo 內案例 ----
for tag, trust in (("g1", True), ("g2", False)):
    c = Case(tag, repo=True, trust=trust); c.cmd("install", c.leg)
    a = c.probe("repo 內導向前 trust_env=%s" % trust)
    c.redirect(BARE); c.cmd("list")
    b = c.probe("repo 內導向後 trust_env=%s" % trust)
    check(tag.upper() + "-ctl", only(a, "LEG"), "repo 內（OMMD_TRUST_WORKSPACE=%d）導向前原外掛生效" % trust)
    check(tag.upper(), anyeff(b), "repo 內（OMMD_TRUST_WORKSPACE=%d）導向後至少一者生效；實際 技能=%s 命令=%s hook=%s" % (trust, b["技能"], b["命令"], b["hook"]))

S.shutdown()
sys.exit(1 if FAIL else 0)
PY
