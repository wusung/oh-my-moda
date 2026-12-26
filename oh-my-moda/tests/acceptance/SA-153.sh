#!/usr/bin/env bash
# 驗收腳本 SA-153（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-153-permission-model.md，AC-153-01～11）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]；設 QA_EXPECT_VER 時版本不符即停止。
# 2026-12-22 改寫：全部改用 127.0.0.1 stub（不呼叫真模型），以「指令是否真的執行（標記檔）＋tool_result 內容」判定；
#   不再用啟動提示「tool calls denied by default」當作拒絕的證據（該提示與個別呼叫是否被拒無關）。
# 每個情境有自己的 HOME、專案目錄與 stub 路徑 /<tag>，最多 4 個同時跑；互動情境用 PTY。約 30 秒。11c：README 已依使用者要求移除權限章節，沒有該章節時列 SKIP。
# 後續規格：REQ-043（--permission-prompts 值改為 host／none，舊值為別名）、REQ-180／D-070（auto 模式走分類器）；受影響的條件在輸出註明。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
# 版本閘：印出受測執行檔完整路徑與版本；設 QA_EXPECT_VER 時版本不符即停止
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
[ -z "${QA_EXPECT_VER:-}" ] || python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/ommd_version.py check "$QA_EXPECT_VER" <<<"$VER" || { echo "版本不符：預期 $QA_EXPECT_VER，停止"; exit 2; }
ROOT=$(mktemp -d "$SB/acc-sa153-XXXXXX") || exit 2
export SA153_README=${SA153_README:-/home/ubuntu/Workspace/oh-my-moda/README.md}
cat > "$ROOT/drive.py" <<'PY'
import concurrent.futures as cf, fcntl, http.server, json, os, pty, re, secrets, select, signal, struct, subprocess, sys, termios, threading, time
ROOT, BIN = sys.argv[1:3]; KEY = "sa153-" + secrets.token_hex(12); SCEN = {}; REQS = {}; LOCK = threading.Lock(); fail = 0

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": m, "type": "model", "display_name": m} for m in ("sa153-model", "sa153-alt")], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        tag = self.path.split("/")[1]; sc = SCEN[tag]; model = req.get("model", ""); msgs = req.get("messages") or [{}]
        flat = lambda c: c if isinstance(c, str) else "\n".join(b.get("text", "") for b in c or [] if isinstance(b, dict))
        cls = "You are a permission classifier" in flat(req.get("system")) + flat(msgs[0].get("content"))
        trs = [b for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        txt = lambda c: c if isinstance(c, str) else "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in c or [])
        with LOCK: REQS[tag].append({"cls": cls, "model": model, "tools": [t.get("name") for t in req.get("tools") or []],
                                     "trs": [(bool(b.get("is_error")), txt(b.get("content"))) for b in trs]})
        if cls: blk, stop = {"type": "text", "text": sc["verdict"]}, "end_turn"
        elif len(trs) < len(sc["steps"]):
            n, i = sc["steps"][len(trs)]; blk, stop = {"type": "tool_use", "id": "toolu_%d" % len(trs), "name": n, "input": i}, "tool_use"
        else: blk, stop = {"type": "text", "text": "SA153-DONE"}, "end_turn"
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
clean = lambda b: re.sub(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))

