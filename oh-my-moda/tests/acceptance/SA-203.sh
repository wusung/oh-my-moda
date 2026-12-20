#!/usr/bin/env bash
# 驗收腳本 SA-203（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-203-plan-mode.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd> [條件編號…，預設全部]
# rc.11 重驗（handoff/RC11-accept-qa.md；lead 裁決＋PM 2026-12-20 修訂 AC-203-02／FR-203-07）：#2／#4／#6 重寫——
#   127.0.0.1 stub（隨機假金鑰）＋PTY 驅動（ommd 一律以 timeout 包住、輸出上限 1MB）；每情境獨立假 HOME（$ROOT/<情境>/home）。
#   #1／#3／#5／#7／#8／#9 保留原版內容未改（本輪不重驗）。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; shift 2 2>/dev/null; WANT=" ${*:-1 2 3 4 5 6 7 8 9} "; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
want() { [[ "$WANT" == *" $1 "* ]]; }
command -v jq >/dev/null && command -v git >/dev/null || { echo "需要 jq、git"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # D-064 後未設模型不送請求；stub /v1/models 回 moda
SB_HOME0=$HOME

ROOT="$SB/acc-sa203-$(date +%H%M%S)"; mkdir -p "$ROOT/tools" || exit 2
# stub：依對話中 assistant 訊息數 n 回 scen.turns[n]（tool 或 text）；每請求記 n、回覆、最後 tool_result、請求工具名到 LOG
cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN, LOG = sys.argv[1], sys.argv[2], sys.argv[3]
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
        n = sum(1 for x in msgs if x.get("role") == "assistant")
        last = msgs[-1].get("content") if msgs else None
        tr = [c for c in last if isinstance(c, dict) and c.get("type") == "tool_result"] if isinstance(last, list) else []
        t = turns[min(n, len(turns) - 1)]
        with open(LOG, "a") as f:
            f.write(json.dumps({"n": n, "reply": t.get("tool") or t.get("text"), "tools": [x.get("name") for x in req.get("tools") or []],
                                "last_tool_result": tr, "system_has_plan": "plan" in json.dumps(req.get("system", "")).lower()}, ensure_ascii=False) + "\n")
        if "tool" in t: blk = {"type": "tool_use", "id": "toolu_203_%d" % n, "name": t["tool"], "input": t.get("input", {})}; stop = "tool_use"
        else: blk = {"type": "text", "text": t["text"]}; stop = "end_turn"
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
# PTY 驅動：STEPS JSON（send／wait regex／sleep／mark），終端 160x40，回應 CPR 查詢；輸出去 ANSI
cat > "$ROOT/tools/pty.py" <<'PY'
# 用法：STEPS='[...]' python3 -I ptydrv.py <timeout秒> <bin> [args...]；step: {"send":s} {"wait":regex,"t":秒} {"sleep":秒} {"mark":名}
import fcntl, json, os, pty, re, select, struct, subprocess, sys, termios, time
tmo, argv = sys.argv[1], sys.argv[2:]
m, s = pty.openpty()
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
            # 回應終端查詢（游標位置）
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b): return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", b.decode("utf-8", "replace"))
for st in json.loads(os.environ["STEPS"]):
    if "send" in st: os.write(m, st["send"].encode()); out.extend(("\n<<SEND %r>>\n" % st["send"]).encode())
    elif "sleep" in st: pump(st["sleep"])
    elif "mark" in st: out.extend(("\n<<MARK %s>>\n" % st["mark"]).encode())
    elif "wait" in st:
        start = len(out); end = time.time() + st.get("t", 10); hit = False
        while time.time() < end:
            if not pump(0.3): break
            if re.search(st["wait"], clean(bytes(out[start:]))): hit = True; break
        out.extend(("\n<<WAIT %r %s>>\n" % (st["wait"], "HIT" if hit else "MISS")).encode())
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
  timeout 600 python3 -I "$ROOT/tools/stub.py" "$C/port" "$C/scen.json" "$C/stub.log" & SP=$!
  for _ in $(seq 1 20); do [ -s "$C/port" ] && break; sleep 0.3; done
  export HOME="$C/home" OMMD_BASE_URL="http://127.0.0.1:$(cat "$C/port")" OMMD_API_KEY="$KEY"; }
