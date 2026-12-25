#!/usr/bin/env bash
# 驗收腳本 D-224（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-315-interactive-style.md，AC-315-16；FR-315-06）。
# 用法：bash <本檔> <沙盒> [執行檔，預設 ommd]
# 做法：127.0.0.1 stub（不呼叫真模型）同時服務 ommd 與 Claude Code（CC）；兩者各在獨立 HOME／CLAUDE_CONFIG_DIR 的 tmux 窗格中執行，
#   以 capture-pane 擷取畫面。條件：
#   (1) 100 欄與 40 欄：ommd 回覆的文字與縮排與 CC 並排相同（去掉第一列的 ● 與 ⏺ 差異）；
#   (2) 程式碼續列有縮排，內容沒有遺失（200 位數字，去掉縮排後逐字相同）；
#   (3) /copy 的程式碼（區塊 2）與原文相同（w 2 寫入檔案，逐位元組比對）；
#   (4) 移除 COLORTERM → 工作中列的強調色為 38;5;174（capture-pane -e）。
# CC 不存在時，(1) 列 SKIP（環境限制），不計 FAIL。隔離 HOME：不碰真實 ~/.claude*、~/.moda、~/.ommd。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
CC=$(command -v claude 2>/dev/null || true); [ -n "$CC" ] && echo "參照：$CC（$(timeout 30 "$CC" --version </dev/null 2>&1 | head -1)）" || echo "參照：找不到 claude"
ROOT=$(mktemp -d "$SB/acc-d224-XXXXXX") || exit 2
export D224_ROOT="$ROOT" D224_BIN="$(command -v "$BIN")" D224_CC="${CC:-}"
cat > "$ROOT/drive.py" <<'PY'
import http.server, json, os, re, shutil, subprocess, sys, threading, time

ROOT, BIN, CC = os.environ["D224_ROOT"], os.environ["D224_BIN"], os.environ["D224_CC"]
SOCK = "D224"                      # tmux 私有 socket（本 ID 專用）
FAIL = [0]
CODE = "0123456789" * 20           # 200 字元、無空白的一行程式碼
MD = ("1. 第一層甲\n   1. 第二層乙\n      1. 第三層丙\n2. 第一層丁\n\n- 清單項一\n> 引用文字\n\n"
      "| 欄 |\n|---|\n| x |\n\nwww.example.com 與 a&nbsp;b\n\n*強調字*\n\n```\n" + CODE + "\n```\n\n**粗體字**\n")
