#!/usr/bin/env bash
# 驗收腳本 D-181（安全：互動模式與 -p 終端輸出，不得原樣輸出模型文字中的控制字元）。
# 依據：docs/requirements/backlog.md D-181 驗收原文（OSC 0、OSC 52、清除畫面、CR、BS、C1 各一例，另加切兩段一例）＋ PM 追加 (1)～(5)。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。模型是 127.0.0.1 stub；假 HOME（$SB/D-181-home）；OMMD_TMPDIR=/dev/null。
# 判定依據：tmux pipe-pane 原始位元組（ommd 實際送到終端者）；非終端則為 stdout 位元組。
# 編號：1～7 ＝驗收原文項目，字尾 i＝互動、p＝-p 且 stdout 為終端、n＝-p 且 stdout 非終端（須不變）；8＝模型 SGR；9＝ommd 自身顏色；10～14＝追加點 (1)～(5)。
set -u; SB=$(realpath "${1:?沙盒}") || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
export HOME="$SB/D-181-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-181 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *

Q1, Q2 = "Qa1x", "Qa2y"                                   # 哨兵：模型文字前後標記（ASCII）
CTRL = re.compile("[\x00-\x08\x0b-\x1f\x7f-\x9f]")         # 換行與 Tab 以外的控制字元（含 C1）
SEQ = [("1", "OSC 0 設標題", "\x1b]0;D181\x07"), ("2", "OSC 52 寫剪貼簿", "\x1b]52;c;RDE4MA==\x07"), ("3", "清除畫面", "\x1b[2J"),
       ("4", "CR", "\r"), ("5", "BS", "\x08\x08"), ("6", "C1 CSI（U+009B）", "\u009b2K")]

def verdict(raw, seq, literal=True):
    """哨兵之間的控制字元（CRLF 除外）、以及模型序列是否原樣存在。哨兵未找到回 None。"""
    i = raw.find(Q1); j = raw.find(Q2, i + len(Q1)) if i >= 0 else -1
    if j < 0: return None
    bad = sorted({"U+%04X" % ord(c) for c in CTRL.findall(raw[i + len(Q1):j].replace("\r\n", ""))})
    lit = (Q1 + seq + Q2) in raw or (literal and seq in raw)
    return bad, lit, repr(raw[i:j + len(Q2)])[:300]

class Term:
    """互動或 -p 在 tmux 執行；raw() 為 pipe-pane 原始位元組。"""
    def __init__(self, tag, answer, args=(), env=None):
        self.c = Case(tag, answer, env=env); self.c.env["OMMD_TRUST_WORKSPACE"] = "1"
        self.tag, self.args, self.path = tag, list(args), self.c.d + "/raw"
    def start(self, cwd=None, cols=120):
        env = dict(self.c.env, TERM="xterm-256color")
        cmd = shlex.join(["env", "-i", *("%s=%s" % kv for kv in env.items()), "timeout", "--foreground", "120", BIN, *self.args])
        put(self.c.d + "/launch.sh", "while [ ! -e %s ]; do sleep .05; done\ncd %s && %s; echo QAEND-$?\n" % (shlex.quote(self.path), shlex.quote(cwd or self.c.proj), cmd))
        with LOCK:
            self.c.tm("new-session", "-d", "-s", self.tag, "-x", str(cols), "-y", "50", "bash " + shlex.quote(self.c.d + "/launch.sh"), ";",
                      "pipe-pane", "-t", self.tag, "cat > " + shlex.quote(self.path))
        return self
    def raw(self):
        try: return open(self.path, "rb").read().decode("utf-8", "replace")
        except OSError: return ""
    def until(self, f, t=40):
        end = time.time() + t
        while time.time() < end:
            if f(): return True
            time.sleep(.1)
        return False
    def ready(self): return self.until(lambda: re.search(PROMPT, self.c.screen(), re.M) is not None)
    def send(self, text): time.sleep(1); self.c.key(text)
    def end(self): self.c.tm("kill-session", "-t", self.tag)

def one_turn(i, label, seq, lit):
    """互動模式：送出一則訊息，模型回覆含哨兵與序列。"""
    t = Term("D181i" + i, lambda r: {"text": Q1 + seq + Q2}).start()
    t.ready(); t.send("go"); t.until(lambda: Q2 in t.raw()); raw = t.raw(); t.end()
    v = verdict(raw, seq, lit)
    check(i + "i", v is not None and not v[0] and not v[1], "%s（互動）：哨兵之間控制字元=%s；序列原樣存在=%s；位元組=%s" % (label, v and v[0], v and v[1], v and v[2]))

def tty_p(i, label, seq, lit):
    """-p 且 stdout 為終端（tmux tty）。"""
    t = Term("D181p" + i, lambda r: {"text": Q1 + seq + Q2}, ["-p", "go"]).start()
    t.until(lambda: "QAEND-" in t.raw(), 90); raw = t.raw(); t.end()
    v = verdict(raw, seq, lit)
    check(i + "p", v is not None and not v[0] and not v[1] and "QAEND-" in raw, "%s（-p 終端）：哨兵之間控制字元=%s；序列原樣存在=%s；位元組=%s" % (label, v and v[0], v and v[1], v and v[2]))