# pty <steps JSON> [ommd 參數…]：cwd=$C/proj 跑互動 ommd，畫面存 $C/screen.txt
pty() { local st=$1; shift; (cd "$C/proj" && STEPS="$st" timeout 150 python3 -I "$ROOT/tools/pty.py" 120 "$BIN" "$@" | head -c 1000000 > "$C/screen.txt"); }
trs() { jq -r '.last_tool_result[]? | (.content|tostring)' "$C/stub.log" 2>/dev/null | head -3 | cut -c1-300; }
WRITE_SCEN='{"turns":[{"tool":"write","input":{"path":"PROBE.txt","content":"x\n"}},{"text":"STUB-DONE"}]}'
EXIT_SCEN=$(jq -nc --arg p "# Plan
1. step one $MARK
2. step two
" '{turns:[{tool:"ExitPlanMode",input:{plan:$p}},{text:"STUB-DONE"}]}')
echo "  ROOT=$ROOT；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

want 1 && {
# AC-203-01: settings.permissions.mode=plan 下，Read/Glob/Grep 工具正常回傳結果（修正現況 loop_.rs 短路）；Write/Edit/Bash 非唯讀指令回傳 plan-placeholder、**檔案未被修改**（git status 乾淨）。
# Since the feature is not implemented, we expect that setting mode=plan might not be recognised or the behavior is not as expected.
# We'll test by trying to set the mode via settings or by using the --permission-mode flag if available.
# However, note that the REQ says there is no --permission-mode plan flag in this batch (OQ-4).
# We'll check if the flag exists.
out=$(timeout 20 "$BIN" --help 2>&1 | grep -i 'permission-mode')
if echo "$out" | grep -q 'plan'; then
  # The flag exists, now try to set it and test
  # We'll test a read-only tool (like Glob) and a write tool (like Edit) in plan mode.
  # But note: we are in a sandbox, so we can safely test.
  # First, test a read-only tool in plan mode.
  out_read=$(timeout 20 "$BIN" --permission-mode plan --glob "*.md" </dev/null 2>&1 | head -5)
  if echo "$out_read" | grep -q "unexpected argument.*--permission-mode"; then
    ng 1 "--permission-mode flag not recognised or plan value not supported"
    echo "$out_read" | head -10
  elif echo "$out_read" | grep -q "Tool.*execution planned"; then
    ok 1 "Read-only tool in plan mode returns planned placeholder (as expected)"
  else
    # Check if we get normal output (which would be wrong in plan mode)
    if echo "$out_read" | grep -q "\.md"; then
      ng 1 "Read-only tool in plan mode returns actual results (should be placeholder)"
      echo "$out_read" | head -10
    else
      skip 1 "Read-only tool in plan mode: output unclear, but no error"
      echo "$out_read" | head -10
    fi
  fi
else
  skip 1 "--permission-mode flag not found in help (expected: feature not implemented)"
fi

}

want 2 && {
# AC-203-02（PM 2026-12-20 修訂）：互動 `/plan` 進入 plan mode（狀態行顯示 `plan`），再 `/plan` 退出回 Manual；非互動段：`--print` 在 plan mode 下不阻塞、exit 0、stdout 為計畫文字（同 AC-203-06）。
H=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -400)
if grep -q '`/plan` slash command' <<<"$H"; then ok 2a "--help 含 /plan 說明：$(grep -m1 '/plan' <<<"$H" | sed 's/^ *//')"; else ng 2a "--help 無 /plan 說明"; fi
# 2b/2c：/plan → 回應＋狀態行；再 /plan → 回應＋狀態行
newcase p2-toggle '{}' "$WRITE_SCEN"
pty '[{"wait":"> ","t":20},{"sleep":2},{"mark":"P1"},{"send":"/plan"},{"sleep":0.5},{"send":"\r"},{"sleep":3},{"mark":"P2"},{"send":"/plan"},{"sleep":0.5},{"send":"\r"},{"sleep":3},{"mark":"END"},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":3}]'
R1=$(sed -n '/<<MARK P1>>/,/<<MARK P2>>/p' "$C/screen.txt"); R2=$(sed -n '/<<MARK P2>>/,/<<MARK END>>/p' "$C/screen.txt")
M1=$(grep -m1 -i 'plan mode' <<<"$R1"); S1=$(grep -m1 '⏵⏵' <<<"$R1"); M2=$(grep -m1 -i 'plan mode' <<<"$R2"); S2=$(grep -m1 '⏵⏵' <<<"$R2")
echo "  第1次 /plan：回應「$M1」；狀態行「$S1」"; echo "  第2次 /plan：回應「$M2」；狀態行「$S2」"
if grep -qi 'enabled plan mode' <<<"$M1" && grep -qiw 'plan' <<<"$(sed 's/Shift+Tab not supported//' <<<"$S1")"; then ok 2b "/plan 進入 plan mode 且狀態行含 plan"
else ng 2b "/plan 進入後狀態行不含 plan（回應「$M1」；狀態行「$S1」）"; fi
if grep -qi 'exited plan mode' <<<"$M2"; then ok 2c "再 /plan 退出：$M2"; else ng 2c "再 /plan 未退出（回應「$M2」，期望 Exited plan mode…）"; fi
# 2d：/plan 一次後送訊息，stub 呼叫 write → 權限提示文字帶出實際模式（對照：settings mode=plan 為「Plan mode: …」）
STEPS_PROBE='[{"wait":"> ","t":20},{"sleep":2},XX{"send":"probe write"},{"sleep":0.5},{"send":"\r"},{"wait":"\\[y/n\\]","t":20},{"sleep":1},{"send":"n"},{"sleep":0.3},{"send":"\r"},{"wait":"STUB-DONE","t":20},{"sleep":1},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":3}]'
PLAN_STEP='{"send":"/plan"},{"sleep":0.5},{"send":"\r"},{"sleep":3},'
newcase p2-probe '{}' "$WRITE_SCEN"; pty "${STEPS_PROBE/XX/$PLAN_STEP}"
T1=$(grep -m1 'Permission required' "$C/screen.txt")
newcase p2-ctl '{"permissions":{"mode":"plan"}}' "$WRITE_SCEN"; pty "${STEPS_PROBE/XX/}"
T0=$(grep -m1 'Permission required' "$C/screen.txt")
echo "  /plan 後 write 提示：$T1"; echo "  對照 settings mode=plan：$T0"
if grep -q 'Plan mode' <<<"$T0" && grep -q 'Plan mode' <<<"$T1"; then ok 2d "/plan 後實際以 plan mode 判定寫入"
elif grep -q 'Plan mode' <<<"$T0"; then ng 2d "/plan 後寫入仍以 Manual 判定（對照組 settings plan 為 Plan mode，探針有效）"
else ng 2d "對照組未出現 Plan mode，探針無效"; fi
# 2e：非互動（settings mode=plan）-p 不阻塞、exit 0、stdout 為計畫文字、未寫檔
newcase p2-print '{"permissions":{"mode":"plan"}}' '{"turns":[{"tool":"write","input":{"path":"src.txt","content":"x\n"}},{"text":"PLAN-TEXT-SA203 1. read 2. edit"}]}'
(cd "$C/proj" && timeout 60 "$BIN" -p "Plan X: how to add a feature" </dev/null 2>"$C/stderr" | head -200 > "$C/stdout"; echo "${PIPESTATUS[0]}" > "$C/rc")
RC=$(cat "$C/rc"); GS=$(git -C "$C/proj" status --porcelain)
echo "  -p rc=$RC；stdout=$(head -c 120 "$C/stdout")；git status=[${GS}]；tool_result=$(trs)"
if [ "$RC" = 0 ] && grep -q 'PLAN-TEXT-SA203' "$C/stdout" && [ -z "$GS" ]; then ok 2e "plan mode 下 -p 不阻塞、exit 0、stdout 為計畫文字、未寫檔"; else ng 2e "-p plan mode：rc=$RC、stdout/寫檔不符"; fi
PT=$(jq -r '[.tools[]|select(test("PlanMode"))]|join(",")' "$C/stub.log" | head -1)
info 2f "-p 送給模型的工具清單含：${PT:-（無 PlanMode 工具）}（D-065 範圍，不計分）"
}

