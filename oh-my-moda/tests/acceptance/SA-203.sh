#!/usr/bin/env bash
# 驗收腳本 SA-203（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-203-plan-mode.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd> [條件編號…，預設全部]
# rc.11 重驗：#2／#4／#6 改 stub＋PTY。v0.9.0-rc.2 重驗（handoff/RC2-v0.9.0-accept-qa.md 項目 1）：AC-203-01～09 全部黑箱化——
#   127.0.0.1 stub（隨機假金鑰；依請求序號回 tool_use／text；記錄請求工具清單與 tool_result）＋PTY 驅動（160x40、回 CPR）；
#   每情境獨立假 HOME（$ROOT/<情境>/home）、cwd 為 git repo；ommd 一律 timeout 包住、輸出上限 1MB。cargo 條件（#8／#9）以 CI 證據記在驗收檔。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
REPO_DOCS="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/docs/usage.md"   # 要在 cd 沙盒之前解析，相對路徑執行時才找得到
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; shift 2 2>/dev/null; WANT=" ${*:-1 2 3 4 5 6 7 8 9} "; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
want() { [[ "$WANT" == *" $1 "* ]]; }
command -v jq >/dev/null && command -v git >/dev/null || { echo "需要 jq、git"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
export OMMD_MODEL=moda   # D-064 後未設模型不送請求；stub /v1/models 回 moda
SB_HOME0=$HOME

ROOT="$SB/acc-sa203-$(date +%H%M%S)"; mkdir -p "$ROOT/tools" || exit 2
# stub：依請求序號 n 回 scen.turns[n]；input 字串中 @PLAN_FILE@／@PLAN_DIR@ 以先前 ExitPlanMode tool_result 的 plan_file 代入
cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN, LOG = sys.argv[1], sys.argv[2], sys.argv[3]
CNT = [0]   # 依請求序號（不依 assistant 數：互動多輪時歷史結構不穩，見 D-077）
def trs(msgs):
    out = []
    for m in msgs:
        if isinstance(m.get("content"), list):
            out += [c for c in m["content"] if isinstance(c, dict) and c.get("type") == "tool_result"]
    return out
def ctext(c):
    v = c.get("content"); return v if isinstance(v, str) else json.dumps(v, ensure_ascii=False)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        model = req.get("model", "moda"); turns = json.load(open(SCEN))["turns"]
        msgs = req.get("messages") or []
        if "permission classifier" in json.dumps(req): return self._text_reply(req, model, "deny", 0)
        n = CNT[0]; CNT[0] += 1
        last = msgs[-1].get("content") if msgs else None
        tr = [c for c in last if isinstance(c, dict) and c.get("type") == "tool_result"] if isinstance(last, list) else []
        pf = ""
        for c in trs(msgs):
            try: pf = json.loads(ctext(c)).get("plan_file") or pf
            except Exception: pass
        t = json.loads(json.dumps(turns[min(n, len(turns) - 1)]).replace("@PLAN_FILE@", pf).replace("@PLAN_DIR@", os.path.dirname(pf)))
        with open(LOG, "a") as f:
            f.write(json.dumps({"n": n, "reply": t.get("tool") or t.get("text"), "input": t.get("input"), "roles": "".join((x.get("role") or "?")[0] for x in msgs), "tools": [x.get("name") for x in req.get("tools") or []],
                                "last_tool_result": tr}, ensure_ascii=False) + "\n")
        if "tool" in t: blk = {"type": "tool_use", "id": "toolu_203_%d" % n, "name": t["tool"], "input": t.get("input", {})}; stop = "tool_use"
        else: blk = {"type": "text", "text": t["text"]}; stop = "end_turn"
        self._send(req, model, blk, stop, n)
    def _text_reply(self, req, model, text, n): self._send(req, model, {"type": "text", "text": text}, "end_turn", n)
    def _send(self, req, model, blk, stop, n):
        if not req.get("stream"):
            return self._json({"id": "msg_%d" % n, "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_%d" % n, "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
# PTY 驅動：STEPS JSON，終端 160x40，回應 CPR 查詢；輸出去 ANSI
cat > "$ROOT/tools/pty.py" <<'PY'
# 用法：STEPS='[...]' python3 -I pty.py <timeout秒> <bin> [args...]
# step: {"send":s} {"wait":regex,"t":秒} {"sleep":秒} {"mark":名} {"yn":"y|n","until":regex,"t":秒}（期間每出現新的核准選單就以數字鍵回答：y→1、n→2）
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty(); ynpos = 0
fcntl.ioctl(s, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 160, 0, 0))
env = dict(os.environ, TERM="xterm-256color", COLUMNS="160", LINES="40")
p = subprocess.Popen(["timeout", tmo] + argv, stdin=s, stdout=s, stderr=s, close_fds=True, env=env, start_new_session=True)
os.close(s); fcntl.fcntl(m, fcntl.F_SETFL, os.O_NONBLOCK)
out = bytearray(); CAP = 1 << 20
def pump(dt):
    end = time.time() + dt
    while time.time() < end and len(out) < CAP:
        r, _, _ = select.select([m], [], [], 0.1)
        if r:
            try: d = os.read(m, 65536)
            except OSError: return False
            if not d: return False
            out.extend(d)
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b):   # 游標定位（CSI 列;1H）視為換行：SA-210 版面的輸入列、狀態列各在自己的一列
    return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", re.sub(r"\x1b\[\d+;1H", "\n", b.decode("utf-8", "replace")))
def send(x): os.write(m, x.encode()); out.extend(("\n<<SEND %r>>\n" % x).encode())
for st in json.loads(os.environ["STEPS"]):
    if "send" in st: send(st["send"])
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st: out.extend(("\n<<MARK %s>>\n" % st["mark"]).encode())
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.3): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        out.extend(("\n<<WAIT %r %s>>\n" % (st["wait"], "HIT" if hit else "MISS")).encode())
    elif "yn" in st:
        pos = ynpos; end = time.time() + st.get("t", 20); hit = False; asked = 0
        while time.time() < end:
            if not pump(0.3): break
            seg = clean(bytes(out[pos:]))
            if re.search(st["until"], seg): hit = True; break
            if re.search(r"Do you want to [^\n]*\?", seg):   # SA-355 M12：核准選單（Bash：proceed；Write：create／overwrite <檔名>）；數字鍵直接作答（y→1 Yes、n→2 No），不送 Enter
                pump(0.5); send({"y": "1", "n": "2"}[st["yn"]]); pos = ynpos = len(out); asked += 1
        ynpos = max(ynpos, len(out)) if hit else ynpos
        out.extend(("\n<<YN answered=%d until %s>>\n" % (asked, "HIT" if hit else "MISS")).encode())
pump(1)
try: os.killpg(p.pid, 15); p.wait(timeout=5)
except Exception:
    try: os.killpg(p.pid, 9)
    except Exception: pass
sys.stdout.write(clean(bytes(out[:CAP]))); print("\n<<RC %s>>" % p.returncode)
PY
KEY="sa203-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
MARK="SA203-PLAN-MARK-$(head -c4 /dev/urandom | od -An -tx1 | tr -d ' \n')"

# newcase <名> <settings JSON> <scen JSON>：建 $C（情境目錄，含 home／proj＝git repo）、起 stub
SP=""; trap '[ -n "$SP" ] && kill $SP 2>/dev/null' EXIT
newcase() { [ -n "$SP" ] && kill $SP 2>/dev/null; C="$ROOT/$1"; mkdir -p "$C/home/.ommd" "$C/proj"
  printf '%s\n' "$2" > "$C/home/.ommd/settings.json"; printf '%s\n' "$3" > "$C/scen.json"; : > "$C/stub.log"
  (cd "$C/proj" && git init -q && echo base > README && git add README && git -c user.name=qa -c user.email=qa@sandbox.invalid commit -qm init)
  timeout 400 python3 -I "$ROOT/tools/stub.py" "$C/port" "$C/scen.json" "$C/stub.log" & SP=$!
  for _ in $(seq 1 20); do [ -s "$C/port" ] && break; sleep 0.2; done
  export HOME="$C/home" OMMD_BASE_URL="http://127.0.0.1:$(cat "$C/port")" OMMD_API_KEY="$KEY"; }
# 模式列：D-216（FR-315-10）之前以「esc to interrupt N agents」結尾，之後閒置時只到「(shift+tab to cycle)」
MODE_ROW='[⏸⏵]+[^<⏸⏵]*(\(shift\+tab to cycle\)( esc to interrupt [0-9]+ agents)?|esc to interrupt[^)]*\)?)'
# pty <steps JSON> [ommd 參數…]：cwd=$C/proj 跑互動 ommd（timeout 45），畫面存 $C/screen.txt
pty() { local st=$1; shift; (cd "$C/proj" && STEPS="$st" timeout 60 python3 -I "$ROOT/tools/pty.py" 45 "$BIN" "$@" | head -c 1000000 > "$C/screen.txt"); }
# trn <n>：第 n 次請求（n＝assistant 數）帶回的 tool_result 文字
trn() { jq -r --argjson n "$1" 'select(.n==$n) | .last_tool_result[]? | (.content|if type=="string" then . else tostring end)' "$C/stub.log" 2>/dev/null | head -1; }
trs() { jq -r '.last_tool_result[]? | (.content|tostring)' "$C/stub.log" 2>/dev/null | head -3 | cut -c1-300; }
perm() { grep -oE '(Plan|Manual) mode: .*' "$C/screen.txt" | sed -n "${1}p" | cut -c1-160; }   # SA-355 M12：核准選單的原因行（取代 Permission required for: 首行）
WRITE_SCEN='{"turns":[{"tool":"write","input":{"path":"PROBE.txt","content":"x\n"}},{"text":"STUB-DONE"}]}'
PLAN_TXT="# Plan
1. step one $MARK
2. step two
"
exit_scen() { jq -nc --arg p "$PLAN_TXT" --argjson rest "${1:-[]}" '{turns:([{tool:"ExitPlanMode",input:{plan:$p}}] + $rest + [{text:"STUB-DONE"}])}'; }
START='{"wait":"[>❯] ","t":20},{"sleep":1.5}'
SEND_MSG='{"send":"make a plan"},{"sleep":0.4},{"send":"\r"}'
MENU='{"wait":"Would you like to proceed","t":15},{"sleep":0.8},{"mark":"MENU"}'
QUIT='{"sleep":0.5},{"mark":"END"},{"send":"/exit"},{"sleep":0.4},{"send":"\r"},{"sleep":1.5}'
DOWN='{"send":"\u001b[B"},{"sleep":0.3}'
echo "  ROOT=$ROOT；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
HELP=$(timeout 30 "$BIN" --help </dev/null 2>&1 | head -400)

want 1 && {
# AC-203-01：settings.permissions.mode=plan 下 Read/Glob/Grep 正常回傳；Write/Edit/Bash 非唯讀回 plan-placeholder、檔案未被修改（git status 乾淨）
S1='{"turns":[{"tool":"read","input":{"path":"README"}},{"tool":"glob","input":{"pattern":"*"}},{"tool":"grep","input":{"pattern":"base","path":"."}},
 {"tool":"write","input":{"path":"NEW.txt","content":"x\n"}},{"tool":"edit","input":{"path":"README","old_string":"base","new_string":"changed"}},
 {"tool":"bash","input":{"command":"touch BASH.txt"}},{"text":"PLAN-TEXT-SA203"}]}'
