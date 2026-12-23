#!/usr/bin/env bash
# 驗收腳本 SA-210（補測回合進度列、完成列與建議清單；其餘條件在 SA-210.sh）。
# 依據：docs/requirements/sa/REQ-207-interactive-layout.md 的 FR-207-05、FR-207-06、AC-207-05、AC-207-06、AC-207-11；REQ-249 的 AC-249-04；驗收單 handoff/V0100RC5-SA-210-accept-qa.md（編號 2～10 與單內表格相同）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>。約 80 秒（65 秒、35 秒的回合照實等待）。
# 127.0.0.1 假端點可控制等待、thinking、輸出時間與 token 數；tmux 120x40，每 0.25 秒擷取一次畫面。秒數以整數秒比較：畫面捨去小數，假端點計時含數十毫秒額外時間。秒數判定受負載影響，失敗時在低負載單獨重跑。
set -u; SB=${1:?沙盒}; BIN=$(command -v "${2:-ommd}") || { echo "找不到 ${2:-ommd}"; exit 2; }
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd); cd "$SB" || exit 2
SHELL=/bin/bash exec python3 -I - "$SB" "$BIN" "$HERE" SA-210-turn <<'PY'
import datetime, sys
sys.path.insert(0, sys.argv[3])
from qa_lib import *
os.environ["OMMD_TRUST_WORKSPACE"] = "1"   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
if re.search(r"oh-my-moda-cli 0\.[1-9]\.", VERSION):   # 本檔名不是 backlog 的 ID，整輪回歸在每條線都會跑
    print("SKIP all 本輪功能自 v0.10.0-rc.5 起才有，%s 不適用" % VERSION); finish()