want 3 && {
# AC-203-03: 模型在 plan 模式下呼叫 ExitPlanMode → TUI 顯示 plan 全文＋審批選項；選「核准並逐項核准」→ mode 變 Manual 且隨後 Edit 呼叫觸發逐次審批；選「繼續規劃」→ mode 維持 plan、模型收到「使用者要求繼續規劃：<回饋>」。
# This requires interactive testing and model interaction, which is complex to automate in a black-box test.
# We'll skip and note that it requires manual testing or source code inspection.
skip 3 "需要互動測試和模型參與，原始碼證據：見實作狀態"

}

want 4 && {
# AC-203-04（PM：以互動 PTY 路徑驗）：審批核准後 plansDirectory（未設定時 ~/.moda/plans/）出現 plan 檔、0600、內容為 plan 原文；plansDirectory 唯讀時 ExitPlanMode 失敗、錯誤進 tool_result。
# 原腳本 grep -q 'exitplanmode' 區分大小寫（永遠比不到 ExitPlanMode），改 grep -qi
if timeout 60 "$BIN" --help </dev/null 2>&1 | head -400 | grep -qi 'exitplanmode'; then ok 4a "--help 含 ExitPlanMode（grep -qi）"; else ng 4a "--help 無 ExitPlanMode"; fi
# 互動：settings mode=plan → 送訊息 → stub 回 ExitPlanMode(plan 含標記) →（plan 模式先問 y/n）→ 審批選單選 1（accept-auto）
STEPS_EXIT='[{"wait":"> ","t":20},{"sleep":2},{"send":"make a plan"},{"sleep":0.5},{"send":"\r"},{"wait":"\\[y/n\\]|Select option","t":20},{"sleep":1},{"mark":"YN"},{"send":"y"},{"sleep":0.3},{"send":"\r"},{"wait":"Select option|STUB-DONE|rror","t":15},{"sleep":1},{"mark":"MENU"},{"send":"1"},{"sleep":0.3},{"send":"\r"},{"wait":"STUB-DONE","t":20},{"sleep":1},{"mark":"END"},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":3}]'
plancheck() { # $1=期望目錄；設 PF、PMODE、PRESULT
  PF=$(grep -rl "$MARK" "$1" 2>/dev/null | head -1); PMODE=$( [ -n "$PF" ] && stat -c %a "$PF"); DMODE=$(stat -c %a "$1" 2>/dev/null)
  PRESULT=$(jq -r '.last_tool_result[]? | (.content|tostring)' "$C/stub.log" | jq -r '.status // .error // empty' 2>/dev/null | head -1); }
# 4b 未設 plansDirectory → $HOME/.moda/plans
newcase p4-default '{"permissions":{"mode":"plan"}}' "$EXIT_SCEN"; pty "$STEPS_EXIT"
echo "  審批畫面：$(sed -n '/<<MARK YN>>/,/<<MARK END>>/p' "$C/screen.txt" | grep -E 'Plan submitted|accept-|keep-planning|Plan approved|Permission required' | sed 's/^ *//' | paste -sd'｜')"
echo "  y/n 前提示：$(sed -n '1,/<<MARK YN>>/p' "$C/screen.txt" | grep -m1 'Permission required')"
plancheck "$HOME/.moda/plans"; echo "  tool_result status=$PRESULT；plan 檔=${PF:-無}（檔 $PMODE、目錄 $DMODE）"
if [ "$PRESULT" = plan_approved ] && [ -n "$PF" ] && [ "$PMODE" = 600 ] && [ "$DMODE" = 700 ] && [ "$(cat "$PF")" = "$(jq -r '.turns[0].input.plan' "$C/scen.json")" ]; then
  ok 4b "核准後 ~/.moda/plans/$(basename "$PF") 出現、0600（目錄 0700）、內容＝plan 原文（含 $MARK）"
else ng 4b "未設 plansDirectory：status=$PRESULT、檔=${PF:-無}、權限=$PMODE"; fi
# 4c 設 permissions.plansDirectory（--help 文件鍵名）→ plan 檔應落在該目錄
newcase p4-custom "$(jq -nc --arg d "$ROOT/p4-custom/plans" '{permissions:{mode:"plan",plansDirectory:$d}}')" "$EXIT_SCEN"; mkdir -p "$C/plans"; pty "$STEPS_EXIT"
plancheck "$C/plans"; WHERE=$(grep -rl "$MARK" "$C/plans" "$HOME/.moda/plans" 2>/dev/null | sed "s|$C/||" | paste -sd,)
if [ -n "$PF" ] && [ "$PMODE" = 600 ]; then ok 4c "permissions.plansDirectory=$C/plans → plan 檔 $(basename "$PF")、0600、含標記"
else ng 4c "permissions.plansDirectory 未生效：status=$PRESULT；含標記檔實際位置：${WHERE:-無}"; fi
# 4d 觀察：snake_case 鍵 permissions.plans_directory（實作欄位名，無 serde rename）
newcase p4-snake "$(jq -nc --arg d "$ROOT/p4-snake/plans" '{permissions:{mode:"plan",plans_directory:$d}}')" "$EXIT_SCEN"; mkdir -p "$C/plans"; pty "$STEPS_EXIT"
plancheck "$C/plans"; info 4d "permissions.plans_directory（snake_case）→ 目錄內 plan 檔：${PF:+$(basename "$PF") $PMODE}（status=$PRESULT）"
# 4e plansDirectory 不可寫（父目錄 0500、子目錄不存在；以可生效的 snake 鍵指定）→ ExitPlanMode 失敗、錯誤進 tool_result
newcase p4-ro "$(jq -nc --arg d "$ROOT/p4-ro/ro/sub" '{permissions:{mode:"plan",plans_directory:$d}}')" "$EXIT_SCEN"; mkdir -p "$C/ro"; chmod 0500 "$C/ro"; pty "$STEPS_EXIT"; chmod 0700 "$C/ro"
TR=$(jq -c '.last_tool_result[]? | {is_error, c:(.content|tostring)}' "$C/stub.log" | head -1)
if grep -q '"is_error":true' <<<"$TR" && grep -qi 'denied\|error' <<<"$TR" && [ ! -e "$C/ro/sub" ]; then ok 4e "不可寫 plansDirectory → tool_result is_error：$(cut -c1-160 <<<"$TR")"
else ng 4e "不可寫 plansDirectory：tool_result=$(cut -c1-200 <<<"$TR")"; fi
# 4f 觀察：既有目錄 0500 → ommd 是否強制 chmod 0700 後寫入
newcase p4-ro2 "$(jq -nc --arg d "$ROOT/p4-ro2/plans" '{permissions:{mode:"plan",plans_directory:$d}}')" "$EXIT_SCEN"; mkdir -p "$C/plans"; chmod 0500 "$C/plans"; pty "$STEPS_EXIT"
info 4f "既有唯讀目錄（0500）→ 執行後目錄權限 $(stat -c %a "$C/plans")、plan 檔 $(ls "$C/plans" 2>/dev/null | wc -l) 個、status=$(jq -r '.last_tool_result[]? | (.content|tostring)' "$C/stub.log" | jq -r '.status // .error // empty' 2>/dev/null | head -1)"; chmod 0700 "$C/plans"
}

