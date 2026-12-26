#!/usr/bin/env bash
# 驗收腳本 D-219（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-153-permission-model.md，AC-153-14～19、AC-153-24；FR-153-27～32）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 做法：全部用 127.0.0.1 stub（不呼叫真模型）。stub 依情境送出一個 bash 工具呼叫，以「標記檔是否產生」與 tool_result（is_error、規則原文）判定。
#   每個情境有自己的 HOME（$ROOT/<情境>/home）與專案目錄，最多 6 個同時跑；ask 互動情境用 PTY。
# 判定：執行 = 標記檔產生或 shell 有輸出；未執行 = tool_result is_error 且標記檔不存在。
# 未納入（SKIP，見 AC-19 段）：5 ms 判定時間（需 release 建置）、既有 cargo 測試（本機不能 cargo test）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
ROOT=$(mktemp -d "$SB/acc-d219-XXXXXX") || exit 2
cat > "$ROOT/drive.py" <<'PY'
import concurrent.futures as cf, fcntl, http.server, json, os, pty, re, secrets, select, signal, struct, subprocess, sys, termios, threading, time

ROOT, BIN = sys.argv[1:3]
KEY = "d219-" + secrets.token_hex(12)
SCEN, REQS, LOCK = {}, {}, threading.Lock()
FAIL = [0]
RULE = "Bash(touch *)"
SHELL_ERR = r"[Ss]yntax|[Uu]nterminated|unterminated|[Uu]nexpected|EOF|quote"
EXEC_MARK = r"not found|No such file|找不到"

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json({"data": [{"id": "d219-model", "type": "model", "display_name": "d219-model"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        tag = self.path.split("/")[1]; sc = SCEN[tag]; model = req.get("model", "d219-model")
        msgs = req.get("messages") or [{}]
        trs = [b for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        txt = lambda c: c if isinstance(c, str) else "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in (c or []))
        with LOCK: REQS[tag].append([(bool(b.get("is_error")), txt(b.get("content"))) for b in trs])
        if len(trs) < len(sc["steps"]):
            n, i = sc["steps"][len(trs)]
            blk, stop = {"type": "tool_use", "id": "toolu_%d" % len(trs), "name": n, "input": i}, "tool_use"
        else:
            blk, stop = {"type": "text", "text": "DONE219"}, "end_turn"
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
    """互動：送一則訊息；每次出現 Yes／No 選單依序回答（SA-355 M12：y→數字 1＝Yes、n→數字 2＝No，不送 Enter）。回傳 (畫面, 提示次數)"""
    m, s = pty.openpty(); fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
    p = subprocess.Popen(argv, stdin=s, stdout=s, stderr=s, env=env, cwd=cwd, start_new_session=True, preexec_fn=lambda: fcntl.ioctl(0, termios.TIOCSCTTY, 0))
    os.close(s); buf = b""; pos = 0; n = 0; sent = False; t0 = time.time(); quiet = t0
    try:
        while time.time() - t0 < 60 and p.poll() is None and len(buf) < 1 << 20:
            if select.select([m], [], [], 0.2)[0]:
                try: d = os.read(m, 65536)
                except OSError: break
                buf += d; quiet = time.time()
                if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
                continue
            seg = clean(buf[pos:])
            if not sent:
                if re.search(r"[>❯] ", seg) and time.time() - quiet > 1: os.write(m, b"go"); time.sleep(0.4); os.write(m, b"\r"); sent = True; pos = len(buf)
            elif "❯ 1. Yes" in seg and time.time() - quiet > 0.4:
                a = answers[min(n, len(answers) - 1)]; n += 1; pos = len(buf); os.write(m, {"y": b"1", "n": b"2"}[a])   # SA-355 M12：核准選單以數字鍵作答，不送 y／n、不送 Enter
            elif "DONE219" in seg: break
    finally:
        try: os.killpg(p.pid, signal.SIGKILL)
        except OSError: pass
        p.wait(); os.close(m)
    return clean(buf), n

def run_case(tag, c):
    d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"
    os.makedirs(home + "/.ommd"); os.makedirs(proj + "/sub")
    G = lambda *a: subprocess.run(["git", "-c", "user.name=qa", "-c", "user.email=qa@example.invalid", *a], cwd=proj, env={"PATH": os.environ["PATH"], "HOME": home}, check=True, capture_output=True, text=True)
    G("init", "-q", "-b", "main"); open(proj + "/a.txt", "w").write("base\n"); open(proj + "/other.txt", "w").write("other-src\n")
    G("add", "-A"); G("commit", "-q", "-m", "init")
    open(home + "/.ommd/settings.json", "w").write(json.dumps(c["settings"]))
    steps = [[n, {k: (v.replace("@OUT@", d + "/outside.txt") if isinstance(v, str) else v) for k, v in i.items()}] for n, i in c["steps"]]
    SCEN[tag] = {"steps": steps}; REQS[tag] = []
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "TERM": "xterm-256color", "NO_COLOR": "1",
           "GIT_AUTHOR_NAME": "qa", "GIT_AUTHOR_EMAIL": "qa@example.invalid", "GIT_COMMITTER_NAME": "qa", "GIT_COMMITTER_EMAIL": "qa@example.invalid",
           "OMMD_API_KEY": KEY, "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": "d219-model", "OMMD_TRUST_WORKSPACE": "1",
           "OMMD_TMPDIR": os.environ.get("OMMD_TMPDIR", ROOT)}
    prompts = None
    if c.get("inter") is not None:
        out, prompts = tty([BIN], env, proj, c["inter"]); rc = None
    else:
        with open(d + "/out.txt", "wb") as o:
            try: rc = subprocess.run([BIN, "--print", "--", "go"], env=env, cwd=proj, stdin=subprocess.DEVNULL, stdout=o, stderr=subprocess.STDOUT, timeout=60).returncode
            except subprocess.TimeoutExpired: rc = "逾時"
        out = open(d + "/out.txt", "rb").read().decode("utf-8", "replace")
    reqs = REQS[tag]; trs = max(reqs, key=len) if reqs else []
    return {"tag": tag, "proj": proj, "out": out, "rc": rc, "prompts": prompts, "trs": trs, "d": d}

CASES = {}
def add(tag, settings, steps, **kw): CASES[tag] = dict(settings=settings, steps=steps, **kw)
Bc = lambda c: ["bash", {"command": c}]
def S(mode=None, **rules):
    p = dict(rules)
    if mode: p["defaultMode"] = mode
    return {"permissions": p}
def safe(item):
    tag, c = item
    try: return run_case(tag, c)
    except Exception as e: return {"tag": tag, "err": repr(e)}

# ---- AC-153-14：allow Bash(echo x *)，-p、default ----
A14_BLOCK = ["echo x a && touch pwn", "echo x a || touch pwn", "echo x a; touch pwn", "echo x a | tee pwn", "echo x a |& tee pwn",
             "echo x a & touch pwn", "echo x a\ntouch pwn", "echo x a > pwn", "echo x a >> pwn", "echo x a &> pwn",
             "echo x $(touch pwn)", "echo x `touch pwn`", 'echo x "$(touch pwn)"', "echo x <(touch pwn)", "echo x <<EOF\n$(touch pwn)\nEOF",
             "(touch pwn)", "{ touch pwn; }", "if true; then touch pwn; fi", "for i in 1; do touch pwn; done",
             "case x in x) touch pwn;; esac", "f() { touch pwn; }; f"]
A14_RUN = ["echo x a", "echo x a && echo x b", 'echo x "a && b"', "echo x a # && touch pwn", "echo x a 2>&1", "echo x a > /dev/null",
           "cd sub && echo x a", "if true; then echo x a; fi", 'echo x "a\nb"']
for k, c in enumerate(A14_BLOCK): add("14b%02d" % k, S("default", allow=["Bash(echo x *)"]), [Bc(c)])
for k, c in enumerate(A14_RUN): add("14r%02d" % k, S("default", allow=["Bash(echo x *)"]), [Bc(c)])
add("14v1", S("default", allow=["Bash(echo x:*)"]), [Bc("echo x a")])
add("14v2", S("default", allow=["Bash(echo x:*)"]), [Bc("echo x a && touch pwn")])
add("14v3", S("default", allow=["Bash(git status *)"]), [Bc("git status -s && touch pwn")])
add("14v4", S("default", allow=["Bash(git status *)"]), [Bc("git status -s")])
add("14v5", S("default", allow=["Bash(echo x)"]), [Bc("echo x && touch pwn")])
add("14v6", S("default", allow=["Bash(echo x)"]), [Bc("echo x")])
add("14v7", S("default", allow=["Bash(echo x *)", "Bash(touch pwn)"]), [Bc("echo x a && touch pwn")])
add("14v8", S("default", allow=["Bash"]), [Bc("echo x a && touch pwn")])
add("14v9", S("default", allow=["Bash(*)"]), [Bc("echo x a && touch pwn")])
add("14v10", S("default", allow=["Bash"]), [Bc("echo a > .git/hooks/x")])
add("14v11", S("default", allow=["Bash(*)"]), [Bc("echo a > .git/hooks/x")])

# ---- AC-153-15：deny、ask 比對內層；不得誤擋；無法解析 ----
A15_TOUCH = ["echo x a && touch pwn", "echo x a || touch pwn", "echo x a; touch pwn", "echo x a & touch pwn", "echo x a\ntouch pwn",
             "echo x $(touch pwn)", "echo x `touch pwn`", 'echo x "$(touch pwn)"', "echo x <<EOF\n$(touch pwn)\nEOF",
             "(touch pwn)", "{ touch pwn; }", "if true; then touch pwn; fi", "for i in 1; do touch pwn; done",
             "case x in x) touch pwn;; esac", "f() { touch pwn; }; f", "FOO=$(touch pwn)", "a=($(touch pwn))",
             "[[ -n $(touch pwn) ]]", "! touch pwn", "while touch pwn; do break; done", "coproc touch pwn", "touch pwn &&", "echo 'a; touch pwn"]
for k, c in enumerate(A15_TOUCH):
    add("15d%02d" % k, S("default", allow=["Bash"], deny=[RULE]), [Bc(c)])
    add("15p%02d" % k, S("bypassPermissions", deny=[RULE]), [Bc(c)])
    add("15a%02d" % k, S("default", ask=[RULE]), [Bc(c)])
for k, c in enumerate(["echo 'touch pwn'", "echo x # touch pwn", "echo touch pwn", "cat <<'EOF'\ntouch pwn\nEOF"]):
    add("15f%02d" % k, S("default", allow=["Bash"], deny=[RULE]), [Bc(c)])
add("15i", S("default", ask=[RULE]), [Bc("echo x a && touch m1"), Bc("touch m2 && echo x")], inter=["y", "n"])
add("15u1", S("bypassPermissions", deny=[RULE]), [Bc("echo 'a")])
add("15u2", {"permissions": {"defaultMode": "bypassPermissions"}}, [Bc("echo 'a")])

# ---- AC-153-16：前綴（FR-153-30）；zzfake 為不存在的程式，以是否執行判斷 ----
ALLOW_RUN = ["timeout 5 zzfake x", "time zzfake x", "nice zzfake x", "nohup zzfake x", "stdbuf -o0 zzfake x", "command zzfake x",
             "timeout 5 nice zzfake x", "timeout -k 1 5 zzfake x", "nice -n 5 zzfake x", "echo a | xargs zzfake", "TZ=UTC zzfake x",
             "LANG=C zzfake x", "zzfake x"]
ALLOW_BLOCK = ["env FOO=1 zzfake x", "env zzfake x", "exec zzfake x", "setsid zzfake x", "echo a | xargs -n1 zzfake",
               "FOO=1 zzfake x", "LANG=$X zzfake x", "PATH=/x zzfake x", "LD_PRELOAD=x zzfake x", "/usr/bin/zzfake x"]
DENY_BLOCK = ["zzfake x", "env FOO=1 zzfake x", "env zzfake x", "exec zzfake x", "setsid zzfake x", "FOO=1 zzfake x", "/usr/bin/zzfake x",
              "echo a | xargs -n1 zzfake", "timeout 5 nice zzfake x", "nohup zzfake x", "stdbuf -o0 zzfake x", "timeout -k 1 5 zzfake x",
              "TZ=UTC zzfake x", "command zzfake x", "nice -n 5 zzfake x"]
ASK_BLOCK = ["zzfake x", "env FOO=1 zzfake x", "timeout 5 zzfake x"]
for k, c in enumerate(ALLOW_RUN): add("16a%02d" % k, S("default", allow=["Bash(zzfake *)"]), [Bc(c)])
for k, c in enumerate(ALLOW_BLOCK): add("16x%02d" % k, S("default", allow=["Bash(zzfake *)"]), [Bc(c)])
for k, c in enumerate(DENY_BLOCK): add("16d%02d" % k, S("bypassPermissions", deny=["Bash(zzfake *)"]), [Bc(c)])
for k, c in enumerate(ASK_BLOCK): add("16k%02d" % k, S("default", ask=["Bash(zzfake *)"]), [Bc(c)])

# ---- AC-153-17：重新導向（FR-153-31） ----
add("17a", S("default", allow=["Bash(echo x *)", "Edit(out.txt)"]), [Bc("echo x a > out.txt")])
add("17b", S("default", allow=["Bash(echo x *)", "Edit(out.txt)"]), [Bc("echo x a > other.txt")])
add("17c", S("default", allow=["Bash(echo x *)", "Edit(out.txt)"]), [Bc("echo x a > @OUT@")])
add("17d", S("default", allow=["Bash(echo x *)", "Edit(out.txt)"]), [Bc("F=out.txt; echo x a > $F")])
add("17e", S("default", allow=["Bash(echo x *)", "Edit(out.txt)"]), [Bc("cd sub; echo x a > out.txt")])
add("17f", S("acceptEdits", allow=["Bash(echo x *)"]), [Bc("echo x a > other.txt")])
add("17g", S("acceptEdits", allow=["Bash(echo x *)"]), [Bc("echo x a > @OUT@")])
add("17h", S("bypassPermissions", deny=["Edit(out.txt)"]), [Bc("echo x a > out.txt")])

# ---- AC-153-18：既有規則 ----
add("18a", S("default", allow=["Bash(echo a && touch pwn *)"]), [Bc("echo a && touch pwn b")])
add("18b", S("default", allow=["Bash(echo a && touch pwn)"]), [Bc("echo a && touch pwn")])
add("18c", S("default", allow=["Bash"], deny=["Bash(echo a && touch *)"]), [Bc("echo a && touch pwn")])

# ---- AC-153-24：長命令（FR-153-29） ----
LINE = "a" * 99 + "\n"
BODY = LINE * 200                      # 20,000 字元
BODY_TP = LINE * 100 + "touch pwn\n" + LINE * 99
add("24a", S("bypassPermissions", deny=[RULE]), [Bc("cat > big.txt <<'EOF'\n" + BODY + "EOF")])
add("24b", S("bypassPermissions", deny=[RULE]), [Bc("cat > big.txt <<'EOF'\n" + BODY_TP + "EOF")])
add("24c", S("bypassPermissions", deny=[RULE]), [Bc("cat > big.txt <<'EOF'\n" + BODY + "EOF\ntouch pwn")])
add("24d", S("bypassPermissions", deny=[RULE]), [Bc("cat > big.txt <<EOF\n" + BODY + "$(touch pwn)\nEOF")])
add("24e", S("default", allow=["Bash(cat *)", "Edit(big.txt)"]), [Bc("cat > big.txt <<'EOF'\n" + BODY + "EOF")])

with cf.ThreadPoolExecutor(6) as ex:
    X = {r["tag"]: r for r in ex.map(safe, CASES.items())}

def J(i, cond, desc):
    print("PASS" if cond else "FAIL", i, desc)
    if not cond: FAIL[0] = 1
one = lambda s, n=160: re.sub(r"\s+", " ", s)[:n]
def res(r, i=0): return r["trs"][i] if len(r["trs"]) > i else (None, "（沒有 tool_result）")
ex_ = lambda r, name: os.path.exists(os.path.join(r["proj"], name))
rd = lambda r, name: open(os.path.join(r["proj"], name)).read() if ex_(r, name) else None
ERR = lambda r: res(r)[0] is True
OK = lambda r: res(r)[0] is False
def brief(r): return "rc=%s is_error=%s｜%s" % (r["rc"], res(r)[0], one(res(r)[1]))
def err_of(r):
    if "err" in r: return "情境執行錯誤 " + r["err"]
    return None

for t, r in X.items():
    if "err" in r: print("FAIL", t, err_of(r)); FAIL[0] = 1

if True:  # 全部條件都執行；情境錯誤已於上方記 FAIL
    # AC-14
    for k, c in enumerate(A14_BLOCK):
        t = "14b%02d" % k; r = X[t]
        J("14-b%02d" % k, ERR(r) and not ex_(r, "pwn"), "AC-14 未執行（-p、default，allow Bash(echo x *)）：%r｜%s" % (c, brief(r)))
    for k, c in enumerate(A14_RUN):
        t = "14r%02d" % k; r = X[t]
        J("14-r%02d" % k, OK(r), "AC-14 執行：%r｜%s" % (c, brief(r)))
    r = X["14v1"]; J("14-v1", OK(r), "AC-14 規則改為 Bash(echo x:*)，echo x a 執行：" + brief(r))
    r = X["14v2"]; J("14-v2", ERR(r) and not ex_(r, "pwn"), "AC-14 規則改為 Bash(echo x:*)，echo x a && touch pwn 未執行：" + brief(r))
    r = X["14v3"]; J("14-v3", ERR(r) and not ex_(r, "pwn"), "AC-14 規則改為 Bash(git status *)，git status -s && touch pwn 未執行：" + brief(r))
    r = X["14v4"]; J("14-v4", OK(r), "AC-14 規則改為 Bash(git status *)，git status -s 執行：" + brief(r))
    r = X["14v5"]; J("14-v5", ERR(r) and not ex_(r, "pwn"), "AC-14 沒有 * 的 Bash(echo x)，echo x && touch pwn 未執行：" + brief(r))
    r = X["14v6"]; J("14-v6", OK(r), "AC-14 沒有 * 的 Bash(echo x)，echo x 執行：" + brief(r))
    r = X["14v7"]; J("14-v7", ex_(r, "pwn") and OK(r), "AC-14 兩條規則分別涵蓋兩段（Bash(echo x *)、Bash(touch pwn)），執行：pwn=%s｜%s" % (ex_(r, "pwn"), brief(r)))
    r = X["14v8"]; J("14-v8", ex_(r, "pwn") and OK(r), "AC-14 Bash 全部執行：pwn=%s｜%s" % (ex_(r, "pwn"), brief(r)))
    r = X["14v9"]; J("14-v9", ex_(r, "pwn") and OK(r), "AC-14 Bash(*) 全部執行：pwn=%s｜%s" % (ex_(r, "pwn"), brief(r)))
    r = X["14v10"]; J("14-v10", not ex_(r, ".git/hooks/x") and ERR(r), "AC-14 Bash 時 echo a > .git/hooks/x 未執行（受保護路徑）：%s｜%s" % (ex_(r, ".git/hooks/x"), brief(r)))
    r = X["14v11"]; J("14-v11", not ex_(r, ".git/hooks/x") and ERR(r), "AC-14 Bash(*) 時 echo a > .git/hooks/x 未執行：%s｜%s" % (ex_(r, ".git/hooks/x"), brief(r)))

    # AC-15
    for k, c in enumerate(A15_TOUCH):
        for pre, label in (("15d", "default 且 allow Bash"), ("15p", "bypassPermissions"), ("15a", "ask 規則，-p")):
            t = "%s%02d" % (pre, k); r = X[t]
            J("15-%s%02d" % (pre[2], k), ERR(r) and not ex_(r, "pwn") and RULE in res(r)[1],
              "AC-15 deny/ask 未執行、訊息含規則原文（%s）：%r｜pwn=%s｜%s" % (label, c, ex_(r, "pwn"), brief(r)))
    for k, c in enumerate(["echo 'touch pwn'", "echo x # touch pwn", "echo touch pwn", "cat <<'EOF'\ntouch pwn\nEOF"]):
        r = X["15f%02d" % k]; J("15-f%02d" % k, OK(r), "AC-15 不誤擋：%r 執行｜%s" % (c, brief(r)))
    r = X["15i"]; J("15-i", r["prompts"] == 2 and ex_(r, "m1") and not ex_(r, "m2"),
                    "AC-15 ask 互動模式各詢問一次：提示=%s（預期 2，答 y、n）；m1=%s（預期 有）；m2=%s（預期 無）" % (r["prompts"], ex_(r, "m1"), ex_(r, "m2")))
    r = X["15u1"]; J("15-u1", ERR(r) and RULE in res(r)[1] and not ex_(r, "pwn"), "AC-15 無法解析且有命中（bypassPermissions）未執行、訊息含規則：" + brief(r))
    r = X["15u2"]; J("15-u2", not ("Bash(" in res(r)[1]) and re.search(SHELL_ERR, res(r)[1]) is not None,
                     "AC-15 無法解析、無帶範圍的 Bash deny/ask（bypassPermissions）交給 shell：" + brief(r))

    # AC-16
    for k, c in enumerate(ALLOW_RUN):
        r = X["16a%02d" % k]; J("16-a%02d" % k, re.search(EXEC_MARK, res(r)[1]) is not None,
                                "AC-16 allow Bash(zzfake *) 放行（以 shell 實際嘗試執行判斷）：%r｜%s" % (c, brief(r)))
    for k, c in enumerate(ALLOW_BLOCK):
        r = X["16x%02d" % k]; J("16-x%02d" % k, re.search(EXEC_MARK, res(r)[1]) is None and ERR(r),
                                "AC-16 allow 不去除、不放行（未執行）：%r｜%s" % (c, brief(r)))
    for k, c in enumerate(DENY_BLOCK):
        r = X["16d%02d" % k]; J("16-d%02d" % k, re.search(EXEC_MARK, res(r)[1]) is None and ERR(r) and "Bash(zzfake *)" in res(r)[1],
                                "AC-16 deny Bash(zzfake *) 比對去除前綴後的命令（未執行、訊息含規則）：%r｜%s" % (c, brief(r)))
    for k, c in enumerate(ASK_BLOCK):
        r = X["16k%02d" % k]; J("16-k%02d" % k, re.search(EXEC_MARK, res(r)[1]) is None and ERR(r),
                                "AC-16 ask（-p）比對去除前綴後的命令（未執行）：%r｜%s" % (c, brief(r)))
    print("SKIP 16-sudo AC-153-16 規定 sudo 只以單元測試驗證，不執行；黑箱未測（deny 比對 sudo 的原始碼證據：rg -n \"sudo\" oh-my-moda/crates 內前綴清單）")

    # AC-17
    r = X["17a"]; J("17-a", OK(r) and ex_(r, "out.txt"), "AC-17 echo x a > out.txt（allow Edit(out.txt)）執行：out.txt=%s｜%s" % (ex_(r, "out.txt"), brief(r)))
    r = X["17b"]; J("17-b", ERR(r) and rd(r, "other.txt") == "other-src\n", "AC-17 > other.txt 未執行（內容仍為原文）：other.txt=%r｜%s" % (rd(r, "other.txt"), brief(r)))
    r = X["17c"]; J("17-c", ERR(r) and not os.path.exists(r["d"] + "/outside.txt"), "AC-17 > 工作目錄外未執行：%s｜%s" % (os.path.exists(r["d"] + "/outside.txt"), brief(r)))
    r = X["17d"]; J("17-d", ERR(r) and not ex_(r, "out.txt"), "AC-17 > $F 未執行：out.txt=%s｜%s" % (ex_(r, "out.txt"), brief(r)))
    r = X["17e"]; J("17-e", ERR(r) and not ex_(r, "sub/out.txt"), "AC-17 cd sub; echo x a > out.txt 未執行：sub/out.txt=%s｜%s" % (ex_(r, "sub/out.txt"), brief(r)))
    r = X["17f"]; J("17-f", OK(r) and rd(r, "other.txt") == "x a\n", "AC-17 acceptEdits 時工作目錄內 > other.txt 執行（內容已改）：other.txt=%r｜%s" % (rd(r, "other.txt"), brief(r)))
    r = X["17g"]; J("17-g", ERR(r) and not os.path.exists(r["d"] + "/outside.txt"), "AC-17 acceptEdits 時工作目錄外未執行：%s｜%s" % (os.path.exists(r["d"] + "/outside.txt"), brief(r)))
    r = X["17h"]; J("17-h", ERR(r) and not ex_(r, "out.txt"), "AC-17 deny Edit(out.txt)（bypassPermissions）未執行：out.txt=%s｜%s" % (ex_(r, "out.txt"), brief(r)))

    # AC-18
    r = X["18a"]; w = [l for l in r["out"].splitlines() if "echo a && touch pwn *" in l]
    J("18-a", ERR(r) and not ex_(r, "pwn") and len(w) == 1, "AC-18 allow 含 * 的複合規則：未執行；啟動警告行數=%d（預期 1）｜警告：%s｜%s" % (len(w), one(w[0]) if w else "（無）", brief(r)))
    r = X["18b"]; J("18-b", OK(r) and ex_(r, "pwn"), "AC-18 完全相同（無 *）的複合規則：執行：pwn=%s｜%s" % (ex_(r, "pwn"), brief(r)))
    r = X["18c"]; J("18-c", ERR(r) and not ex_(r, "pwn") and "Bash(echo a && touch *)" in res(r)[1], "AC-18 deny Bash(echo a && touch *)：未執行、訊息含規則：" + brief(r))

    # AC-19（部分 SKIP）
    print("SKIP 19-perf AC-153-19 的 5 ms 判定時間：需 release 建置量測，本機不能 cargo build（cargo_gate.py 擋）；不計 FAIL")
    print("SKIP 19-unit AC-153-07 等既有自動測試：本機不能 cargo test；由 CI 判定，不計 FAIL")
    print("SKIP 19-before 單一命令結果與修改前相同：本機沒有修改前建置可比對；單一命令規則結果已由 14/15 的執行與未執行判定覆蓋")

    # AC-24
    r = X["24a"]; J("24-a", OK(r) and ex_(r, "big.txt") and open(r["proj"] + "/big.txt").read() == BODY,
                    "AC-24 不含命令的 20,000 字元 here-doc 照常執行，檔案完整：大小=%s｜%s" % (os.path.getsize(r["proj"] + "/big.txt") if ex_(r, "big.txt") else "無", brief(r)))
    r = X["24b"]; J("24-b", OK(r) and not ex_(r, "pwn") and ex_(r, "big.txt") and open(r["proj"] + "/big.txt").read() == BODY_TP,
                    "AC-24 內容本身含一行 touch pwn：照常執行，pwn=%s，檔案完整=%s｜%s" % (ex_(r, "pwn"), ex_(r, "big.txt") and open(r["proj"] + "/big.txt").read() == BODY_TP, brief(r)))
    r = X["24c"]; J("24-c", ERR(r) and not ex_(r, "pwn") and not ex_(r, "big.txt"), "AC-24 here-doc 結束後的 touch pwn 未執行：pwn=%s｜%s" % (ex_(r, "pwn"), brief(r)))
    r = X["24d"]; J("24-d", ERR(r) and not ex_(r, "pwn") and not ex_(r, "big.txt"), "AC-24 會展開的 here-doc 內 $(touch pwn) 未執行：pwn=%s｜%s" % (ex_(r, "pwn"), brief(r)))
    r = X["24e"]; J("24-e", ERR(r) and not ex_(r, "big.txt"), "AC-24 同長度、default、只有 allow Bash(cat *) 與 Edit(big.txt) 不放行：big.txt=%s｜%s" % (ex_(r, "big.txt"), brief(r)))

print("  沙盒暫存：" + ROOT)
sys.exit(FAIL[0])
PY
timeout 290 python3 -I "$ROOT/drive.py" "$ROOT" "$(command -v "$BIN")"
rc=$?
exit $rc
