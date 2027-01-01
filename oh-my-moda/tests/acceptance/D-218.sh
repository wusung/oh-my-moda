#!/usr/bin/env bash
# 驗收腳本 D-218（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-316-approval-dialog.md，AC-316-01～08）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，預設 ommd> [修改前基準執行檔]。基準預設為執行檔同目錄的 <執行檔名>.prev；存在才比對 AC-316-06 的修改前結果。
# 以 127.0.0.1 stub 模型＋tmux PTY 實際操作；判定看標記檔、畫面文字、hook 檔案與 stub 收到的請求，不看模型說了什麼。
# 隔離 HOME：$SB/D-218-home（INCIDENT-claude-json-purge）；假金鑰；不讀 ~/.claude*、~/.moda、~/.ommd。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2
export HOME="$SB/D-218-home"; mkdir -p "$HOME"
for v in $(env | sed -n 's/^\(\(OMMD\|OMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
BINP=$(command -v "$BIN") || { echo "FAIL 0 找不到執行檔 $BIN"; exit 1; }
echo "受測執行檔：$BINP；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
PREV="${3:-$(dirname "$BINP")/$BIN.prev}"; [ -x "$PREV" ] || PREV=""   # 第三引數＝修改前基準執行檔（預設同目錄 <BIN>.prev）
python3 -I - "$SB" "$BINP" "$PREV" <<'PY'
import http.server, json, os, re, secrets, shlex, shutil, subprocess, sys, threading, time, glob
from concurrent.futures import ThreadPoolExecutor
SB, BINP, PREV = sys.argv[1:4]
ROOT = os.path.join(os.path.abspath(SB), "d218-" + secrets.token_hex(3)); os.makedirs(ROOT)
SOCK = ROOT + "/t.sock"; MODEL = "d218-m"
# 例外／中斷／逾時也關掉本次私有 socket 的 tmux server（remain-on-exit 會讓它永久存活）
import atexit, signal
_QA_PID = os.getpid()
def _qa_kill_tmux():
    if os.getpid() == _QA_PID:
        subprocess.run(["tmux", "-S", SOCK, "kill-server"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
atexit.register(_qa_kill_tmux)
def _qa_on_signal(num, frame):
    _qa_kill_tmux()
    os._exit(128 + num)
for _s in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
    if signal.getsignal(_s) != signal.SIG_IGN:
        signal.signal(_s, _qa_on_signal)
FAILS = []; SCEN, REQS = {}, {}; LOCK = threading.Lock(); TLOCK = threading.Lock()
def one(s, n=600): return re.sub(r"\s+", " ", str(s)).strip()[:n]
def check(i, cond, msg):
    print("%s %s %s" % ("PASS" if cond else "FAIL", i, one(msg)), flush=True)
    if not cond: FAILS.append(i)
def info(i, msg): print("INFO %s %s" % (i, one(msg)), flush=True)

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode(); self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": MODEL, "type": "model", "display_name": MODEL}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        tag = self.path.split("/")[1]; msgs = req.get("messages") or []
        last = msgs[-1].get("content") if msgs else ""
        parts = last if isinstance(last, list) else [{"type": "text", "text": last}]
        nres = sum(1 for b in parts if isinstance(b, dict) and b.get("type") == "tool_result")
        text = "\n".join(b.get("text", "") for b in parts if isinstance(b, dict) and b.get("type") == "text")
        sc = SCEN[tag]
        with LOCK:
            n = len(REQS[tag]); REQS[tag].append({"t": time.time(), "text": text, "nres": nres, "nmsg": len(msgs)})
        if nres: blocks = [("text", "D218-DONE")]
        elif len(msgs) == 1 and re.search(r"(?m)^go\s*$", text):
            if n == 0 and sc.get("delay"): time.sleep(sc["delay"])
            blocks = [("tool", "bash", {"command": c}) for c in sc["cmds"]] or [("text", "D218-DONE")]
        else: blocks = [("text", "D218-ECHO")]
        if not req.get("stream"):
            content = [({"type": "tool_use", "id": "toolu_%d" % time.time_ns(), "name": b[1], "input": b[2]} if b[0] == "tool" else {"type": "text", "text": b[1]}) for b in blocks]
            return self._json({"id": "msg_x", "type": "message", "role": "assistant", "model": MODEL, "content": content,
                               "stop_reason": "tool_use" if blocks[0][0] == "tool" else "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.close_connection = True
        base = {"id": "msg_x", "type": "message", "role": "assistant", "model": MODEL, "stop_sequence": None}
        ev = [("message_start", {"message": dict(base, content=[], stop_reason=None, usage={"input_tokens": 1, "output_tokens": 0})})]
        for i, b in enumerate(blocks):
            if b[0] == "tool":
                ev += [("content_block_start", {"index": i, "content_block": {"type": "tool_use", "id": "toolu_%d_%d" % (time.time_ns(), i), "name": b[1], "input": {}}}),
                       ("content_block_delta", {"index": i, "delta": {"type": "input_json_delta", "partial_json": json.dumps(b[2])}}), ("content_block_stop", {"index": i})]
            else:
                ev += [("content_block_start", {"index": i, "content_block": {"type": "text", "text": ""}}),
                       ("content_block_delta", {"index": i, "delta": {"type": "text_delta", "text": b[1]}}), ("content_block_stop", {"index": i})]
        ev += [("message_delta", {"delta": {"stop_reason": "tool_use" if blocks[0][0] == "tool" else "end_turn", "stop_sequence": None}, "usage": {"output_tokens": 1}}), ("message_stop", {})]
        try:
            for e, d in ev: self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(dict(d, type=e)))).encode()); self.wfile.flush()
        except OSError: pass

SRV = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); SRV.daemon_threads = True
threading.Thread(target=SRV.serve_forever, daemon=True).start(); URL = "http://127.0.0.1:%d" % SRV.server_address[1]

WRAP = ROOT + "/wrap.py"; HOOKSH = ROOT + "/hook.sh"
open(WRAP, "w").write('''import json, signal, subprocess, sys, termios
out, argv = sys.argv[1], sys.argv[2:]
signal.signal(signal.SIGINT, signal.SIG_IGN)
before = termios.tcgetattr(0)
p = subprocess.run(argv, preexec_fn=lambda: signal.signal(signal.SIGINT, signal.SIG_DFL))
after = termios.tcgetattr(0)
json.dump({"same": before == after, "rc": p.returncode}, open(out, "w"))
''')
open(HOOKSH, "w").write('#!/bin/sh\ncat > "$1/$2.$(date +%s%N).json"\n')

def tm(*a): return subprocess.run(["tmux", "-u", "-S", SOCK, "-f", "/dev/null", *a], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL).stdout.decode("utf-8", "replace")
def screen(tag): return tm("capture-pane", "-p", "-J", "-S", "-", "-t", tag)
def keysend(tag, *ks):
    for k in ks:
        if isinstance(k, float): time.sleep(k)
        elif k.startswith("L:"): tm("send-keys", "-t", tag, "-l", k[2:])
        else: tm("send-keys", "-t", tag, k)
def wait_for(tag, pred, t=15):
    end = time.time() + t
    while True:
        s = screen(tag)
        if pred(s): return True, s
        if time.time() >= end: return False, s
        time.sleep(0.1)
def pcount(s): return s.count("Do you want to proceed?") + s.count("Allow this action?")   # SA-355 M12：核准選單問題行；窄終端退回文字詢問（Allow this action?）
def watch(tag):
    """詢問出現次數：每 50 ms 取一次畫面，由無到有計一次。SA-355 M12：回答或中斷後選單移出畫面，畫面上的計數不能再代表「問過幾次」。"""
    st = {"n": 0, "on": False, "stop": False}
    def run():
        while not st["stop"]:
            on = pcount(screen(tag)) >= 1
            if on and not st["on"]: st["n"] += 1
            st["on"] = on; time.sleep(0.05)
    threading.Thread(target=run, daemon=True).start()
    return st
def marks(proj): return {i: os.path.exists(proj + "/m%d" % i) for i in (1, 2, 3)}
def nreq(tag): return len(REQS[tag])

def start(tag, binp, cols=120, rows=40, cfg=None):
    d = os.path.join(ROOT, tag); home = d + "/home"; proj = d + "/proj"; tmp = d + "/tmp"
    for p in (home + "/.ommd", proj, tmp): os.makedirs(p, exist_ok=True)
    if cfg is not None:
        os.makedirs(d + "/cap", exist_ok=True); open(home + "/.ommd/settings.json", "w").write(json.dumps(cfg(d + "/cap")))
    env = {"PATH": os.environ["PATH"], "HOME": home, "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TERM": "xterm-256color", "SHELL": "/bin/bash",
           "OMMD_API_KEY": "d218-fake-" + secrets.token_hex(6), "OMMD_BASE_URL": URL + "/" + tag, "OMMD_MODEL": MODEL,
           "OMMD_TRUST_WORKSPACE": "1", "OMMD_TMPDIR": tmp}
    cmd = shlex.join(["env", "-i", *["%s=%s" % kv for kv in env.items()], "python3", "-I", WRAP, d + "/exit.json", binp])
    with TLOCK:
        tm("new-session", "-d", "-s", tag, "-x", str(cols), "-y", str(rows), "-c", proj, cmd, ";", "set-option", "-g", "remain-on-exit", "on")
    return d, proj

def new(tag, cmds=("touch m1",), delay=0, binp=None, cols=120, rows=40, cfg=None):
    SCEN[tag] = {"cmds": list(cmds), "delay": delay}; REQS[tag] = []
    d, proj = start(tag, binp or BINP, cols, rows, cfg)
    ok, _ = wait_for(tag, lambda s: "❯" in s, 25)
    return d, proj, ok

def finish(tag, d):
    """結束 ommd（已退出則略過），回傳 wrapper 記錄（含終端設定是否相同）；逾時回 None。"""
    end = time.time() + 15; sent = False
    while time.time() < end:
        if os.path.exists(d + "/exit.json"): return json.load(open(d + "/exit.json"))
        if not sent and "❯" in screen(tag): keysend(tag, "L:/exit", "Enter"); sent = True
        time.sleep(0.2)
    return None

def interrupt_case(tag, binp=None, cols=120, rows=40, cfg=None, cmds=("touch m1",)):
    """一次詢問，送單一 Esc；回傳 (ESC 到出現 Interrupted 的秒數, 畫面)。"""
    d, proj, ok = new(tag, cmds=cmds, binp=binp, cols=cols, rows=rows, cfg=cfg)
    keysend(tag, "L:go", "Enter")
    up, s = wait_for(tag, lambda s: pcount(s) >= 1, 20)
    return d, proj, ok, up

def case_ac1(tag="a1", cols=120, rows=40, i="1"):
    d, proj, ok, up = interrupt_case(tag, cols=cols, rows=rows)
    if not (ok and up): check(i, False, "起始失敗：就緒=%s 出現詢問=%s" % (ok, up)); return
    n0 = nreq(tag); t0 = time.time(); tm("send-keys", "-t", tag, "Escape")
    seen, s = wait_for(tag, lambda s: "Interrupted" in s, 1.0 if False else 3)
    dt = time.time() - t0
    time.sleep(3); n1 = nreq(tag); s = screen(tag)
    mk = marks(proj)
    rec = finish(tag, d)
    check(i, seen and dt <= 1.0 and not any(mk.values()) and "^[" not in s and "❯" in s and n1 == n0 == 1 and rec is not None and rec["same"],
          "%s：ESC 到中斷訊息 %.2f 秒（≤1）；Interrupted=%s；標記檔=%s；畫面含 ^[=%s；ESC 後請求數 %d→%d（應為 1→1）；結束後終端設定相同=%s" % (
              "120x40" if cols > 60 else "18x8", dt, seen, mk, "^[" in s, n0, n1, rec and rec["same"]))
    return d

def case_ac2(tag="a2"):
    d, proj, ok, up = interrupt_case(tag, cmds=("touch m1", "touch m2", "touch m3"))
    if not (ok and up): check("2a", False, "起始失敗"); return
    st = watch(tag)
    wait_for(tag, lambda s: st["n"] >= 1, 5)   # 取樣執行緒先看到第一個詢問才按 Esc（回答後選單移出畫面，晚取樣會算成 0）
    tm("send-keys", "-t", tag, "Escape"); time.sleep(3)
    st["stop"] = True; time.sleep(0.2)
    s = screen(tag); mk = marks(proj); finish(tag, d)
    check("2a", st["n"] == 1 and not any(mk.values()), "三個呼叫、第一個按 Esc：詢問出現次數=%d（應 1）；標記檔=%s" % (st["n"], mk))
def case_ac2b(tag="a2b"):
    d, proj, ok, up = interrupt_case(tag, cmds=("touch m1", "touch m2", "touch m3"))
    if not (ok and up): check("2b", False, "起始失敗"); return
    st = watch(tag)
    wait_for(tag, lambda s: st["n"] >= 1, 5)
    keysend(tag, "L:1")   # SA-355 M12：1＝Yes（數字鍵直接作答）
    up2, _ = wait_for(tag, lambda s: st["n"] >= 2, 15)
    tm("send-keys", "-t", tag, "Escape"); time.sleep(3)
    st["stop"] = True; time.sleep(0.2)
    s = screen(tag); mk = marks(proj); finish(tag, d)
    check("2b", up2 and st["n"] == 2 and mk[1] and not mk[2] and not mk[3],
          "核准第一個、第二個按 Esc：第二次詢問出現=%s；詢問出現次數=%d（應 2）；標記檔=%s（應僅 m1）" % (up2, st["n"], mk))
def case_ac3(tag="a3"):
    d, proj, ok, up = interrupt_case(tag)
    if not (ok and up): check("3", False, "起始失敗"); return
    keysend(tag, "L:y", 0.5)
    tm("send-keys", "-t", tag, "Escape"); time.sleep(1.5)
    mk = marks(proj)
    keysend(tag, "L:next", "Enter")
    ok2, s = wait_for(tag, lambda s: "D218-ECHO" in s or "D218-DONE" in s, 15)
    text = REQS[tag][-1]["text"] if REQS[tag] else ""
    lines = [l.strip() for l in text.splitlines() if l.strip()]
    ctrl = re.search(r"[\x00-\x08\x0b-\x1f\x7f]", text)
    finish(tag, d)
    check("3", not mk[1] and ok2 and lines and lines[-1] == "next" and "y" not in lines and not ctrl,
          "打 y 後 Esc：標記檔 m1=%s（應無）；送出 next 後回應=%s；stub 收到最後一行=%r，含單獨 y=%s，含控制字元=%s" % (
              mk[1], ok2, lines[-1] if lines else None, "y" in lines, bool(ctrl)))
def case_ac4(tag="a4"):
    d, proj, ok, up = interrupt_case(tag)
    if not (ok and up): check("4", False, "起始失敗"); return
    n0 = nreq(tag)
    keysend(tag, "Up", 0.3, "Down", 0.3, "M-x", 0.3)
    tm("send-keys", "-t", tag, "-l", "\x1b[A")   # ESC 與 [A 同一次寫入（tmux 子行程間隔 >30ms 無法保證 10ms，見驗收檔）
    time.sleep(1.5)
    s = screen(tag); still = pcount(s) == 1 and "Interrupted" not in s
    mk = marks(proj)
    keysend(tag, "L:2")   # SA-355 M12：2＝No；FR-316-23，無附文字的 No 與 Esc 相同，中斷回合
    intr, s2 = wait_for(tag, lambda s: "Interrupted" in s, 15)
    time.sleep(3); mk2 = marks(proj); n2 = nreq(tag); finish(tag, d)
    info("4ev", "方向鍵後畫面：" + repr(s[-200:]) + "；2 後：" + repr(s2[s2.find("Do you want"):][:160]))
    check("4", still and not mk[1] and intr and not mk2[1] and n2 == n0,
          "↑ ↓ Alt+x、ESC 與 [A 相隔 10ms：詢問仍在=%s（詢問次數 %d）；Interrupted 未出現=%s；標記=%s；之後 2（No）中斷回合=%s，請求數 %d→%d（應不增），標記=%s" % (
              still, pcount(s), "Interrupted" not in s, mk[1], intr, n0, n2, mk2[1]))
def case_ac5(tag="a5"):
    d, proj, ok = new(tag, delay=3)
    keysend(tag, "L:go", "Enter", 1.0, "L:y")
    up = ok
    up1, _ = wait_for(tag, lambda s: pcount(s) >= 1, 15)
    time.sleep(0.5); tm("send-keys", "-t", tag, "Escape"); time.sleep(2)
    s = screen(tag); mk = marks(proj); n = nreq(tag); finish(tag, d)
    check("5", up1 and not mk[1] and re.search(r"❯\s*y", s) is not None and n == 1,
          "詢問前打 y、出現後 Esc：詢問出現=%s；標記 m1=%s（應無）；輸入列仍有 y=%s；請求數=%d" % (up1, mk[1], re.search(r"❯\s*y", s) is not None, n))
def case_ac6(binp, label, ans):
    tag = "b-%s-%s" % (label, ans)
    OLD = {"y": ["L:y", "Enter"], "n": ["L:n", "Enter"], "bs": ["L:y", "L:n", "BSpace", "Enter"], "bad": ["L:maybe", "Enter"], "ctrlc": ["C-c"], "ctrld": ["C-d"]}
    NEW = {"y": ["L:1"], "n": ["L:2"], "bs": ["L:y", "L:n", "BSpace", "L:1"], "bad": ["L:maybe", "Enter"], "ctrlc": ["C-c"], "ctrld": ["C-d"]}   # SA-355 M12：新執行檔用 1(Yes)／2(No)；y、n 不再作用。基準（修改前）維持原按鍵
    keys = (NEW if label == "n" else OLD)[ans]
    d, proj, ok, up = interrupt_case(tag, binp=binp)
    if not (ok and up): return (tag, "起始失敗")
    keysend(tag, *keys); time.sleep(4)
    s = screen(tag); mk = marks(proj)
    rec = finish(tag, d)
    sig = {"m1": mk[1], "int": "Interrupted" in s, "prompts": pcount(s), "done": "D218-DONE" in s, "req": nreq(tag)}
    if ans == "bad":
        keysend(tag, *(["L:2"] if label == "n" else ["L:n", "Enter"])); wait_for(tag, lambda s: "Interrupted" in s or "D218-DONE" in s, 15); rec = finish(tag, d)
        return (tag, sig, rec)
    return (tag, sig, rec)

def case_ac7(tag="a7"):
    cfg = lambda cap: {"hooks": {"Interrupt": [{"matcher": "*", "hooks": [{"type": "command", "command": "sh %s %s int" % (HOOKSH, cap)}]}],
                                 "Stop": [{"matcher": "*", "hooks": [{"type": "command", "command": "sh %s %s stop" % (HOOKSH, cap)}]}]}}
    d, proj, ok, up = interrupt_case(tag, cfg=cfg)
    if not (ok and up): check("7", False, "起始失敗"); return
    tm("send-keys", "-t", tag, "Escape"); time.sleep(3)
    ints = sorted(glob.glob(d + "/cap/int.*.json")); stops = glob.glob(d + "/cap/stop.*.json")
    p = json.load(open(ints[0])) if ints else {}
    # FR-316-06 → REQ-109 FR-109-04：詢問中的 Esc 用「權限提示中按 Ctrl+C」列（user／permission_denied／terminal）；工作中的 Esc 為 user／stop／terminal（對照）
    wt = "a7w"; d2, proj2, ok2 = new(wt, cfg=cfg, delay=8)
    keysend(wt, "L:go", "Enter"); time.sleep(2); tm("send-keys", "-t", wt, "Escape"); time.sleep(3)
    wints = sorted(glob.glob(d2 + "/cap/int.*.json")); wp = json.load(open(wints[0])) if wints else {}
    finish(wt, d2)
    val = lambda x: (x.get("source"), x.get("reason"), x.get("via"))
    # 對照：正常完成後 Stop 應執行一次
    keysend(tag, "L:next", "Enter"); wait_for(tag, lambda s: "D218-ECHO" in s or "D218-DONE" in s, 15); time.sleep(2)
    stops2 = glob.glob(d + "/cap/stop.*.json"); finish(tag, d)
    check("7", len(ints) == 1 and val(p) == ("user", "permission_denied", "terminal") and val(wp) == ("user", "stop", "terminal") and not stops and len(stops2) == 1,
          "Interrupt 次數=%d（應 1）；詢問中 Esc 的 source／reason／via=%s（應 user、permission_denied、terminal）；工作中 Esc=%s（應 user、stop、terminal）；ESC 後 Stop 次數=%d（應 0）；對照：正常完成後 Stop=%d（應 1）" % (
              len(ints), val(p), val(wp), len(stops), len(stops2)))
def case_ac8(tag="a8"):
    case_ac1(tag="a8", cols=18, rows=8, i="8")

def main():
    jobs = [case_ac1, case_ac2, case_ac2b, case_ac3, case_ac4, case_ac5, case_ac7, case_ac8]
    with ThreadPoolExecutor(8) as ex:
        futs = [ex.submit(j) for j in jobs]
        b_fut = {}
        for lbl, bp in (("n", BINP), ("p", PREV)):
            if not bp: continue
            for a in ("y", "n", "bs", "bad", "ctrlc", "ctrld"):
                b_fut[(lbl, a)] = ex.submit(case_ac6, bp, lbl, a)
        for f in futs: f.result()
        res = {k: f.result() for k, f in b_fut.items()}
    names = {"y": "1 核准（Yes）", "n": "2 拒絕（No）", "bs": "yn＋退格後 1", "bad": "無效答案", "ctrlc": "Ctrl+C", "ctrld": "Ctrl+D"}
    for a in ("y", "n", "bs", "bad", "ctrlc", "ctrld"):
        nv = res.get(("n", a)); pv = res.get(("p", a))
        if nv is None or len(nv) < 3: check("6-" + a, False, "%s 執行失敗" % names[a]); continue
        sn, rec = nv[1], nv[2]
        if isinstance(sn, str): check("6-" + a, False, sn); continue
        base = "新版簽章=%s 終端相同=%s" % (sn, rec and rec["same"])
        if not PREV:
            print("SKIP 6-%s %s" % (a, one("%s：%s；缺少基準執行檔（預設同目錄 <BIN>.prev）或不可執行，無法比對修改前結果" % (names[a], base))), flush=True)
        elif pv is None or len(pv) < 3 or isinstance(pv[1], str):
            check("6-" + a, False, "%s：%s；基準 ommd.prev 無法取得" % (names[a], base))
        else:
            check("6-" + a, sn == pv[1] and bool(rec and rec["same"]), "%s：%s；舊版簽章=%s（應相同）" % (names[a], base, pv[1]))
    if not PREV and not any(str(x).startswith("6-") for x in FAILS):
        print("SKIP 6 AC-316-06 缺少基準執行檔（預設同目錄 <BIN>.prev）或不可執行，未與修改前結果比對（逐項見 6-*）", flush=True)
    else:
        check("6", not any(str(x).startswith("6-") for x in FAILS), "AC-316-06 六種答案與 Ctrl+C／Ctrl+D 的結果與舊版相同，且終端設定還原（逐項見 6-*）")
    print("FAILS:", FAILS, flush=True)
    subprocess.run(["tmux", "-S", SOCK, "kill-server"], stderr=subprocess.DEVNULL)
    shutil.rmtree(os.path.join(ROOT, "_"), True)
    sys.exit(1 if FAILS else 0)
main()
PY
rc=$?
exit $rc