PLAN, EV = {}, {}   # PLAN[tag]：每個帶 tools 的請求依序取一份；EV[tag]：[(事件, 時間)]
def do_POST(self):
    """步驟：("wait",秒)＝送出標頭前等待；("think",秒)；("text",秒,字)；("tool",指令)；("usage",n)；("hold",秒)；("400",)"""
    req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"); tag = self.path.split("/")[1]
    with LOCK: mine = bool(req.get("tools") and PLAN.get(tag)); steps = PLAN[tag].pop(0) if mine else [("text", 0, "STUB-SIDE")]
    ev = (lambda t, n: EV.setdefault(t, []).append((n, time.time()))) if mine else (lambda t, n: EV.setdefault("side-" + t, []).append((n, time.time())))   # 附帶請求不列入回合判定
    ev(tag, "request")
    if steps[0][0] == "400":
        b = json.dumps({"type": "error", "error": {"type": "invalid_request_error", "message": "QA-400-MESSAGE"}}).encode()
        self.send_response(400); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b); return
    if steps[0][0] == "wait": time.sleep(steps.pop(0)[1])
    if not req.get("stream"): return self._json({"id": "m", "type": "message", "role": "assistant", "model": "moda", "content": [{"type": "text", "text": "STUB-SIDE"}], "stop_reason": "end_turn", "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
    self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers(); self.close_connection = True
    def out(t, **d): self.wfile.write(("event: %s\ndata: %s\n\n" % (t, json.dumps(dict(d, type=t)))).encode()); self.wfile.flush()
    def slow(sec, n, f):
        end = time.time() + sec
        for i in range(n): f(i); time.sleep(max(0, (end - time.time()) / (n - i)))
    i, stop = 0, "end_turn"
    try:
        out("message_start", message={"id": "msg_%d" % time.time_ns(), "type": "message", "role": "assistant", "model": "moda", "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}); ev(tag, "first")
        usage = next((s[1] for s in steps if s[0] == "usage"), 5)
        if any(s[0] == "tool" for s in steps): stop = "tool_use"
        for s in steps:
            if s[0] == "think":
                ev(tag, "think0"); out("content_block_start", index=i, content_block={"type": "thinking", "thinking": "", "signature": ""})
                slow(s[1], max(1, int(s[1])), lambda k: out("content_block_delta", index=i, delta={"type": "thinking_delta", "thinking": "step %d. " % k}))
                out("content_block_delta", index=i, delta={"type": "signature_delta", "signature": "qa"}); out("content_block_stop", index=i); ev(tag, "think1"); i += 1
            elif s[0] == "text":
                w = s[2].split(" "); out("content_block_start", index=i, content_block={"type": "text", "text": ""})
                n = max(1, int(s[1] * 2)); body = w + ["w%d" % k for k in range(n - len(w))]
                slow(s[1], n, lambda k: out("content_block_delta", index=i, delta={"type": "text_delta", "text": (" ".join(body) if n == 1 else body[k] + " ")}))
                out("content_block_stop", index=i); i += 1
            elif s[0] == "tool":
                out("content_block_start", index=i, content_block={"type": "tool_use", "id": "toolu_%d" % time.time_ns(), "name": "bash", "input": {}})
                out("content_block_delta", index=i, delta={"type": "input_json_delta", "partial_json": json.dumps({"command": s[1]})}); out("content_block_stop", index=i); i += 1
        out("message_delta", delta={"stop_reason": stop, "stop_sequence": None}, usage={"output_tokens": usage}); ev(tag, "usage")
        time.sleep(sum(s[1] for s in steps if s[0] == "hold")); ev(tag, "end"); out("message_stop")
    except (BrokenPipeError, ConnectionResetError): ev(tag, "closed")
Handler.do_POST = do_POST
SYM = "·✢*✶✻✽"; DUR = r"(?:\d+m )?\d+s"
WAIT = re.compile(r"^[%s] (\S+)…$" % SYM); RUN = re.compile(r"^[%s] (\S+)… \((%s) · ↓ (\d{1,3}|\d+\.\dk) tokens(?: · (thinking|still thinking|thinking more|thinking some more|thought for \d+s))?\)$" % (SYM, DUR))
ANY = re.compile(r"^[%s] \S+…" % SYM); DONE = re.compile(r"^✻ \S+ for (%s) · done (\d{1,2}:\d{2} (?:AM|PM))$" % DUR); LOOSE = re.compile(r"^\W* ?\S+ for (?:\d+m )?\d+s\b|Completed in")
def sec(s): m = re.match(r"(?:(\d+)m )?(\d+)s", s); return int(m[1] or 0) * 60 + int(m[2])
class S:
    def __init__(s, tag, *args, **layers):
        tag = "Q" + tag   # tmux 的 -t 會先比對視窗名前綴：time 會對到 timeout，按鍵送錯會話
        PLAN[tag] = []; s.tag = tag; s.c = Case(tag, **layers); s.c.tui(*args); s.up = s.c.wait(PROMPT, 30); time.sleep(.5)
    def cap(s): return s.c.tm("capture-pane", "-p", "-t", s.tag).split("\n")
    def turn(s, text, *plans, limit=100, typed=None, esc=None, tail=1.5):
        """送出一回合並每 0.25 秒取樣，到假端點結束後 tail 秒為止。typed＝(秒,文字)，esc＝第幾秒按 Esc。"""
        PLAN[s.tag] = list(map(list, plans)); n0 = len(EV.get(s.tag, [])); d0 = len(s.done()); r = type("R", (), {})(); r.samples = []; r.miss = []; r.typed_at = r.over = None
        s.c.tm("send-keys", "-t", s.tag, "-l", text); time.sleep(.3); s.c.tm("send-keys", "-t", s.tag, "Enter"); r.t0 = time.time(); fin = None
        while time.time() < r.t0 + limit:
            now = time.time() - r.t0
            if typed and r.typed_at is None and now >= typed[0]: s.c.tm("send-keys", "-t", s.tag, "-l", typed[1]); r.typed_at = now
            if esc and r.over is None and now >= esc: s.c.tm("send-keys", "-t", s.tag, "Escape"); r.over = time.time(); fin = fin or r.over + 2
            L = s.cap(); now = time.time() - r.t0; r.samples.append((now, next((x.rstrip() for x in L if ANY.match(x)), "")))
            if typed and r.typed_at is not None and now > r.typed_at + .7: r.miss.append(not any(re.match(r"^❯ .*" + re.escape(typed[1]), x) for x in L))
            e = EV.get(s.tag, [])[n0:]
            if fin is None and not PLAN[s.tag] and (any(n == "end" and i == max(j for j, (m, _) in enumerate(e) if m in ("end", "request")) for i, (n, _) in enumerate(e)) or plans[0][0][0] == "400" and e): fin = time.time()
            if fin and time.time() > fin + tail: break
            time.sleep(.25)
        r.ev = [(n, t - r.t0) for n, t in EV.get(s.tag, [])[n0:]]; r.end = max([t for n, t in r.ev if n == "end"] or [0]); r.done = s.done()[d0:]; r.last = r.samples[-1][1]; r.clock = datetime.datetime.fromtimestamp(r.t0 + r.end)
        r.rows = [x for _, x in r.samples if x]; r.run = [(t, RUN.match(x)) for t, x in r.samples if RUN.match(x)]; r.bad = sorted({x for x in r.rows if not RUN.match(x) and not WAIT.match(x)}); return r
    def at(s, r, n): return next((t for m, t in r.ev if m == n), None)
    def hist(s): return s.c.screen()
    def done(s): return [x.rstrip() for x in s.hist().split("\n") if LOOSE.search(x)]
def done_ok(r, want=None):
    """恰一列、格式正確、秒數與實際相差不超過 1、完成時刻相差不超過 1 分鐘。"""
    m = DONE.match(r.done[0]) if len(r.done) == 1 else None
    if not m: return False
    h = [(r.clock + datetime.timedelta(minutes=k)).strftime("%I:%M %p").lstrip("0") for k in (-1, 0, 1)]
    return abs(sec(m[1]) - round(r.end)) <= 1 and m[2] in h
def ds(r): return "實際 %.1f 秒，完成列 %d 列「%s」" % (r.end, len(r.done), " / ".join(r.done))
OUT = []
def add(*a):
    with LOCK: OUT.append(a)
fast = [("text", 0, "FAST-REPLY")]
RUNS = {}
def times():
    s = S("time"); a = [("立即", s.turn("QA-now", fast)), ("3 秒", s.turn("QA-3s", [("text", 3, "R3")])), ("10 秒", s.turn("QA-10s", [("text", 10, "R10")]))]
    for i, (n, r) in enumerate(a): add("2" + "abc"[i], s.up and done_ok(r), "%s的回合：%s" % (n, ds(r))); RUNS["time" + str(i)] = r
def t65():
    s = S("t65"); r = s.turn("QA-65s", [("text", 65, "R65")], typed=(5, "typed-long")); RUNS["t65"] = r
    add("2d", done_ok(r), "65 秒的回合：" + ds(r)); add("2e", "Completed in" not in s.hist(), "畫面與捲動緩衝區沒有 Completed in")
    m = [x[2] for _, x in r.run if sec(x[2]) >= 60]; add("6f", m and all(re.fullmatch(r"\d+m \d+s", x) for x in m), "進度列滿 1 分鐘後的時間寫法：%s" % sorted(set(m)))
    vis("10a", r, "輸出 65 秒期間")
def vis(i, r, who):
    two = any(a and b for a, b in zip(r.miss, r.miss[1:])); live = len(r.miss)
    add(i, live > 10 and not two, "%s輸入的文字保持可見：取樣 %d 次，看不到 %d 次（連續兩次以上才算被蓋掉：%s）" % (who, live, sum(r.miss), "有" if two else "無"))
def tool():
    s = S("tool", "--permission-mode", "bypassPermissions"); r = s.turn("QA-tool", [("tool", "sleep 4"), ("usage", 640)], [("text", 2, "TOOL-DONE")]); RUNS["tool"] = r
    add("3", done_ok(r) and r.end >= 6, "含 sleep 4 工具的回合：" + ds(r))
    gap = [x for t, x in r.samples if s.at(r, "end") + .6 < t < [t for n, t in r.ev if n == "request"][1] - .3]; add("6g", len(gap) > 5 and all(gap), "工具執行中進度列保留：取樣 %d 次，沒有進度列 %d 次；例「%s」" % (len(gap), gap.count(""), gap[len(gap) // 2] if gap else ""))
def esc():
    s = S("esc"); r = s.turn("QA-esc", [("text", 15, "RESC")], esc=3, limit=9); a = s.turn("QA-after", fast)
    add("4a", r.over and not r.done and r.last == "" and done_ok(a), "第 3 秒按 Esc：完成列 %d 列、之後進度列「%s」；對照，下一個正常回合%s" % (len(r.done), r.last, ds(a)))
def e400():
    s = S("e400"); r = s.turn("QA-400", [("400",)], tail=3); h = s.hist(); a = s.turn("QA-after", fast)
    add("4b", "QA-400-MESSAGE" in h and not r.done and r.last == "" and done_ok(a), "API 回 400：畫面有錯誤訊息=%s、完成列 %d 列、請求 %d 次；對照，下一個正常回合%s" % ("QA-400-MESSAGE" in h, len(r.done), len(r.ev), ds(a)))
def off():
    s = S("off", user={"showTurnDuration": False}); r = s.turn("QA-off", [("text", 3, "ROFF")]); ok = "ROFF" in s.hist()
    s2 = S("on", user={"showTurnDuration": True}); r2 = s2.turn("QA-on", fast)
    add("4c", ok and not r.done and r.last == "" and len(r.rows) > 5, "showTurnDuration: false：有回應=%s、完成列 %d 列、進度列照常=%s" % (ok, len(r.done), len(r.rows) > 5)); add("4d", done_ok(r2), "showTurnDuration: true：%s（未設定時見 2a～2d）" % ds(r2))
def sugg():
    s = S("sugg"); bad = lambda: [x.strip() for x in s.hist().split("\n") if re.search(r"Suggestions|^\W*\d+[.)] ", x)]; a = bad(); s.c.tm("send-keys", "-t", s.tag, "Enter"); time.sleep(1.5); b = bad()
    add("5", s.up and not a and not b, "輸入列出現後 %s；按 Enter 後 %s" % (a or "無建議清單", b or "無建議清單"))
def tok():
    s = S("tok"); prev = None
    for i, (n, want) in enumerate(((962, "962"), (1000, "1.0k"), (3240, "3.2k"), (7, "7"))):
        r = s.turn("QA-tok%d" % n, [("wait", 1.5), ("text", 2, "RTOK"), ("usage", n), ("hold", 3)]); u = s.at(r, "usage"); RUNS["tok%d" % i] = r
        early = [x[3] for t, x in r.run if t < u - .1]; late = [x[3] for t, x in r.run if u + .8 < t < r.end]
        add("7" + "abcd"[i], late and set(late) == {want} and early and (prev is None or prev not in early), "假端點回報 %d tokens：之後顯示 %s（預期 %s）；回報之前顯示 %s%s" % (n, sorted(set(late)), want, sorted(set(early)), "" if prev is None else "（上一回合為 %s，不得沿用）" % prev)); prev = want
ORDER = ["thinking", "still thinking", "thinking more", "thinking some more"]
def think(tag, i, wait):
    s = S(tag); r = s.turn("QA-" + tag, ([("wait", wait)] if wait else []) + [("think", 35), ("text", 8, "RTHINK")], typed=(3, "typed-think") if not wait else None); RUNS[tag] = r
    b, e = s.at(r, "think0"), s.at(r, "think1"); first, seq = {}, []
    for t, m in r.run:
        k = m[4]
        if k and (not seq or seq[-1] != k): seq.append(k)
        if k: first.setdefault(k, t - b)
    want = dict(zip(ORDER, (0, 10, 20, 30))); near = all(k in first and abs(first[k] - v) <= 2 for k, v in want.items())
    add(i + "a", near and seq[:4] == ORDER, "%sthinking 35 秒：切換時間（自 thinking 開始）%s；順序 %s" % ("先等 %d 秒，" % wait if wait else "", {k: round(v, 1) for k, v in first.items()}, seq))
    th = [(t, m[4]) for t, m in r.run if m[4] and m[4].startswith("thought")]; ns = {int(re.search(r"\d+", k)[0]) for _, k in th}
    gone = [t for t, m in r.run if th and t > th[-1][0]]
    add(i + "b", th and len(ns) == 1 and abs(ns.pop() - round(e - b)) <= 1 and th[-1][0] - th[0][0] <= 4 and gone and seq[-1].startswith("thought"), "thinking 實際 %.1f 秒；結束後 %.1f 秒出現「%s」、顯示 %.1f 秒後消失，之後進度列仍在=%s" % (e - b, (th[0][0] - e) if th else -1, th[0][1] if th else "無", (th[-1][0] - th[0][0]) if th else -1, bool(gone)))
    if not wait: vis("10b", r, "thinking 期間")
def rows():
    """6：由以上所有回合的取樣判定。"""
    R = {k: r for k, r in RUNS.items()}; bad = {k: r.bad for k, r in R.items() if r.bad}
    add("6b", not bad, "所有回合的進度列都符合格式（取樣 %d 列）；不符：%s" % (sum(len(r.rows) for r in R.values()), bad or "無"))
    early, late = [], []
    for k, r in R.items():
        f = next((t for n, t in r.ev if n == "first"), 0)
        early += [x for t, x in r.samples if x and t < f - .1]; late += [x for t, x in r.samples if x and f + .8 < t < r.end]
    add("6a", len(early) > 20 and all(WAIT.match(x) for x in early), "收到回應前沒有括號：取樣 %d 列，不符 %s；例「%s」" % (len(early), sorted({x for x in early if not WAIT.match(x)})[:3] or "無", early[0] if early else ""))
    add("6c", late and all(RUN.match(x) for x in late), "收到後有時間與 token 數：取樣 %d 列，不符 %s；例「%s」" % (len(late), sorted({x for x in late if not RUN.match(x)})[:3] or "無", late[-1] if late else ""))
    verbs = {k: sorted({x[2:].split("…")[0] for x in r.rows}) for k, r in R.items() if r.rows}; add("6d", all(len(v) == 1 for v in verbs.values()), "同一回合動詞不變：%s" % verbs)
    sy = {k: "".join(sorted({x[0] for x in r.rows})) for k, r in R.items() if len(r.rows) > 30}; add("6e", sy and all(len(v) >= 3 for v in sy.values()), "符號輪替：%s" % sy)
    left = {k: r.last for k, r in R.items() if r.last}; add("6h", not left, "回合結束 1.5 秒後進度列消失：%s" % (left or "全部消失"))
    off = [(k, round(t, 1), m[2]) for k, r in R.items() for t, m in r.run if t < r.end and not -1.3 <= sec(m[2]) - t <= 1]; add("6i", not off, "進度列時間自送出起算，誤差不超過 1 秒（容許取樣延遲 0.3 秒）：不符 %d 筆 %s" % (len(off), off[:4]))
    kk = [x for r in R.values() for x in r.rows if re.search(r"k k tokens", x)]; add("7e", not kk, "沒有 k k tokens：%s" % (kk[:2] or "無"))
print("  負載 %s" % (os.getloadavg(),), flush=True)
CASES = {"think": lambda: think("think", "8", 0), "wthink": lambda: think("wthink", "9", 8), "t65": t65, "times": times, "tok": tok, "tool": tool, "esc": esc, "e400": e400, "off": off, "sugg": sugg}
ONLY = os.environ.get("ONLY", "").split()   # 除錯用：ONLY="esc tok" 只跑指定情境
par([f for k, f in CASES.items() if not ONLY or k in ONLY], 10)
if not ONLY: rows()
print("  結束時負載 %s" % (os.getloadavg(),))
for x in sorted(OUT, key=lambda x: (int(re.match(r"\d+", x[0])[0]), x[0])): check(*x)
finish()
PY
