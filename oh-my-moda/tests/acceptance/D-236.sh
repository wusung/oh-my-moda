#!/usr/bin/env bash
# 驗收腳本 D-236（REQ-315 AC-315-17：即時顯示的回覆位置，100×30 與 100×60；另含分段回覆、串流中按 Esc、改變高度、對話區已滿）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名>。stub 每 0.6 秒送一段沒有換行的文字；tmux 互動，約 90 秒。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }; HERE=$(cd "$(dirname "$0")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" D-236 <<'PY'
import sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
import qa_lib

SCREEN_TOOL = "/home/ubuntu/Workspace/oh-my-moda/scripts/py/ommd_screen.py"
DELAY = 0.6


class H(qa_lib.Handler):
    """串流回覆：依提示內的標記決定段數與是否含換行；每段間隔 DELAY 秒。"""
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        req = json.loads(raw)
        last = text_of((req.get("messages") or [{}])[-1].get("content"))
        if not req.get("stream") or "QA-" not in last:
            b = json.dumps({"id": "msg_x", "type": "message", "role": "assistant", "model": "moda", "content": [{"type": "text", "text": "STUB-DONE"}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}).encode()
            self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers()
            self.wfile.write(b)
            return
        tag = re.search(r"QA-[A-Z]+-\d", last).group(0)
        kind = tag.split("-")[1]
        n = {"SHORT": 10, "SEG": 10, "FULL": 26}.get(kind, 10)
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.close_connection = True
        ev = lambda t, d: (self.wfile.write(("event: %s\ndata: %s\n\n" % (t, json.dumps(dict(d, type=t)))).encode()), self.wfile.flush())
        try:
            ev("message_start", {"message": {"id": "msg_1", "type": "message", "role": "assistant", "model": "moda", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}})
            ev("content_block_start", {"index": 0, "content_block": {"type": "text", "text": ""}})
            for i in range(n):
                head = ("REPLY-%s " % tag) if i == 0 else ""
                body = "[%02d]" % i + "abcdefghi" * 8
                if kind == "SEG":
                    body += "\n\n"
                ev("content_block_delta", {"index": 0, "delta": {"type": "text_delta", "text": head + body}})
                time.sleep(DELAY)
            ev("content_block_stop", {"index": 0})
            ev("message_delta", {"delta": {"stop_reason": "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}})
            ev("message_stop", {})
        except OSError:
            pass


qa_lib.SERVER.RequestHandlerClass = H
RESULTS = []


def start(tag, w, h):
    c = Case(tag, env={"OMMD_TRUST_WORKSPACE": "1"}, endpoint=True)
    cmd = shlex.join(["env", "-i", *("%s=%s" % kv for kv in c.env.items() if kv[0] != "TERM"), "TERM=xterm-256color", "timeout", "150", BIN])
    c.tm("new-session", "-d", "-s", tag, "-x", str(w), "-y", str(h), "-c", c.proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
    if not c.wait(r"^\s*[>❯]", 25):
        return c, False
    return c, True


def cap(c, full=False):
    return c.tm("capture-pane", "-p", "-J", *(["-S", "-"] if full else []), "-t", c.tag).split("\n")


def status(lines):
    p = subprocess.run(["python3", "-I", SCREEN_TOOL, "status"], input="\n".join(lines).encode(), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return p.stdout.decode().strip()


def prog_row(lines, r):
    for k in range(r + 1, len(lines)):
        if re.fullmatch(r"─+\s*", lines[k]):
            return k - 1, k
    return None, None


def check_turn(lines, marker, label):
    """回傳 (是否通過, 說明)。u＝使用者訊息列，u+1 須空白，u+2 為回覆第一列（含標記）。"""
    u = next((i for i, l in enumerate(lines) if l.startswith("❯ " + marker)), None)
    r = next((i for i, l in enumerate(lines) if ("REPLY-" + marker) in l), None)
    if u is None or r is None:
        return False, "%s：找不到使用者列（%s）或回覆首列（%s）" % (label, u, r), None
    blank_gap = (r - u - 1)
    return blank_gap == 1, "%s：使用者列=%d 回覆首列=%d 空白列數=%d" % (label, u, r, blank_gap), r


def turn(c, prompt, marker, scheme, extra=None):
    """送出 prompt，依 scheme 擷取串流中的畫面與完成後畫面。scheme＝擷取時點列表（秒）。"""
    c.tm("send-keys", "-t", c.tag, "-l", prompt); time.sleep(0.3); c.tm("send-keys", "-t", c.tag, "Enter")
    t0 = time.time()
    snaps = []
    for t in scheme:
        time.sleep(max(0, t0 + t - time.time()))
        snaps.append(("stream@%.1fs" % t, cap(c), None))
    if extra:
        extra(c, t0)
    # 等待 idle，最多 60 秒
    end = time.time() + 60
    while time.time() < end:
        if status(cap(c)) == "idle":
            break
        time.sleep(0.5)
    time.sleep(1)
    snaps.append(("final", cap(c), cap(c, full=True)))
    return snaps


def eval_snaps(snaps, marker, width, label):
    ok_all = True
    rows = []
    rnums = set()
    for item in snaps:
        name, lines, full = item[0], item[1], item[2]
        st = status(lines)
        if name.startswith("final"):
            # 完成後回覆可能已捲入捲動紀錄，相鄰關係以完整紀錄判定
            ok, msg, r = check_turn(full, marker, name + "(捲動紀錄)")
            ok_vis, msg_vis, _ = check_turn(lines, marker, name + "(可見畫面)")
            msg += "；" + msg_vis
            ok = ok or ok_vis
        else:
            ok, msg, r = check_turn(lines, marker, name)
        if name.startswith("stream"):
            pr, sp = prog_row(lines, r) if r is not None else (None, None)
            gap_ok = None
            if pr is not None:
                last = max([i for i in range(r, pr) if lines[i].strip()] or [r])
                gap_ok = (pr - last - 1) >= 1
            msg += "；進度列=%s 回覆與進度列之間空白=%s；status=%s" % (pr, gap_ok, st)
            ok = ok and gap_ok is True and st == "working"
        else:
            msg += "；status=%s" % st
            ok = ok and st == "idle"
        if r is not None and name.startswith("stream"):
            rnums.add(r)
        ok_all = ok_all and ok
        rows.append((ok, msg))
    same_row = len(rnums) == 1
    ok_all = ok_all and same_row
    return ok_all, "；".join("%s[%s]" % (m, "OK" if o else "NG") for o, m in rows) + "；回覆首列列號一致=%s" % same_row


def ghost_check(lines, marker):
    n_rep = sum(1 for l in lines if ("REPLY-" + marker) in l)
    n_bar = sum(1 for l in lines if re.fullmatch(r"─+\s*", l))
    return n_rep, n_bar


# ---- 情境 1：100×30，兩個回合（短回覆）----
c1, ok_start1 = start("d236s1", 100, 30)
check("AC-315-17-start", ok_start1, "100×30 啟動：%s" % ok_start1)
s1 = turn(c1, "QA-SHORT-1", "QA-SHORT-1", [1.8, 3.4, 5.0])
ok, msg = eval_snaps(s1, "QA-SHORT-1", 100, "100x30 第 1 回合")
check("AC-315-17-1a", ok, "100×30 第一回合：" + msg)
s2 = turn(c1, "QA-SHORT-2", "QA-SHORT-2", [1.8, 3.4, 5.0])
ok, msg = eval_snaps(s2, "QA-SHORT-2", 100, "100x30 第 2 回合")
check("AC-315-17-1b", ok, "100×30 第二回合：" + msg)

# ---- 情境 2：100×60，兩個回合 ----
c2, ok_start2 = start("d236s2", 100, 60)
check("AC-315-17-start60", ok_start2, "100×60 啟動：%s" % ok_start2)
s3 = turn(c2, "QA-SHORT-1", "QA-SHORT-1", [1.8, 3.4, 5.0])
ok, msg = eval_snaps(s3, "QA-SHORT-1", 100, "100x60 第 1 回合")
check("AC-315-17-2a", ok, "100×60 第一回合：" + msg)
s4 = turn(c2, "QA-SHORT-2", "QA-SHORT-2", [1.8, 3.4, 5.0])
ok, msg = eval_snaps(s4, "QA-SHORT-2", 100, "100x60 第 2 回合")
check("AC-315-17-2b", ok, "100×60 第二回合：" + msg)

# ---- 情境 3：分段回覆（含換行）100×30 ----
c3, _ = start("d236s3", 100, 30)
s5 = turn(c3, "QA-SEG-1", "QA-SEG-1", [1.8, 3.4, 5.0])
ok, msg = eval_snaps(s5, "QA-SEG-1", 100, "分段")
check("AC-315-17-seg", ok, "分段回覆 100×30：" + msg)

# ---- 情境 4：串流中按 Esc（100×30）----
c4, _ = start("d236s4", 100, 30)
c4.tm("send-keys", "-t", c4.tag, "-l", "QA-SHORT-1"); time.sleep(0.3); c4.tm("send-keys", "-t", c4.tag, "Enter")
time.sleep(2.5)
c4.tm("send-keys", "-t", c4.tag, "Escape")
time.sleep(2.0)
L4 = cap(c4)
kept = any(("REPLY-QA-SHORT-1") in l for l in L4) or any("[00]" in l or "[01]" in l for l in L4)
interrupt_row = [l for l in L4 if re.search(r"(?i)interrupt|中斷|已停止|stopped", l)]
ghost4 = ghost_check(L4, "QA-SHORT-1")
time.sleep(4)
L4b = cap(c4)
kept_after = any("REPLY-QA-SHORT-1" in l for l in L4b)
check("AC-315-17-esc", kept and kept_after and bool(interrupt_row) and ghost4[0] <= 1 and ghost4[1] <= 2,
      "Esc 後已顯示文字保留=%s；完成後仍保留=%s；中斷列=%s；標記出現次數=%d，分隔線數=%d；中斷列內容「%s」" % (kept, kept_after, bool(interrupt_row), ghost4[0], ghost4[1], one(" / ".join(interrupt_row), 140)))

# ---- 情境 5：串流中改變高度（100×30 → 100×60）----
c5, _ = start("d236s5", 100, 30)
c5.tm("send-keys", "-t", c5.tag, "-l", "QA-SHORT-1"); time.sleep(0.3); c5.tm("send-keys", "-t", c5.tag, "Enter")
time.sleep(2.2)
c5.tm("resize-window", "-t", c5.tag, "-x", "100", "-y", "60")
time.sleep(1.0)
snap_r = [("stream-resized", cap(c5), None)]
end = time.time() + 60
while time.time() < end and status(cap(c5)) != "idle":
    time.sleep(0.5)
time.sleep(1)
snap_r.append(("final-resized", cap(c5), cap(c5, full=True)))
ok_r, msg_r = eval_snaps(snap_r, "QA-SHORT-1", 100, "改高度")
ghost5 = ghost_check(snap_r[-1][1], "QA-SHORT-1")
check("AC-315-17-resize", ok_r and ghost5[0] == 1, "串流中改高度 30→60：" + msg_r + "；完成後標記出現次數=%d（應為 1）" % ghost5[0])

# ---- 情境 6：對話區已滿（100×30，26 段無換行長回覆，超過畫面高度）----
c6, _ = start("d236s6", 100, 30)
s6 = turn(c6, "QA-FULL-1", "QA-FULL-1", [2.0, 6.0, 10.0])
lines6 = s6[-1][1]
ghost6 = ghost_check(lines6, "QA-FULL-1")
full_hist = cap(c6, full=True)
n_hist = sum(1 for l in full_hist if "REPLY-QA-FULL-1" in l)
last_chunk = any("[25]" in l for l in full_hist)
check("AC-315-17-full", last_chunk and ghost6[0] <= 1 and n_hist <= 1,
      "對話區已滿 100×30：完成後畫面標記=%d、捲動紀錄標記=%d、末段 [25] 存在=%s、分隔線=%d；串流擷取（僅記錄，不作為 PASS 條件）：%s" % (ghost6[0], n_hist, last_chunk, ghost6[1],
      "；".join("%s 回覆首列=%s" % (n, next((i for i, l in enumerate(ls) if "REPLY-QA-FULL-1" in l), None)) for n, ls, _f in s6[:-1])))

for c_ in (c1, c2, c3, c4, c5, c6):
    c_.tm("kill-session", "-t", c_.tag)
finish()
PY