DELAY = "5"                        # stub 回應延遲秒數，讓工作中列可擷取

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode(); self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        if "/v1/models" in self.path:
            return self._json(200, {"data": [{"id": "d224-model", "type": "model", "display_name": "d224-model", "created_at": "2026-01-01T00:00:00Z"}], "has_more": False, "first_id": "d224-model", "last_id": "d224-model"})
        self._json(404, {"type": "error", "error": {"type": "not_found_error", "message": "nf"}})
    def do_POST(self):
        n = int(self.headers.get("content-length") or 0); req = json.loads(self.rfile.read(n) or b"{}")
        if "/v1/messages" not in self.path:
            return self._json(404, {"type": "error", "error": {"type": "not_found_error", "message": "nf"}})
        time.sleep(float(DELAY))
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        ev = [("message_start", {"message": {"id": "m", "type": "message", "role": "assistant", "model": req.get("model", "d224-model"), "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
              ("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}}),
              ("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": MD}}),
              ("content_block_stop", {"index": 0}),
              ("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]
        for e, d in ev:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        self.close_connection = True

srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=srv.serve_forever, daemon=True).start()
BASE = "http://127.0.0.1:%d" % srv.server_address[1]

def tmux(*a):
    return subprocess.run(["tmux", "-L", SOCK, *a], capture_output=True, text=True).stdout

def start(name, width, env, argv, cwd):
    tmux("kill-session", "-t", name)
    cmd = "cd %s && exec env -i %s %s" % (cwd, " ".join("%s=%s" % kv for kv in env.items()), " ".join(argv))
    tmux("new-session", "-d", "-s", name, "-x", str(width), "-y", "70", cmd)

def cap(name, esc=False):
    return tmux("capture-pane", "-t", name, "-p", *(["-e"] if esc else []))

def wait_for(name, pred, timeout=60):
    t0 = time.time()
    while time.time() - t0 < timeout:
        s = cap(name)
        if pred(s): return s
        time.sleep(0.5)
    return cap(name)

def region(screen):
    """從回覆第一列到狀態列（✻）或全寬分隔線之前；第一列去掉 ● 或 ⏺。"""
    L = screen.split("\n")
    s = next((i for i, l in enumerate(L) if "第一層甲" in l), None)
    if s is None: return None
    e = next((i for i in range(s, len(L)) if L[i].lstrip().startswith("✻") or re.fullmatch(r"─{20,}", L[i].strip())), len(L))
    out = [x.rstrip() for x in L[s:e]]
    while out and out[-1] == "": out.pop()
    out[0] = re.sub(r"^[●⏺]\s?", "", out[0])
    return out

def code_rows(lines):
    """程式碼區：去掉前導空白後全是數字的列，依序串接。"""
    return "".join(x.strip() for x in lines if re.fullmatch(r"\s*\d+\s*", x))

def J(i, cond, desc):
    print("PASS" if cond else "FAIL", i, desc)
    if not cond: FAIL[0] = 1

def done(s): return re.search(r"· done \d", s) is not None
CCHOME_TPL = None

def cc_start(width, tag):
    d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"
    os.makedirs(proj); os.makedirs(home)
    key = "sk-d224-acc-" + "x" * 20
    json.dump({"hasCompletedOnboarding": True, "numStartups": 5, "theme": "dark",
               "customApiKeyResponses": {"approved": [key[-20:]], "rejected": []},
               "projects": {proj: {"hasTrustDialogAccepted": True, "allowedTools": [], "hasCompletedProjectOnboarding": True}}},
              open(home + "/.claude.json", "w"))
    env = {"PATH": "/usr/bin:/bin:" + os.path.dirname(CC), "HOME": home, "CLAUDE_CONFIG_DIR": home, "TERM": "xterm-256color", "LANG": "C.UTF-8",
           "SHELL": "/bin/bash", "ANTHROPIC_BASE_URL": BASE + "/" + tag, "ANTHROPIC_API_KEY": key, "DISABLE_TELEMETRY": "1",
           "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1"}
    start(tag, width, env, [CC, "--model", "d224-model"], proj)
    wait_for(tag, lambda s: "auto mode on" in s or "bypass permissions" in s, 40)
    time.sleep(8)                      # CC 啟動後要等提示對話框穩定，太早送出的按鍵會被吃掉
    tmux("send-keys", "-t", tag, "go", "Enter")   # 與 CC 單獨實測的送出方式相同（同一次 send-keys）
    s = ""
    for _ in range(4):                 # 偶發吃掉按鍵：輸入列空白＝重送；輸入列仍有 go＝只補 Enter
        s = wait_for(tag, lambda s: "第一層甲" in s, 15)
        if "第一層甲" in s: return wait_for(tag, done, 30)
        line = next((l for l in s.split("\n") if l.startswith("❯")), "❯")
        tmux("send-keys", "-t", tag, *(["go", "Enter"] if line.strip() == "❯" else ["Enter"]))
    return s

def om_start(width, tag, colorterm=False):
    d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"; tmp = d + "/tmp"
    os.makedirs(home + "/.ommd"); os.makedirs(proj); os.makedirs(tmp)
    open(home + "/.ommd/settings.json", "w").write(json.dumps({"permissions": {"defaultMode": "bypassPermissions"}}))
    env = {"PATH": "/usr/bin:/bin:" + os.path.dirname(BIN), "HOME": home, "TERM": "xterm-256color", "LANG": "C.UTF-8", "SHELL": "/bin/bash",
           "OMMD_API_KEY": "sk-d224-acc", "OMMD_BASE_URL": BASE + "/" + tag, "OMMD_MODEL": "d224-model", "OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": tmp}
    if colorterm: env["COLORTERM"] = "truecolor"
    start(tag, width, env, [BIN], proj)
    wait_for(tag, lambda s: "bypass permissions" in s, 40)
    time.sleep(2)
    tmux("send-keys", "-t", tag, "go", "Enter")
    return proj

import signal
signal.signal(signal.SIGTERM, lambda *a: sys.exit(124))   # 逾時 TERM 時仍執行 finally，清除 tmux 與 stub
tmux("kill-server")                                       # 本 ID 的私有 socket，先清上次殘留
try:
    # (1)(2) 100 欄與 40 欄：ommd 與 CC 並排
    for w in (100, 40):
        proj = om_start(w, "om%d" % w)
        s_om = wait_for("om%d" % w, done, 60)
        ro = region(s_om)
        if CC:
            s_cc = cc_start(w, "cc%d" % w)
            rc = region(s_cc)
        else:
            rc = None
        if rc is None or ro is None:
            if rc is None and CC:
                J("16-1-%d" % w, False, "CC 畫面找不到回覆（%d 欄）；畫面末 12 列：%s" % (w, " | ".join(x.rstrip() for x in cap("cc%d" % w).split("\n") if x.strip())[-900:]))
            elif ro is None: J("16-1-%d" % w, False, "ommd 畫面找不到回覆（%d 欄）" % w)
            else: print("SKIP 16-1-%d 找不到 claude 執行檔，與 CC 並排無法進行（環境限制）" % w)
        else:
            J("16-1-%d" % w, ro == rc, "AC-315-16 %d 欄：ommd 文字與縮排與 CC 相同（%d 列 vs %d 列）%s" % (
                w, len(ro), len(rc), "" if ro == rc else "；首個差異：" + repr(next(((a, b) for a, b in zip(ro, rc) if a != b), (ro[-1:], rc[-1:])))[:200]))
        code_ok = code_rows(ro or []) == CODE
        J("16-2-%d" % w, code_ok, "AC-315-16 %d 欄：程式碼續列有縮排，去掉縮排後與 200 字元原文逐字相同（串接長度 %d）" % (w, len(code_rows(ro or []))))
        if w == 40:
            # (3) /copy：區塊 2（程式碼）與整則回應寫入檔案，與原文比對
            tmux("send-keys", "-t", "om40", "/copy", "Enter")
            wait_for("om40", lambda s: "輸入編號後" in s, 20)
            tmux("send-keys", "-t", "om40", "w 2 code.txt", "Enter")
            cf = os.path.join(proj, "code.txt")
            t0 = time.time()
            while time.time() - t0 < 20 and not (os.path.exists(cf) and os.path.getsize(cf) > 0): time.sleep(0.3)
            got = open(cf, encoding="utf-8").read().rstrip("\n") if os.path.exists(cf) else None
            J("16-3", got == CODE, "AC-315-16 /copy 區塊 2（程式碼）與原文相同：%s" % ("相同" if got == CODE else "不同或未寫入（%r）" % (got[:60] if got else got)))
            tmux("send-keys", "-t", "om40", "/copy", "Enter")
            wait_for("om40", lambda s: "輸入編號後" in s, 20)
            tmux("send-keys", "-t", "om40", "w 3 full.md", "Enter")
            ff = os.path.join(proj, "full.md")
            t0 = time.time()
            while time.time() - t0 < 20 and not (os.path.exists(ff) and os.path.getsize(ff) > 0): time.sleep(0.3)
            J("16-3b", os.path.exists(ff) and open(ff, encoding="utf-8").read() == MD, "補充：/copy 整則回應與原文逐位元組相同")
        tmux("kill-session", "-t", "om%d" % w)

    # (4) 移除 COLORTERM：工作中列的強調色為 38;5;174
    proj = om_start(100, "omc")
    s = wait_for("omc", lambda s: "esc to interrupt" in s, 30)
    se = cap("omc", esc=True)
    line = next((l for l in se.split("\n") if "38;5;174" in l), "")
    J("16-4", "38;5;174" in se, "AC-315-16 移除 COLORTERM：工作中列強調色為 38;5;174；擷取列：%r" % re.sub(r"\x1b\[[0-9;]*m", "", line)[:80])
    tmux("kill-session", "-t", "omc")
finally:
    tmux("kill-server")
    srv.shutdown()
print("  沙盒暫存：" + ROOT)
sys.exit(FAIL[0])
PY
timeout 280 python3 -I "$ROOT/drive.py"
exit $?