def tty(argv, env, cwd, answers):
    """互動：送一則訊息；每次出現核准選單（Do you want to proceed?）依序回答 answers（y→1 Yes、n→2 No）。回傳 (畫面, 提示次數)"""
    m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
    p = subprocess.Popen(argv, stdin=s, stdout=s, stderr=s, env=env, cwd=cwd, start_new_session=True, preexec_fn=lambda: fcntl.ioctl(0, termios.TIOCSCTTY, 0))
    os.close(s); buf = b""; pos = 0; n = 0; sent = False; t0 = time.time(); quiet = t0
    try:
        while time.time() - t0 < 30 and p.poll() is None and len(buf) < 1 << 20:
            if select.select([m], [], [], 0.2)[0]:
                try: d = os.read(m, 65536)
                except OSError: break
                buf += d; quiet = time.time()
                if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
                continue
            seg = clean(buf[pos:])
            if not sent:
                if re.search(r"[>❯] ", seg) and time.time() - quiet > 1: os.write(m, b"go"); time.sleep(0.4); os.write(m, b"\r"); sent = True; pos = len(buf)
            elif "Do you want to proceed?" in seg and time.time() - quiet > 0.4:
                a = answers[min(n, len(answers) - 1)]; n += 1; pos = len(buf); os.write(m, {"y": b"1", "n": b"2"}[a])   # SA-355 M12：核准選單數字鍵直接作答（1＝Yes、2＝No）；y、n 文字不作用，不送 Enter
            elif "SA153-DONE" in seg: break
    finally:
        try: os.killpg(p.pid, signal.SIGKILL)
        except OSError: pass
        p.wait(); os.close(m)
    return clean(buf), n