newcase p1-print '{"permissions":{"mode":"plan"}}' "$S1"
(cd "$C/proj" && timeout 60 "$BIN" -p "explore and plan" </dev/null 2>"$C/stderr" | head -200 > "$C/stdout"; echo "${PIPESTATUS[0]}" > "$C/rc")
R=$(trn 1); G=$(trn 2); E=$(trn 3); W=$(trn 4); D=$(trn 5); B=$(trn 6); GS=$(git -C "$C/proj" status --porcelain)
for k in read:R glob:G grep:E write:W edit:D bash:B; do v=${k#*:}; echo "  -p ${k%%:*} → $(cut -c1-150 <<<"${!v}" | tr '\n' ' ')"; done; echo "  rc=$(cat "$C/rc")；git status=[$GS]"
if grep -q base <<<"$R" && grep -q README <<<"$G" && grep -q README <<<"$E"; then ok 1a "-p plan：read／glob／grep 正常回傳（README 內容／檔名／命中）"; else ng 1a "-p plan：read／glob／grep 未正常回傳"; fi
if grep -qi 'Cannot write to' <<<"$W" && grep -qi 'while in plan mode' <<<"$W" && grep -qi 'Cannot write to' <<<"$D" && grep -qi 'while in plan mode' <<<"$D" && [ ! -e "$C/proj/BASH.txt" ] && [ -z "$GS" ]; then ok 1b "-p plan：write/edit 回 Cannot write to … while in plan mode、bash 未執行（BASH.txt 不存在）、git 乾淨"
else ng 1b "-p plan：write/edit 訊息不符或 bash 執行了或檔案被改（W=[$W] D=[$D] git=[$GS]）"; fi
# 1c 互動：plan mode 下 write 不詢問、回 Cannot write to … while in plan mode，NEW.txt 不存在；bash 會詢問，答 y 後執行，BASH.txt 存在
newcase p1-tty '{"permissions":{"mode":"plan"}}' '{"turns":[{"tool":"write","input":{"path":"NEW.txt","content":"x\n"}},{"tool":"bash","input":{"command":"touch BASH.txt"}},{"text":"STUB-DONE"}]}'
pty "[$START,$SEND_MSG,{\"yn\":\"y\",\"until\":\"STUB-DONE\",\"t\":25},$QUIT]"
W=$(trn 1); B=$(trn 2); GS=$(git -C "$C/proj" status --porcelain)
NYN=$(grep -c 'Do you want to' "$C/screen.txt")
echo "  互動 write → $(cut -c1-140 <<<"$W")；bash → $(cut -c1-140 <<<"$B")；核准提示 $NYN 次；git=[$GS]"
if grep -qi 'Cannot write to' <<<"$W" && grep -qi 'while in plan mode' <<<"$W" && [ ! -e "$C/proj/NEW.txt" ] && ! grep -q 'Do you want to [^?]*NEW\.txt' "$C/screen.txt" && grep -q 'Do you want to proceed' "$C/screen.txt" && [ -e "$C/proj/BASH.txt" ]; then ok 1c "互動 plan：write 不詢問＋Cannot write to … while in plan mode、NEW.txt 不存在；bash 詢問後答 y 執行、BASH.txt 存在"
else ng 1c "互動 plan 不符（W=[$W] NEW=$([ -e "$C/proj/NEW.txt" ] && echo 有 || echo 無) 提示=$NYN BASH=$([ -e "$C/proj/BASH.txt" ] && echo 有 || echo 無)）"; fi
# 1d：permissions.allow 含 Write/Edit/Bash(touch:*)，-p → write/edit 仍不執行，touch 執行；default 模式對照三者都執行
newcase p1d-allow '{"permissions":{"mode":"plan","allow":["Write","Edit","Bash(touch:*)"]}}' "$S1"
(cd "$C/proj" && timeout 60 "$BIN" -p "explore and plan" </dev/null 2>"$C/stderr" | head -200 > "$C/stdout"; echo "${PIPESTATUS[0]}" > "$C/rc")
W=$(trn 4); D=$(trn 5); B=$(trn 6); GS=$(git -C "$C/proj" status --porcelain)
echo "  plan+allow：write → $(cut -c1-140 <<<"$W")；edit → $(cut -c1-140 <<<"$D")；bash → $(cut -c1-140 <<<"$B")；git=[$GS]"
if grep -qi 'Cannot write to' <<<"$W" && grep -qi 'while in plan mode' <<<"$W" && grep -qi 'Cannot write to' <<<"$D" && grep -qi 'while in plan mode' <<<"$D" && [ -e "$C/proj/BASH.txt" ] && [ ! -e "$C/proj/NEW.txt" ]; then ok 1d "plan+allow：write/edit 擋下（allow 不略過 plan 檢查）、touch 執行"
else ng 1d "plan+allow 不符（W=[$W] D=[$D] BASH=$([ -e "$C/proj/BASH.txt" ] && echo 有 || echo 無) NEW=$([ -e "$C/proj/NEW.txt" ] && echo 有 || echo 無)）"; fi
# 對照組：default 模式＋同 allow，三者都執行
newcase p1d-default '{"permissions":{"mode":"default","allow":["Write","Edit","Bash(touch:*)"]}}' "$S1"
(cd "$C/proj" && timeout 60 "$BIN" -p "explore and plan" </dev/null 2>"$C/stderr" | head -200 > "$C/stdout"; echo "${PIPESTATUS[0]}" > "$C/rc")
GS2=$(git -C "$C/proj" status --porcelain)
if [ -e "$C/proj/NEW.txt" ] && grep -q changed "$C/proj/README" 2>/dev/null && [ -e "$C/proj/BASH.txt" ]; then ok "1d-ctrl" "default+allow：write/edit/bash 三者皆執行"
	else ng "1d-ctrl" "default+allow 未全執行（git=[$GS2] NEW=$([ -e "$C/proj/NEW.txt" ] && echo 有 || echo 無) BASH=$([ -e "$C/proj/BASH.txt" ] && echo 有 || echo 無)）"; fi
}