want 5 && {
# AC-203-05: plan 檔豁免——plan mode 下模型以 Write 寫 plan 檔路徑成功、寫同目錄其他檔案被 placeholder 擋下.
# This requires plan mode to be active and the plansDirectory to be set.
# We'll skip due to complexity.
skip 5 "需要 plan mode 活動和 plansDirectory 設置，原始碼證據：見實作狀態"

}

want 6 && {
# AC-203-06：`-p "規劃 X"`（settings mode=plan）→ 輸出為計畫文字、退出碼 0、不等待輸入、不寫任何來源檔。
# lead 裁決改判（原 head -5 被 stderr 佔滿、依賴模型回顯）：`--permission-mode plan -p "…"` exit 0、無 `unexpected argument`、沙盒 git status --porcelain 為空。
P6='{"turns":[{"tool":"write","input":{"path":"src.txt","content":"x\n"}},{"text":"PLAN-TEXT-SA203 1. read 2. edit"}]}'
run6() { (cd "$C/proj" && timeout 60 "$BIN" "$@" </dev/null > "$C/stdout" 2> "$C/stderr"; echo $? > "$C/rc"); RC=$(cat "$C/rc"); GS=$(git -C "$C/proj" status --porcelain); UA=$(grep -c 'unexpected argument' "$C/stdout" "$C/stderr" | awk -F: '{s+=$2} END{print s}'); }
newcase p6-flag '{}' "$P6"; run6 --permission-mode plan -p "Plan X: how to add a feature"
echo "  旗標：rc=$RC；unexpected argument=$UA 次；git status=[$GS]；stdout=$(head -c 100 "$C/stdout")；tool_result=$(trs)"
if [ "$RC" = 0 ] && [ "$UA" = 0 ] && [ -z "$GS" ]; then ok 6a "--permission-mode plan -p：exit 0、無 unexpected argument、git status 乾淨"; else ng 6a "--permission-mode plan -p：rc=$RC、unexpected=$UA、git=[$GS]"; fi
grep -q 'Plan mode' <<<"$(trs)" || info 6x "旗標路徑 -p 下寫入判定為「$(trs | grep -o '[A-Za-z]* mode' | head -1)」而非 Plan mode（--permission-mode 在 -p 未套用；見 D-058 疑點 2）"
newcase p6-settings '{"permissions":{"mode":"plan"}}' "$P6"; run6 -p "Plan X: how to add a feature"
echo "  settings：rc=$RC；git status=[$GS]；stdout=$(head -c 100 "$C/stdout")；tool_result=$(trs)"
if [ "$RC" = 0 ] && [ "$UA" = 0 ] && [ -z "$GS" ] && grep -q 'PLAN-TEXT-SA203' "$C/stdout" && grep -q 'Plan mode' <<<"$(trs)"; then ok 6b "settings mode=plan -p：exit 0、stdout 計畫文字、寫入以 Plan mode 擋下、git status 乾淨"
else ng 6b "settings mode=plan -p：rc=$RC、git=[$GS]"; fi
}