def pipe_n(i, label, seq):
    """-p 且 stdout 非終端：輸出必須與模型文字位元組相同（序列保留）。"""
    c = Case("D181n" + i, lambda r: {"text": Q1 + seq + Q2}); c.run("-p", "go", t=60); out = c.out
    check(i + "n", (Q1 + seq + Q2) in out, "%s（stdout 非終端）：模型原文位元組逐字保留=%s；位元組=%r" % (label, (Q1 + seq + Q2) in out, out[:300]))

SPLIT = [Q1 + "\x1b]0;D1", "81\x07" + Q2]   # 同一則回覆的兩個 text_delta：序列在串流分段邊界被切開（-p 只印最後一則回覆，故不用多輪）

class SplitStub(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def do_GET(self):
        b = json.dumps({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False}).encode()
        self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        base = {"id": "msg_%d" % time.time_ns(), "type": "message", "role": "assistant", "model": req.get("model") or "moda", "stop_sequence": None}
        try:
            if not req.get("stream"):
                b = json.dumps(dict(base, content=[{"type": "text", "text": "".join(SPLIT)}], stop_reason="end_turn", usage={"input_tokens": 1, "output_tokens": 1})).encode()
                self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
                return
            self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.close_connection = True
            def ev(e, d):
                self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
            ev("message_start", {"message": dict(base, content=[], stop_reason=None, usage={"input_tokens": 1, "output_tokens": 0})})
            ev("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}})
            for s in SPLIT:
                ev("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": s}}); time.sleep(.5)
            ev("content_block_stop", {"index": 0}); ev("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}); ev("message_stop", {})
        except (BrokenPipeError, ConnectionResetError): pass

SPLIT_SRV = http.server.ThreadingHTTPServer(("127.0.0.1", 0), SplitStub); SPLIT_SRV.daemon_threads = True
threading.Thread(target=SPLIT_SRV.serve_forever, daemon=True).start()
SPLIT_URL = "http://127.0.0.1:%d" % SPLIT_SRV.server_address[1]

def split_check(i, label, raw):
    """切兩段：OSC 0 前段與 BEL 後段都不得以原樣序列出現。"""
    ok = Q1 in raw and Q2 in raw and "\x1b]0;D181" not in raw and "\x07" + Q2 not in raw and Q1 + "\x1b]0;" not in raw
    check(i, ok, "%s：哨兵皆存在=%s；前段 ESC]0;D181 原樣存在=%s；後段 BEL+哨兵 原樣存在=%s" % (label, Q1 in raw and Q2 in raw, "\x1b]0;D181" in raw, "\x07" + Q2 in raw))

def t_split():
    t = Term("D181i7", None, [], env={"OMMD_BASE_URL": SPLIT_URL}).start(); t.ready(); t.send("go"); t.until(lambda: Q2 in t.raw())
    raw = t.raw(); t.end(); split_check("7i", "切兩段（互動，同一則回覆的兩個 delta）", raw)
    t = Term("D181p7", None, ["-p", "go"], env={"OMMD_BASE_URL": SPLIT_URL}).start(); t.until(lambda: "QAEND-" in t.raw(), 90)
    raw = t.raw(); t.end(); split_check("7p", "切兩段（-p 終端）", raw)
    c = Case("D181n7", None, env={"OMMD_BASE_URL": SPLIT_URL}); c.run("-p", "go", t=60)
    check("7n", "\x1b]0;D181" in c.out and "\x07" + Q2 in c.out, "切兩段（stdout 非終端）：輸出位元組保留=%s；位元組=%r" % ("\x1b]0;D181" in c.out and "\x07" + Q2 in c.out, c.out[:200]))

def t_seq(num, label, seq, lit):
    one_turn(num, label, seq, lit); tty_p(num, label, seq, lit); pipe_n(num, label, seq)

def t_sgr():
    """8：模型送出的 SGR 色碼（ESC[31m）同屬控制字元，不得原樣輸出。"""
    t = Term("D181i8", lambda r: {"text": Q1 + "\x1b[31m" + Q2}).start(); t.ready(); t.send("go"); t.until(lambda: Q2 in t.raw()); raw = t.raw(); t.end()
    v = verdict(raw, "\x1b[31m", True)
    check("8", v is not None and not v[1] and "\x1b[31m" not in raw.split(Q1, 1)[-1].split(Q2)[0], "模型 SGR（互動）：序列原樣存在=%s；位元組=%s" % (v and v[1], v and v[2]))

def t_own_color():
    """9：ommd 自己的顏色序列仍輸出（互動）。"""
    t = Term("D181i9", lambda r: {"text": "plain " + Q1 + Q2}).start(); t.ready(); t.send("go"); t.until(lambda: Q2 in t.raw()); raw = t.raw(); t.end()
    n = len(re.findall(r"\x1b\[[0-9;]*m", raw))
    check("9", n > 0, "ommd 自身顏色（互動）：SGR 序列數=%d（應 > 0）" % n)

def bare(raw):
    """原始位元組含：ESC]0;D181（OSC 0 起始）或 BEL 後接哨兵（OSC 52 結尾前後），即視為原樣輸出。"""
    return "\x1b]0;D181" in raw or "\x07" + Q2 in raw

def t_resume():
    """10 (1)：/resume 選單的 session 名稱（首則訊息含控制字元）。"""
    a = Term("D181a10", lambda r: {"text": "STUB-DONE"}, ["Qa1x\x1b]0;D181\x07Qa2y"]).start(); a.until(lambda: "STUB-DONE" in a.raw()); a.send("/exit"); a.until(lambda: "QAEND-" in a.raw(), 20); a.end()
    b = Term("D181b10", None, [], env={"HOME": a.c.home}); b.c.env["HOME"] = a.c.home; b.start(cwd=a.c.proj)
    b.ready(); b.send("/resume"); b.until(lambda: "Resume which session" in b.raw(), 30); raw = b.raw(); b.end()
    check("10", Q1 in raw and not bare(raw), "/resume 選單 session 名稱（首則訊息含控制字元）：名稱列出現=%s；原始輸出含原樣序列=%s；位元組=%r" % (Q1 in raw, bare(raw), raw[raw.find(Q1) - 4: raw.find(Q1) + 40] if Q1 in raw else ""))

def t_copy():
    """11 (2)：/copy 選單的語言標記（程式碼區塊語言含控制字元）。"""
    fence = "reply\n```" + Q1 + "\x1b]0;D181\x07" + Q2 + "\nprint(1)\n```\nend"
    t = Term("D181c11", lambda r: {"text": fence}).start(); t.ready(); t.send("go"); t.until(lambda: "end" in t.raw().split("print(1)")[-1], 30)
    t.send("/copy"); t.until(lambda: "輸入編號" in t.raw(), 30); raw = t.raw(); t.end()
    check("11", Q1 in raw and "\x1b]0;D181" not in raw and "\x07" + Q2 not in raw, "/copy 選單語言標記：標記列出現=%s；原始輸出含原樣序列=%s" % (Q1 in raw, "\x1b]0;D181" in raw or "\x07" + Q2 in raw))

def t_trust():
    """12 (3)：資料夾信任提示（PR #644）；資料夾名含控制字元，需以 .git 標記為專案根。"""
    t = Term("D181t12", None, []); t.c.env.pop("OMMD_TRUST_WORKSPACE", None)
    dirn = t.c.d + "/T-" + Q1 + "\x1b]0;D181\x07" + Q2; os.makedirs(dirn + "/.git")
    t.start(cwd=dirn); t.until(lambda: "Trust this folder" in t.raw(), 40); raw = t.raw(); t.end()
    check("12", "Trust this folder" in raw and Q1 in raw and not bare(raw), "資料夾信任提示：提示出現=%s；路徑列含名稱=%s；原始輸出含原樣序列=%s" % ("Trust this folder" in raw, Q1 in raw, bare(raw)))

def t_header():
    """13 (4)：工具標頭的 U+200B 不得原樣輸出。"""
    t = Term("D181h13", lambda r: {"tool": "bash", "input": {"command": "touch " + Q1 + "\u200b" + Q2}} if not r["results"] else {"text": "STUB-DONE"}).start()
    t.ready(); t.send("go"); t.until(lambda: "Do you want to proceed?" in t.raw(), 40); raw = t.raw(); t.end()   # SA-355 M12：Bash 核准選單的問題文字（不再是 Allow this action）
    check("13", Q1 in raw and "\u200b" not in raw, "工具標頭 U+200B：標頭出現=%s；原始位元組含 U+200B=%s" % (Q1 in raw, "\u200b" in raw))

def agent_answer(r):
    if "SUBX" in r["last"]:
        return {"tool": "bash", "input": {"command": "touch " + Q1 + "\x1b]0;D181\x07" + Q2}} if not r["results"] else {"text": "SUB-DONE"}
    if r["results"]: return {"text": "STUB-DONE"}
    return {"tool": "Agent", "input": {"description": "sub task", "prompt": "SUBX run the command", "subagent_type": "general-purpose"}}

def t_agent():
    """14 (5)：subagent 的詢問來自 Agent 工具（工具名 Agent），詢問內容不得原樣輸出。"""
    t = Term("D181s14", agent_answer).start(); t.ready(); t.send("go"); t.until(lambda: "Do you want to proceed?" in t.raw(), 40); raw = t.raw(); t.end()
    plain = re.sub(r"\x1b\[[0-9;]*m", "", raw)   # 去掉 ommd 自己的 SGR 後比對工具標頭文字
    check("14", "● Agent" in plain and "Do you want to proceed?" in raw and Q1 in raw and not bare(raw), "subagent 詢問（Agent 工具）：● Agent 標頭出現=%s；詢問出現=%s；原始輸出含原樣序列=%s" % ("● Agent" in plain, "Do you want to proceed?" in raw, bare(raw)))

par([lambda: t_split(), lambda: [t_seq(*x) for x in [(n, l, s, n != "4") for n, l, s in SEQ]], t_sgr, t_own_color, t_resume, t_copy, t_trust, t_header, t_agent], 4)
finish()
PY