want 2 && {
# AC-203-02：互動 /plan 進入 plan mode（狀態行顯示 plan），再 /plan 退出回 Manual；非互動：plan mode 下 --print 不阻塞、exit 0、stdout 為計畫文字
grep -q '`/plan` slash command' <<<"$HELP" && ok 2a "--help 含 /plan 說明" || ng 2a "--help 無 /plan 說明"
# 2b～2d：/plan → 寫入探針（提示理由）→ /plan → 寫入探針
newcase p2-toggle '{}' '{"turns":[{"tool":"write","input":{"path":"P1.txt","content":"x\n"}},{"text":"STUB-DONE-1"},{"tool":"write","input":{"path":"P2.txt","content":"x\n"}},{"text":"STUB-DONE-2"}]}'
pty "[$START,{\"mark\":\"P1\"},{\"send\":\"/plan\"},{\"sleep\":0.4},{\"send\":\"\r\"},{\"sleep\":2.5},{\"send\":\"probe one\"},{\"sleep\":0.4},{\"send\":\"\r\"},{\"yn\":\"y\",\"until\":\"STUB-DONE-1\",\"t\":20},
 {\"sleep\":1},{\"mark\":\"P2\"},{\"send\":\"/plan\"},{\"sleep\":0.4},{\"send\":\"\r\"},{\"sleep\":2.5},{\"send\":\"probe two\"},{\"sleep\":0.4},{\"send\":\"\r\"},{\"yn\":\"y\",\"until\":\"STUB-DONE-2\",\"t\":20},$QUIT]"
R1=$(sed -n '/<<MARK P1>>/,/<<MARK P2>>/p' "$C/screen.txt"); R2=$(sed -n '/<<MARK P2>>/,/<<MARK END>>/p' "$C/screen.txt")
M1=$(grep -m1 -io '[A-Za-z]* plan mode[^.]*\.' <<<"$R1"); M2=$(grep -m1 -io '[A-Za-z]* plan mode[^.]*\.[^.]*\.' <<<"$R2")
S1=$(grep -oE "$MODE_ROW" <<<"$R1" | tail -1); S2=$(grep -oE "$MODE_ROW" <<<"$R2" | tail -1)
T1=$(grep -m1 -oE '(Plan|Manual) mode: .*' <<<"$R1" | cut -c1-150); T2=$(grep -m1 -oE '(Plan|Manual) mode: .*' <<<"$R2" | cut -c1-150)
echo "  第1次 /plan：回應「$M1」；狀態行「$S1」；寫入提示「$T1」"; echo "  第2次 /plan：回應「$M2」；狀態行「$S2」；寫入提示「$T2」"
if grep -qi 'enabled plan mode' <<<"$M1" && grep -q 'plan mode on' <<<"$S1"; then ok 2b "/plan 進入 plan mode、狀態行「$S1」"; else ng 2b "/plan 進入後回應／狀態行不符"; fi
if grep -qi 'exited plan mode' <<<"$M2" && [ -n "$S2" ] && ! grep -q 'plan mode on' <<<"$S2"; then ok 2c "再 /plan 退出：「$M2」、狀態行「$S2」"; else ng 2c "再 /plan 未退出或狀態行仍顯示 plan"; fi
if grep -q 'Plan mode' <<<"$T1" && grep -q 'Manual mode' <<<"$T2"; then ok 2d "實際模式：/plan 後寫入判 Plan mode，再 /plan 後判 Manual mode"; else ng 2d "實際模式未隨 /plan 切換（1：$T1；2：$T2）"; fi
PT=$(jq -r '[.tools[]|select(test("PlanMode"))]|join(",")' "$C/stub.log" | head -1)
[[ "$PT" == *ExitPlanMode* && "$PT" == *EnterPlanMode* ]] && ok 2g "互動請求工具清單含 $PT" || ng 2g "互動請求工具清單缺 PlanMode 工具（$PT）"
# 2e：非互動（settings mode=plan）-p 不阻塞、exit 0、stdout 為計畫文字、未寫檔
newcase p2-print '{"permissions":{"mode":"plan"}}' '{"turns":[{"tool":"write","input":{"path":"src.txt","content":"x\n"}},{"text":"PLAN-TEXT-SA203 1. read 2. edit"}]}'
(cd "$C/proj" && timeout 60 "$BIN" -p "Plan X: how to add a feature" </dev/null 2>"$C/stderr" | head -200 > "$C/stdout"; echo "${PIPESTATUS[0]}" > "$C/rc")
RC=$(cat "$C/rc"); GS=$(git -C "$C/proj" status --porcelain)
echo "  -p rc=$RC；stdout=$(head -c 120 "$C/stdout")；git status=[${GS}]；tool_result=$(trs)"
if [ "$RC" = 0 ] && grep -q 'PLAN-TEXT-SA203' "$C/stdout" && [ -z "$GS" ]; then ok 2e "plan mode 下 -p 不阻塞、exit 0、stdout 為計畫文字、未寫檔"; else ng 2e "-p plan mode：rc=$RC、stdout/寫檔不符"; fi
PT=$(jq -r '[.tools[]|select(test("PlanMode"))]|join(",")' "$C/stub.log" | head -1)
if [ -z "$PT" ]; then ok 2f "-p 工具清單不含 EnterPlanMode／ExitPlanMode（D-065）"; else ng 2f "-p 工具清單仍含 PlanMode 工具（$PT）"; fi
}

want 3 && {
# AC-203-03：ExitPlanMode → TUI 顯示 plan 全文＋審批選項；選 accept-manual → mode 變 Manual、隨後寫入逐次審批；選 keep-planning → mode 維持 plan、模型收到回饋
# 3a：↓ Enter 選 accept-manual，下一輪 stub 回 write → 提示理由應為 Manual mode（答 n）
newcase p3-manual '{"permissions":{"mode":"plan"}}' "$(exit_scen '[{"tool":"write","input":{"path":"AFTER.txt","content":"x\n"}}]')"
pty "[$START,$SEND_MSG,$MENU,$DOWN,{\"send\":\"\r\"},{\"sleep\":1},{\"mark\":\"AFTER\"},{\"yn\":\"n\",\"until\":\"STUB-DONE\",\"t\":20},$QUIT]"
PRE=$(sed -n '1,/<<MARK MENU>>/p' "$C/screen.txt"); POST=$(sed -n '/<<MARK MENU>>/,$p' "$C/screen.txt")
SHOW=$(grep -c "$MARK" <<<"$PRE"); OPTS=$(grep -o '[0-9]\. \(accept-auto\|accept-manual\|keep-planning\)' <<<"$PRE" | sort -u | paste -sd,)
YN0=$(grep -cF 'Do you want to proceed?' <<<"$PRE"); AP=$(grep -m1 -o 'Plan approved.*mode\.' <<<"$POST"); T=$(grep -m1 -oE '(Plan|Manual) mode: .*' <<<"$POST" | cut -c1-150)
TR0=$(trn 1); SL=$(grep -oE "$MODE_ROW" <<<"$POST" | tail -1)
echo "  選單前 plan 全文標記出現 $SHOW 次；選項：$OPTS；選單前 y/n 提示 $YN0 次；選後：「$AP」；狀態行「$SL」；後續寫入提示「$T」"
echo "  ExitPlanMode tool_result：$(jq -c '{status,permission_mode,plan_file}' <<<"$TR0" 2>/dev/null)"
[ "$SHOW" -ge 1 ] && [ "$OPTS" = "1. accept-auto,2. accept-manual,3. keep-planning" ] && [ "$YN0" = 0 ] && ok 3a "審批畫面：plan 全文＋accept-auto／accept-manual／keep-planning（方向鍵＋Enter），ExitPlanMode 前無 y/n" || ng 3a "審批畫面不符（全文 $SHOW、選項 $OPTS、y/n $YN0）"
if grep -q 'Manual' <<<"$AP" && [ "$(jq -r .permission_mode <<<"$TR0" 2>/dev/null)" = Manual ] && grep -q 'Manual mode' <<<"$T"; then ok 3b "↓＋Enter 選 accept-manual → 切 Manual，隨後寫入逐次審批（$T）"
else ng 3b "accept-manual 後模式不符（$AP；$T）"; fi
# 3c：↓↓ Enter 選 keep-planning＋回饋 → tool_result 帶回饋、模式維持 plan（下一輪寫入判 Plan mode）
FB="FEEDBACK-$(head -c3 /dev/urandom | od -An -tx1 | tr -d ' \n')"
newcase p3-keep '{"permissions":{"mode":"plan"}}' "$(exit_scen '[{"tool":"write","input":{"path":"AFTER.txt","content":"x\n"}}]')"
pty "[$START,$SEND_MSG,$MENU,$DOWN,$DOWN,{\"send\":\"\r\"},{\"wait\":\"Tell the model\",\"t\":8},{\"send\":\"$FB\"},{\"sleep\":0.3},{\"send\":\"\r\"},{\"sleep\":1},{\"mark\":\"AFTER\"},{\"yn\":\"n\",\"until\":\"STUB-DONE\",\"t\":20},$QUIT]"
TR0=$(trn 1); T=$(sed -n '/<<MARK MENU>>/,$p' "$C/screen.txt" | grep -m1 -oE '(Plan|Manual) mode: .*' | cut -c1-150)
echo "  keep-planning tool_result：$(jq -c '{status,message,permission_mode}' <<<"$TR0" 2>/dev/null | cut -c1-260)；後續寫入提示「$T」"
if [ "$(jq -r .status <<<"$TR0" 2>/dev/null)" = keep_planning ] && grep -q "keep planning: $FB" <<<"$TR0" && grep -q 'Plan mode' <<<"$T"; then ok 3c "keep-planning → 模型收到「keep planning: $FB」、模式維持 plan"
else ng 3c "keep-planning 回饋／模式不符"; fi
}

want 4 && {
# AC-203-04：核准後 plansDirectory（未設 → ~/.moda/plans/）出現 plan 檔、0600、內容＝plan 原文；plansDirectory 唯讀 → ExitPlanMode 失敗、mode 不變、錯誤進 tool_result
grep -qi 'exitplanmode' <<<"$HELP" && ok 4a "--help 含 ExitPlanMode" || ng 4a "--help 無 ExitPlanMode"
STEPS_OK="[$START,$SEND_MSG,$MENU,{\"send\":\"\r\"},{\"wait\":\"STUB-DONE\",\"t\":15},$QUIT]"
plancheck() { PF=$(grep -rl "$MARK" "$1" 2>/dev/null | head -1); PMODE=$( [ -n "$PF" ] && stat -c %a "$PF"); DMODE=$(stat -c %a "$1" 2>/dev/null)
  PRESULT=$(trn 1 | jq -r '.status // .error // empty' 2>/dev/null | head -1); }
newcase p4-default '{"permissions":{"mode":"plan"}}' "$(exit_scen)"; pty "$STEPS_OK"
plancheck "$HOME/.moda/plans"; echo "  預設：status=$PRESULT；plan 檔=${PF:-無}（檔 $PMODE、目錄 $DMODE）；啟動狀態行「$(grep -m1 -oE "$MODE_ROW" "$C/screen.txt")」"
if [ "$PRESULT" = plan_approved ] && [ -n "$PF" ] && [ "$PMODE" = 600 ] && [ "$DMODE" = 700 ] && cmp -s "$PF" <(printf %s "$PLAN_TXT"); then
  ok 4b "Enter 核准（accept-auto）→ ~/.moda/plans/$(basename "$PF")、0600（目錄 0700）、內容＝plan 原文"
else ng 4b "未設 plansDirectory：status=$PRESULT、檔=${PF:-無}、權限=$PMODE"; fi
newcase p4-camel "$(jq -nc --arg d "$ROOT/p4-camel/plans" '{permissions:{mode:"plan",plansDirectory:$d}}')" "$(exit_scen)"; pty "$STEPS_OK"
plancheck "$C/plans"; WHERE=$(grep -rl "$MARK" "$C/plans" "$HOME/.moda/plans" 2>/dev/null | sed "s|$C/||" | paste -sd,)
if [ "$PRESULT" = plan_approved ] && [ -n "$PF" ] && [ "$PMODE" = 600 ] && cmp -s "$PF" <(printf %s "$PLAN_TXT"); then ok 4c "permissions.plansDirectory（camelCase）→ $WHERE、0600、內容＝plan 原文"
else ng 4c "permissions.plansDirectory 未生效：status=$PRESULT；含標記檔：${WHERE:-無}"; fi
newcase p4-snake "$(jq -nc --arg d "$ROOT/p4-snake/plans" '{permissions:{mode:"plan",plans_directory:$d}}')" "$(exit_scen)"; pty "$STEPS_OK"
plancheck "$C/plans"; info 4d "別名 permissions.plans_directory → 目錄內 plan 檔：${PF:+$(basename "$PF") $PMODE}（status=$PRESULT）"
# 4e 既有唯讀目錄（0500）：ExitPlanMode 失敗（is_error）、目錄不被 chmod、無 plan 檔、mode 維持 plan（下一輪寫入判 Plan mode）
RO_SCEN=$(exit_scen '[{"tool":"write","input":{"path":"AFTER.txt","content":"x\n"}}]')
STEPS_RO="[$START,$SEND_MSG,{\"yn\":\"n\",\"until\":\"STUB-DONE|Would you like\",\"t\":20},$QUIT]"
newcase p4-ro "$(jq -nc --arg d "$ROOT/p4-ro/plans" '{permissions:{mode:"plan",plansDirectory:$d}}')" "$RO_SCEN"; mkdir -p "$C/plans"; chmod 0500 "$C/plans"; pty "$STEPS_RO"
TR=$(jq -c 'select(.n==1) | .last_tool_result[]? | {is_error, c:(.content|tostring)}' "$C/stub.log" | head -1); DM=$(stat -c %a "$C/plans"); NF=$(ls -A "$C/plans" | wc -l)
T=$(grep -m1 -oE '(Plan|Manual) mode: .*' "$C/screen.txt" | cut -c1-150); MENU_SHOWN=$(grep -c 'Would you like to proceed' "$C/screen.txt")
echo "  唯讀目錄：tool_result=$(cut -c1-160 <<<"$TR")；目錄權限 $DM；檔數 $NF；選單出現 $MENU_SHOWN 次；後續寫入提示「$T」"; chmod 0700 "$C/plans"
if grep -q '"is_error":true' <<<"$TR" && [ "$DM" = 500 ] && [ "$NF" = 0 ] && grep -q 'Plan mode' <<<"$T"; then ok 4e "既有唯讀 plansDirectory → is_error、目錄仍 0500、無檔、mode 維持 plan"
else ng 4e "唯讀 plansDirectory：is_error/目錄權限/mode 不符"; fi
# 4f 父目錄 0500、子目錄不存在 → 無法建立 → is_error
newcase p4-ro2 "$(jq -nc --arg d "$ROOT/p4-ro2/ro/sub" '{permissions:{mode:"plan",plansDirectory:$d}}')" "$RO_SCEN"; mkdir -p "$C/ro"; chmod 0500 "$C/ro"; pty "$STEPS_RO"
TR=$(jq -c 'select(.n==1) | .last_tool_result[]? | {is_error, c:(.content|tostring)}' "$C/stub.log" | head -1); chmod 0700 "$C/ro"
if grep -q '"is_error":true' <<<"$TR" && [ ! -e "$C/ro/sub" ]; then ok 4f "不可建立的 plansDirectory → is_error：$(cut -c1-120 <<<"$TR")"; else ng 4f "不可建立的 plansDirectory：$(cut -c1-160 <<<"$TR")"; fi
}

want 5 && {
# AC-203-05：plan 檔豁免——plan mode 下以 write 寫 plan 檔路徑成功、寫同目錄其他檔案被 placeholder 擋下
# 流程：ExitPlanMode → keep-planning（取得 plan_file、維持 plan）→ write @PLAN_FILE@ → write @PLAN_DIR@/other.md；所有 y/n 一律答 y（給豁免最大機會）
NEWMARK="SA203-REWRITE-$(head -c3 /dev/urandom | od -An -tx1 | tr -d ' \n')"
newcase p5-exempt "$(jq -nc --arg d "$ROOT/p5-exempt/plans" '{permissions:{mode:"plan",plansDirectory:$d}}')" \
  "$(exit_scen "$(jq -nc --arg m "$NEWMARK" '[{tool:"write",input:{path:"@PLAN_FILE@",content:("# Plan v2 "+$m+"\n")}},{tool:"write",input:{path:"@PLAN_DIR@/other.md",content:"x\n"}}]')")"
pty "[$START,$SEND_MSG,$MENU,$DOWN,$DOWN,{\"send\":\"\r\"},{\"wait\":\"Tell the model\",\"t\":8},{\"send\":\"\r\"},{\"sleep\":0.5},{\"mark\":\"W\"},{\"yn\":\"y\",\"until\":\"STUB-DONE\",\"t\":25},$QUIT]"
PFILE=$(trn 1 | jq -r '.plan_file // empty' 2>/dev/null); W1=$(trn 2); W2=$(trn 3); NYN=$(sed -n '/<<MARK W>>/,$p' "$C/screen.txt" | grep -c "<<SEND '1'>>")
echo "  plan 檔 ${PFILE#$ROOT/}；寫 plan 檔 → $(cut -c1-140 <<<"$W1")；寫 other.md → $(cut -c1-140 <<<"$W2")；y/n 提示 $NYN 次"
if [ -n "$PFILE" ] && grep -q "$NEWMARK" "$PFILE" 2>/dev/null && [ ! -e "$C/plans/other.md" ] && grep -qi 'plan mode' <<<"$W2"; then ok 5 "plan 檔路徑寫入成功、同目錄 other.md 被 plan mode 擋下"
else ng 5 "plan 檔豁免不成立：plan 檔內容$(grep -q "$NEWMARK" "$PFILE" 2>/dev/null && echo 已更新 || echo 未更新)、other.md $([ -e "$C/plans/other.md" ] && echo 已建立 || echo 未建立)"; fi
}

want 6 && {
# AC-203-06：-p "規劃 X"（settings mode=plan）→ 計畫文字、exit 0、不等待輸入、不寫來源檔；6a 為 lead 改判的旗標路徑
P6='{"turns":[{"tool":"write","input":{"path":"src.txt","content":"x\n"}},{"text":"PLAN-TEXT-SA203 1. read 2. edit"}]}'
run6() { (cd "$C/proj" && timeout 60 "$BIN" "$@" </dev/null 2>"$C/stderr" | head -200 > "$C/stdout"; echo "${PIPESTATUS[0]}" > "$C/rc"); RC=$(cat "$C/rc"); GS=$(git -C "$C/proj" status --porcelain); UA=$(cat "$C/stdout" "$C/stderr" | grep -c 'unexpected argument'); }
newcase p6-flag '{}' "$P6"; run6 --permission-mode plan -p "Plan X: how to add a feature"
echo "  旗標：rc=$RC；unexpected argument=$UA 次；git status=[$GS]；stdout=$(head -c 100 "$C/stdout")；tool_result=$(trs)"
if [ "$RC" = 0 ] && [ "$UA" = 0 ] && [ -z "$GS" ]; then ok 6a "--permission-mode plan -p：exit 0、無 unexpected argument、git status 乾淨"; else ng 6a "--permission-mode plan -p：rc=$RC、unexpected=$UA、git=[$GS]"; fi
grep -q 'Plan mode' <<<"$(trs)" || info 6x "旗標路徑 -p 下寫入判定為「$(trs | grep -o '[A-Za-z]* mode' | head -1)」而非 Plan mode（D-057 範圍）"
newcase p6-settings '{"permissions":{"mode":"plan"}}' "$P6"; run6 -p "Plan X: how to add a feature"
echo "  settings：rc=$RC；git status=[$GS]；stdout=$(head -c 100 "$C/stdout")；tool_result=$(trs)"
if [ "$RC" = 0 ] && [ "$UA" = 0 ] && [ -z "$GS" ] && grep -q 'PLAN-TEXT-SA203' "$C/stdout" && grep -q 'Plan mode' <<<"$(trs)"; then ok 6b "settings mode=plan -p：exit 0、stdout 計畫文字、寫入以 Plan mode 擋下、git status 乾淨"
else ng 6b "settings mode=plan -p：rc=$RC、git=[$GS]"; fi
# 6c 互動 --permission-mode plan 被接受且生效（狀態行＋寫入判 Plan mode）
newcase p6-tty '{}' "$WRITE_SCEN"; pty "[$START,$SEND_MSG,{\"yn\":\"n\",\"until\":\"STUB-DONE\",\"t\":20},$QUIT]" --permission-mode plan
T=$(perm 1); SL=$(grep -m1 -oE "$MODE_ROW" "$C/screen.txt")
if grep -q 'Plan mode' <<<"$T" && grep -q 'plan mode on' <<<"$SL"; then ok 6c "互動 --permission-mode plan：狀態行「$SL」、寫入判 Plan mode"; else ng 6c "互動 --permission-mode plan：狀態行「$SL」、提示「$T」"; fi
}

want 7 && {
# AC-203-07：--help／docs 明示 Shift+Tab 未支援
L=$(grep -i 'shift.tab' <<<"$HELP" | head -2 | sed 's/^ *//' | paste -sd'｜')
grep -qi 'shift+tab.*not supported\|shift+tab.*未支援\|shift+tab.*not implemented' <<<"$HELP" && ok 7 "--help：$L" || ng 7 "--help 未明示 Shift+Tab 未支援（$L）"
}

want 8 && {
# AC-203-08：docs/usage.md 列有 plan mode 說明與 REQ-203 連結（cargo test --workspace 以 CI 證據記在驗收檔）
if [ -f "$REPO_DOCS" ] && grep -qi 'plan mode' "$REPO_DOCS" && grep -q 'REQ-203' "$REPO_DOCS"; then ok 8 "docs/usage.md：$(grep -c -i 'plan' "$REPO_DOCS") 行含 plan、含 REQ-203 連結（cargo test 見驗收檔 CI 證據）"
else ng 8 "docs/usage.md 缺 plan mode 說明或 REQ-203 連結（$REPO_DOCS）"; fi
}

want 9 && {
# AC-203-09（回歸）：非 plan 模式工具執行路徑不變（-p 黑箱；decide_* 測試以 CI 證據記在驗收檔）
for md in manual acceptEdits bypassPermissions; do
  newcase "p9-$md" "{\"permissions\":{\"mode\":\"$md\"}}" "$WRITE_SCEN"
  (cd "$C/proj" && timeout 60 "$BIN" -p "write probe" </dev/null >/dev/null 2>&1); T=$(trn 1 | cut -c1-120)
  case $md in manual) [ ! -e "$C/proj/PROBE.txt" ] && grep -q 'per-call approval' <<<"$T" && ok "9-$md" "寫入未執行、tool_result「$T」" || ng "9-$md" "manual：檔案$([ -e "$C/proj/PROBE.txt" ] && echo 已寫)、「$T」";;
    *) [ -e "$C/proj/PROBE.txt" ] && ! grep -qi 'plan mode' <<<"$T" && ok "9-$md" "工作目錄內寫入執行、tool_result「$T」" || ng "9-$md" "$md：檔案未寫、「$T」";; esac
done
}

export HOME="$SB_HOME0"
exit $fail