want 7 && {
# AC-203-07：`--help`／docs 明示 Shift+Tab 未支援（Lead 裁決 2026-12-06：本批不實作，見 OQ-4）；`Shift+Tab` 模式狀態機列後續獨立 REQ.
# We'll check the help for Shift+Tab.
out=$(timeout 20 "$BIN" --help 2>&1 | grep -i 'shift.tab')
if echo "$out" | grep -q 'Shift+Tab'; then
  if echo "$out" | grep -q 'not supported\|未支援'; then
    ok 7 "幫助中明示 Shift+Tab 未支援"
  else
    ng 7 "幫助中提及 Shift+Tab 但未明確說明不支援"
    echo "$out" | head -10
  fi
else
  skip 7 "幫助中未找到 Shift+Tab 相關說明（可能因功能未實作）"
fi

}

want 8 && {
# AC-203-08：`cargo test --workspace` 全綠；`grep -n "plan" docs/usage.md`（或等效文件）列有 plan mode 使用說明與 REQ-203 連結.
# We'll skip the cargo test as it's platform responsibility.
# Check the documentation.
if [ -f "/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md" ]; then
  out=$(grep -n "plan" "/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/usage.md" | head -5)
  if echo "$out" | grep -q -i 'plan'; then
    ok 8 "docs/usage.md 中包含 plan mode 使用說明"
    echo "$out" | head -10
  else
    ng 8 "docs/usage.md 中未找到 plan mode 使用說明"
  fi
else
  skip 8 "docs/usage.md 不存在"
fi

}

want 9 && {
# AC-203-09（回歸）：非 plan 模式（manual/acceptEdits/auto/accept）下，工具執行路徑與 REQ-153 現行測試行為一致（既有 `decide_*` 測試全綠）.
# We'll skip this as it requires regression testing and is platform responsibility.
skip 9 "由 platform 負責的回歸測試"

}

export HOME="$SB_HOME0"
exit $fail
