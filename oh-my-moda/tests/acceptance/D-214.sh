#!/usr/bin/env bash
# 驗收腳本 D-214（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-315-interactive-style.md；AC-315-10、11、12，FR-315-07）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 60 秒（情境平行執行）。
# 假端點在本檔內以 SSE 逐段送出（每 0.5 秒 12 個字，共 20 秒，40 段）；畫面以 tmux capture-pane 還原（含捲動紀錄）後比對。
# 情境：lf＝每段含換行、nolf＝每段不含換行、one＝同一段文字一次送完（對照基準）、cut＝第 5 秒由 stub 斷線、rz＝串流中輸入草稿並改變終端大小。
set -u; SB=$(realpath "${1:?沙盒}") || exit 2; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
export HOME="$SB/D-214-home"; mkdir -p "$HOME"
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-214 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *                 # Case、check、info、finish、par、PROMPT、ROOT、re、time、json、threading、http

# ---- 假端點：SSE 逐段送出，情境由路徑第一段決定 ----
CH = {}                              # tag → (段落清單, 每段間隔秒數, 第幾秒斷線或 None)

class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.0"
    def log_message(self, *a):
        pass
    def do_GET(self):
        b = json.dumps({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False}).encode()
        self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers()
        self.wfile.write(b)
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0) or 0)
        tag = self.path.split("/")[1]
        chunks, gap, cut = CH[tag]
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        def w(e, d):
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        base = {"id": "msg_1", "type": "message", "role": "assistant", "model": "moda", "stop_sequence": None, "content": [], "stop_reason": None, "usage": {"input_tokens": 1, "output_tokens": 0}}
        try:
            w("message_start", {"message": base})
            w("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}})
            t0 = time.time()
            for ch in chunks:
                if cut is not None and time.time() - t0 >= cut:
                    return                                   # 不送 message_stop 直接斷線
                w("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": ch}})
                time.sleep(gap)
            w("content_block_stop", {"index": 0})
            w("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}})
            w("message_stop", {})
        except (BrokenPipeError, ConnectionResetError):
            pass

SRV = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
SRV.daemon_threads = True
threading.Thread(target=SRV.serve_forever, daemon=True).start()
MU = "http://127.0.0.1:%d" % SRV.server_address[1]

LF = ["[%02d]abcdefg\n" % k for k in range(40)]          # 每段 12 字（含換行）
NOLF = ["[%02d]abcdefgh" % k for k in range(40)]          # 每段 12 字（不含換行）
CH["lf"] = (LF, 0.5, None)
CH["nolf"] = (NOLF, 0.5, None)
CH["one"] = (["".join(LF)], 0, None)                      # 一次送完的對照基準（有換行）
CH["onenolf"] = (["".join(NOLF)], 0, None)                # 一次送完的對照基準（沒有換行）
CH["cut"] = (LF, 0.5, 5)
CH["rz"] = (LF, 0.5, None)
CH["esc"] = (LF, 0.5, None)

def mk(tag):
    c = Case(tag, endpoint=False, env={"OMMD_BASE_URL": MU + "/" + tag, "OMMD_API_KEY": "qa-fake", "OMMD_TRUST_WORKSPACE": "1"})
    c.tui()
    c.ready = c.wait(r"Type /help for available commands\.", 40) and c.wait(PROMPT, 20)
    time.sleep(0.5)
    if c.ready:
        c.key("go")
    c.base_t = time.time()                               # 計時從送出「go」之後開始（串流起點）
    return c

def reply(L):
    """「❯ go」之後到第一條分隔線之前的列（回覆區）。"""
    out, on = [], False
    for x in L:
        if re.match(r"^[>❯] go$", x):
            on = True
            continue
        if on and x.startswith("─"):
            break
        if on and not x.startswith("✻"):          # 「✻ … done <時間>」是回合耗時列，每次不同，不比對
            out.append(x)
    return out

def wait_until(c, t):
    while time.time() - c.base_t < t:
        time.sleep(0.05)

def last_index(L, rx):
    idx = [i for i, x in enumerate(L) if re.search(rx, x)]
    return idx[-1] if idx else -1

def lines(c):
    return [x.rstrip() for x in c.screen().splitlines()]

# ---- 情境（平行執行）----
def run_lf(tag):
    c = mk(tag); wait_until(c, 3); s3 = lines(c)
    c.wait(r"\[39\]abcdefg", 40); time.sleep(1.5)
    return {"c": c, "s3": s3, "end": lines(c)}

def run_nolf(tag):
    c = mk(tag); wait_until(c, 3); s3 = lines(c)
    c.wait(r"\[39\]abcdefgh", 40); time.sleep(1.5)
    return {"c": c, "s3": s3, "end": lines(c)}

def run_one(tag):
    c = mk(tag); c.wait(r"\[39\]abcdefg", 30); time.sleep(1.5)
    return {"c": c, "end": lines(c)}

def run_esc(tag):
    c = mk(tag); wait_until(c, 5)
    c.tm("send-keys", "-t", c.tag, "Escape")
    time.sleep(3); return {"c": c, "end": lines(c)}

def run_cut(tag):
    c = mk(tag); time.sleep(9)
    return {"c": c, "end": lines(c)}

def run_rz(tag):
    c = mk(tag); wait_until(c, 3)
    c.tm("send-keys", "-t", c.tag, "-l", "DRAFT-QA")
    time.sleep(0.3)
    wait_until(c, 4)
    c.tm("resize-window", "-t", c.tag, "-x", "90", "-y", "30")
    time.sleep(1)
    size = c.tm("display-message", "-p", "-t", c.tag, "#{window_width}x#{window_height}").strip()
    c.wait(r"\[39\]abcdefg", 40); time.sleep(2)
    return {"c": c, "end": lines(c), "size": size, "hist": c.tm("capture-pane", "-p", "-J", "-S", "-", "-t", c.tag).splitlines()}

jobs = {"lf": run_lf, "nolf": run_nolf, "one": run_one, "onenolf": run_one, "esc": run_esc, "cut": run_cut, "rz": run_rz}
R = {}
def runner(k):
    R[k] = jobs[k](k)
par([lambda k=k: runner(k) for k in jobs], 6)

# ---- 10：串流逐段顯示（AC-315-10）----
ok_all = True
for tag, nm in (("lf", "有換行"), ("nolf", "沒有換行")):
    r = R[tag]; s3 = "\n".join(r["s3"]); end = r["end"]
    first2 = all(("[%02d]" % k) in s3 for k in range(4))              # 前 2 秒送出的段（0～3）
    counts = [("\n".join(end)).count("[%02d]" % k) for k in range(40)]
    once = all(n == 1 for n in counts)
    base = reply(R["one" if tag == "lf" else "onenolf"]["end"]); got = reply(end)
    same = got == base and len(got) > 0
    check("10-%s-3s" % ("lf" if tag == "lf" else "nolf"), bool(first2), "%s：第 3 秒畫面含 [00]～[03]=%s；畫面 %s" % (nm, first2, [x for x in r["s3"] if x.startswith("[") or x.startswith("  [") or x.startswith("● [")][:5]))
    check("10-%s-end" % ("lf" if tag == "lf" else "nolf"), bool(once and same), "%s：每段恰出現一次=%s（重複段 %s）；回覆區與一次送完相同=%s（段數 %d 對 %d）" % (nm, once, [k for k, n in enumerate(counts) if n != 1][:5], same, len(got), len(base)))
    if not same:
        d = next((i for i in range(min(len(got), len(base))) if got[i] != base[i]), min(len(got), len(base)))
        info("10", "%s 回覆區差異（首個不同列 %d）：streamed=%s；oneshot=%s" % (nm, d, got[d:d + 2], base[d:d + 2]))

# ---- 11：中斷與錯誤保留（AC-315-11）----
e = R["esc"]["end"]; ei = last_index(e, r"\[00\]") ; ej = last_index(e, r"\[09\]"); ir = last_index(e, r"Interrupted")
check("11-1", ei >= 0 and ej >= 0 and ir > ej, "Esc（第 5 秒）：[00]～[09] 留在畫面=%s；中斷列位於文字之下=%s（列 %d，文字末列 %d）；中斷列：%s" % (ei >= 0 and ej >= 0, ir > ej, ir, ej, [x for x in e if "Interrupted" in x][:1]))
u = R["cut"]["end"]; ui = last_index(u, r"\[00\]"); uj = last_index(u, r"\[09\]"); er = last_index(u, r"stream ended|API Error|[Ee]rror")
check("11-2", ui >= 0 and uj >= 0 and er > uj, "stub 第 5 秒斷線：[00]～[09] 留在畫面=%s；錯誤列位於文字之下=%s；錯誤列：%s" % (ui >= 0 and uj >= 0, er > uj, [x for x in u if re.search(r"stream ended|API Error|[Ee]rror", x)][:1]))

# ---- 12：串流中草稿保留、改變大小無殘影（AC-315-12）----
rz = R["rz"]; rend = rz["end"]; hist = rz["hist"]
draft_ok = any(re.match(r"^[>❯] DRAFT-QA\s*$", x) for x in rend)
mode_copies = sum(1 for x in hist if "esc to interrupt" in x)
kcount = [("\n".join(hist)).count("[%02d]" % k) for k in range(40)]
dup = [k for k, n in enumerate(kcount) if n != 1]
seps = sum(1 for x in hist if x.startswith("─"))      # 只剩一組輸入框分隔線（上下兩列）＝沒有分隔線殘影
check("12", draft_ok and rz["size"] == "90x30" and mode_copies <= 1 and not dup and seps <= 2, "終端改為 %s；草稿 DRAFT-QA 仍在輸入列=%s；捲動紀錄中的「esc to interrupt」列數=%d（應 ≤ 1）；分隔線列數 %d（應 ≤ 2）；段落重複或遺失 %s" % (rz["size"], draft_ok, mode_copies, seps, dup[:5]))
info("12", "草稿與殘影觀察：末端畫面的輸入列 %s；捲動紀錄列數 %d；分隔線列數 %d" % ([x for x in rend if x.startswith(("❯", ">"))][-2:], len(hist), sum(1 for x in hist if x.startswith("─"))))

finish()
PY