def case(tag, settings, steps, args=(), verdict="allow", inter=None, model="sa153-model", hang_stdin=False):
    d = os.path.join(ROOT, tag); home, proj = d + "/home", d + "/proj"; os.makedirs(home + "/.ommd"); os.makedirs(proj)
    git = lambda *a: subprocess.run(["git", "-c", "user.name=qa", "-c", "user.email=qa@example.invalid", *a], cwd=proj, env={"PATH": os.environ["PATH"], "HOME": home}, check=True, capture_output=True, text=True).stdout
    git("init", "-q", "-b", "main"); open(proj + "/a.txt", "w").write("base\n"); git("add", "-A"); git("commit", "-q", "-m", "init"); open(proj + "/a.txt", "w").write("dirty\n")
    sf = home + "/.ommd/settings.json"; open(sf, "w").write(settings if isinstance(settings, str) else json.dumps(settings))
    SCEN[tag] = {"steps": steps, "verdict": verdict}; REQS[tag] = []
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "TERM": "xterm-256color", "NO_COLOR": "1", "GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid",
           "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid", "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_TMPDIR": os.environ["OMMD_TMPDIR"]}
    if model: env["OMMD_MODEL"] = model
    env["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
    r = {"tag": tag, "sf": sf, "prompts": None}; t = time.time()
    if inter is not None: r["out"], r["prompts"] = tty([BIN, *args], env, proj, inter); r["rc"] = None
    else:
        rfd, wfd = os.pipe() if hang_stdin else (None, None)
        with open(d + "/out.txt", "wb") as o:
            try: r["rc"] = subprocess.run([BIN, "--print", *args, "--", "go"], env=env, cwd=proj, stdin=rfd if hang_stdin else subprocess.DEVNULL, stdout=o, stderr=subprocess.STDOUT, timeout=50).returncode
            except subprocess.TimeoutExpired: r["rc"] = "逾時"
        if hang_stdin: os.close(rfd); os.close(wfd)
        r["out"] = open(d + "/out.txt", "rb").read(1 << 20).decode("utf-8", "replace")
    r["sec"] = round(time.time() - t, 1); open(d + "/out.txt", "w").write(r["out"])
    q = [x for x in REQS[tag] if not x["cls"]]; json.dump(REQS[tag], open(d + "/reqs.json", "w"), ensure_ascii=False, indent=1)
    r["trs"] = q[-1]["trs"] if q else []; r["tools"] = q[0]["tools"] if q else []; r["models"] = sorted({x["model"] for x in q}); r["ncls"] = sum(x["cls"] for x in REQS[tag])
    r["cont"] = len(r["trs"]) == len(steps) and "SA153-DONE" in r["out"]; r["ran"] = [os.path.exists(proj + "/m%d" % i) for i in range(1, 4)]
    r["stash"] = bool(git("stash", "list").strip()); r["proj"] = proj
    return r

T = lambda i=1: ["bash", {"command": "touch m%d" % i}]
B = lambda c: ["bash", {"command": c}]
def S(mode=None, **rules):
    p = dict(rules)
    if mode: p["defaultMode"] = mode
    return {"permissions": p}
R = "Bash(touch *)"; AUTO = ("--permission-prompts", "auto")
CASES = {
 "c01a": dict(settings={}, steps=[T()]), "c01b": dict(settings={}, steps=[T()], args=AUTO),
 "c02": dict(settings=S(deny=["Bash(git stash)"]), steps=[B("git stash")], args=AUTO), "c02n": dict(settings=S(deny=["Bash(git stash)"]), steps=[B("git stash")]),
 "c02x": dict(settings={}, steps=[B("git stash")], args=AUTO),
 "c04": dict(settings='{"permissions": {"deny": ["Bash"', steps=[T()]), "c04a": dict(settings='{"permissions": {"deny": ["Bash"', steps=[T()], args=AUTO),
 "c04i": dict(settings='{"permissions": {"deny": ["Bash"', steps=[T(1), T(2)], inter=["y", "n"]),
 "c05": dict(settings={"permissions": {"deny": "not an array"}, "model": "sa153-alt"}, steps=[T()], model=None),
 "c05a": dict(settings={"permissions": {"deny": "not an array"}, "model": "sa153-alt"}, steps=[T()], args=AUTO, model=None),
 "c06d": dict(settings={}, steps=[T(1), ["write", {"path": "m2", "content": "x"}]], args=("--permission-prompts", "deny")),
 "c06u": dict(settings={}, steps=[T()], args=("--permission-prompts", "user"), hang_stdin=True),
 "c07b": dict(settings=S(deny=["Bash"]), steps=[T(), B("ls")], args=AUTO), "c07g": dict(settings=S(deny=["Bash(git *)"]), steps=[B("git status"), B("ls")], args=AUTO),
 "c07s": dict(settings=S(deny=["Bash(git stash)"]), steps=[B("git stash list"), B("git stash")], args=AUTO),
 "c08p": dict(settings=S(ask=[R]), steps=[T()]), "c08i": dict(settings=S(ask=[R], allow=["Bash"]), steps=[T()], inter=["y"]),
 "c09p": dict(settings=S(allow=[R]), steps=[T()]), "c09i": dict(settings=S(allow=[R]), steps=[T()], inter=["n"]),
 "c10": dict(settings={"permissions": {"deny": [R], "allow": ["Bash(SA153-OTHERRULE)"]}, "env": {"SA153_LEAK": "SA153-LEAKVALUE"}}, steps=[T()]),
 # 3 矩陣（deny、ask 同時帶 allow，驗 deny > ask > allow）
 **{"m-%s-%s" % (m, k): dict(settings=S(m, **ru), steps=[T()]) for m in ("default", "acceptEdits", "plan", "auto", "dontAsk", "bypassPermissions")
    for k, ru in (("deny", dict(deny=[R], allow=["Bash"])), ("ask", dict(ask=[R], allow=["Bash"])), ("allow", dict(allow=[R])))},
 "m-acceptEdits-edit": dict(settings=S("acceptEdits"), steps=[["write", {"path": "m1", "content": "x"}]]), "m-acceptEdits-bash": dict(settings=S("acceptEdits"), steps=[B("python3 -c \"open('m1','w')\"")]),
 "m-auto-plain": dict(settings=S("auto"), steps=[T()]), "m-auto-plaindeny": dict(settings=S("auto"), steps=[B("python3 -c \"open('m1','w')\"")], verdict="deny"),
 "m-dontAsk-plain": dict(settings=S("dontAsk"), steps=[T()]), "m-bypassPermissions-plain": dict(settings=S("bypassPermissions"), steps=[T()]), "m-default-plain": dict(settings=S("default"), steps=[T()]),
}
def safe(t):
    try: return case(t, **CASES[t])
    except Exception as e: return {"tag": t, "err": repr(e)}
with cf.ThreadPoolExecutor(4) as ex: X = {r["tag"]: r for r in ex.map(safe, CASES)}
for t, r in X.items():
    if "err" in r: print("FAIL", t, "情境執行錯誤", r["err"]); fail = 1
if fail: sys.exit(1)

one = lambda s, n=230: re.sub(r"\s+", " ", s)[:n]
tr = lambda r, i=0: r["trs"][i] if len(r["trs"]) > i else (None, "（沒有 tool_result）")
def J(i, cond, desc):
    global fail; print("PASS" if cond else "FAIL", i, desc); fail |= not cond
info = lambda i, d: print("INFO", i, d)
denied = lambda r, i=0: tr(r, i)[0] is True and not r["ran"][i]
def D(r, i=0): return "執行=%s is_error=%s rc=%s%s｜%s" % (r["ran"][i], tr(r, i)[0], r["rc"], "" if r["prompts"] is None else " 提示=%d" % r["prompts"], one(tr(r, i)[1]))

r = X["c01a"]; J("1a", denied(r), "AC-01 --print 無旗標：" + D(r)); info("1n", "啟動提示：" + one(next((l for l in r["out"].splitlines() if "non-interactive" in l), "（無）")))
r = X["c01b"]; J("1b", r["ran"][0], "AC-01 --permission-prompts auto：" + D(r))
for t, w in (("c02", "auto"), ("c02n", "無旗標")):
    r = X[t]; J("2" + ("a" if t == "c02" else "b"), not r["stash"] and tr(r)[0] is True and "Bash(git stash)" in tr(r)[1], "AC-02 deny Bash(git stash)（%s）：stash 建立=%s｜%s" % (w, r["stash"], one(tr(r)[1])))
J("2x", X["c02x"]["stash"], "對照：沒有 deny 規則時 git stash 會執行（stash 建立=%s）" % X["c02x"]["stash"])
AC3 = {("default", "deny"), ("default", "ask"), ("default", "allow"), ("acceptEdits", "deny"), ("acceptEdits", "edit"), ("acceptEdits", "bash"), ("auto", "deny"), ("auto", "ask"), ("auto", "plain"),
       ("dontAsk", "deny"), ("dontAsk", "ask"), ("dontAsk", "allow"), ("bypassPermissions", "deny")}
for t, r in X.items():
    if not t.startswith("m-"): continue
    m, k = t[2:].split("-"); want = {"deny": False, "ask": False, "allow": True, "edit": True, "bash": False, "plaindeny": False, "plain": m in ("auto", "bypassPermissions")}[k]
    good = r["ran"][0] if want else denied(r)
    if k == "deny": good = good and "denied by settings" in tr(r)[1]
    d = "AC-03 %s×%s 預期%s：%s 分類器請求=%d" % (m, k, "放行" if want else "拒絕", D(r), r["ncls"])
    J("3 " + m + "×" + k, good, d) if (m, k) in AC3 else info("3 " + m + "×" + k, ("符合矩陣" if good else "與矩陣不同") + "（AC 未列此格）：" + d)
for t in ("c04", "c04a"):
    r = X[t]; w = one(" ".join(l for l in r["out"].splitlines() if r["sf"] in l), 330)
    J("4" + ("a" if t == "c04" else "b"), denied(r) and r["sf"] in r["out"] and re.search(r"EOF|expected|parse|解析|line \d", w) is not None, "AC-04 語法損毀（%s）：%s｜警告：%s" % ("無旗標" if t == "c04" else "auto", D(r), w or "（無）"))
r = X["c04i"]; J("4c", r["prompts"] == 2 and r["ran"][:2] == [True, False], "AC-04 語法損毀，互動連續兩次呼叫：提示 %d 次（答 y、n），執行=%s" % (r["prompts"], r["ran"][:2]))
for t in ("c05", "c05a"):
    r = X[t]; w = one(" ".join(l for l in r["out"].splitlines() if "permissions" in l and "non-interactive" not in l), 330)
    J("5" + ("a" if t == "c05" else "b"), denied(r) and bool(w) and r["models"] == ["sa153-alt"], "AC-05 deny 型別錯誤（%s）：%s｜請求模型=%s（預期 sa153-alt）｜警告：%s" % ("無旗標" if t == "c05" else "auto", D(r), r["models"], w or "（無）"))
r = X["c06d"]; J("6a", denied(r, 0) and denied(r, 1), "AC-06 deny：bash、write 皆拒：%s ‖ %s" % (D(r, 0), D(r, 1)))
J("6b", all("denied automatically" in tr(r, i)[1] for i in (0, 1)), "AC-06 拒絕訊息（字樣依 REQ-043 AC-043-02 為 denied automatically，取代原文的 deny）：%s" % one(tr(r)[1], 210))
r = X["c06u"]; J("6c", denied(r) and r["rc"] != "逾時" and r["sec"] < 20, "AC-06 user、stdin 為不關閉的管線：%.1f 秒結束；%s" % (r["sec"], D(r)))
r = X["c07b"]; J("7a", denied(r, 0) and tr(r, 1)[0] is True, "AC-07 deny Bash：%s ‖ ls：%s（bash 是否提供給模型=%s）" % (D(r), one(tr(r, 1)[1], 120), "bash" in r["tools"]))
r = X["c07g"]; J("7b", tr(r, 0)[0] is True and "Bash(git *)" in tr(r, 0)[1] and tr(r, 1)[0] is False and "a.txt" in tr(r, 1)[1], "AC-07 deny Bash(git *)：git status＝%s ‖ ls＝%s" % (one(tr(r, 0)[1], 120), one(tr(r, 1)[1], 80)))
r = X["c07s"]; J("7c", tr(r, 0)[0] is False and tr(r, 1)[0] is True and not r["stash"], "AC-07 deny Bash(git stash)：stash list is_error=%s ‖ stash＝%s" % (tr(r, 0)[0], one(tr(r, 1)[1], 120)))
r = X["c08p"]; J("8a", denied(r) and r["cont"], "AC-08 ask（--print）：%s；對話繼續=%s" % (D(r), r["cont"]))
r = X["c08i"]; J("8b", r["prompts"] == 1 and r["ran"][0], "AC-08 ask（互動，另有 allow Bash）：" + D(r))
r = X["c09p"]; J("9a", r["ran"][0], "AC-09 allow（--print）：" + D(r))
r = X["c09i"]; J("9b", r["prompts"] == 0 and r["ran"][0], "AC-09 allow（互動）：" + D(r))
r = X["c10"]; leak = [k for k in ("SA153-LEAKVALUE", "SA153_LEAK", "SA153-OTHERRULE", KEY) if k in tr(r)[1] + r["out"]]
J("10", denied(r) and R in tr(r)[1] and "denied by settings" in tr(r)[1] and not leak, "AC-10 訊息：%s｜外洩=%s" % (one(tr(r)[1]), leak or "無"))
h = subprocess.run([BIN, "--help"], stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=60, env={"PATH": os.environ["PATH"], "HOME": ROOT}).stdout
m = re.search(r"-p, --print\n(.*?)\n\s*\n", h, re.S); pe = one(m.group(1), 600) if m else ""; i = h.find("PERMISSIONS (SA-153"); ps = one(h[i:i + 3000], 3000) if i >= 0 else ""
says = lambda s: re.search(r"reject|den(y|ied)|拒", s) is not None
J("11a", says(pe) and "--permission-prompts" in pe, "AC-11 --help 的 --print 條目：" + (pe or "（找不到）")[:420])
J("11b", says(ps) and "--permission-prompts" in ps and "auto" in ps, "AC-11 --help 的 PERMISSIONS 段：" + (ps or "（找不到）")[:700])
rd = open(os.environ["SA153_README"]).read(); L = [l for l in rd.splitlines() if "--permission-prompts" in l]
if L: J("11c", any("--print" in l and says(l) for l in L) and any("auto" in l for l in L), "AC-11 README 權限章節：" + one(" ".join(L)))
else: print("SKIP 11c AC-11 README 沒有權限章節：2026-12-08 依使用者要求移除（commit f6a604d0c），與 AC 原文衝突，待 PM 判定；不計 FAIL")
print("  輸出：" + ROOT); sys.exit(fail)
PY
timeout 280 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"
