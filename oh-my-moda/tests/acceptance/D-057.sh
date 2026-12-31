#!/usr/bin/env bash
# 驗收腳本 D-057（`-p` 套用 `--permission-mode`，CLI 優先於 settings defaultMode）。用法：bash <本檔> <沙盒路徑> [執行檔名，預設 ommd]
# 依據：docs/requirements/backlog.md D-057 列＋/home/ubuntu/Workspace/oh-my-moda/handoff/RC13-accept-qa.md 項目 2（a～e）。
# 127.0.0.1 stub：主迴圈第一輪回 tool_use（bash `echo hello` 或 write <proj>/<檔>；工具名／參數名取自請求的 tools），
#   收到 tool_result 後回 D057-DONE；分類器請求（提示含 "You are a permission classifier"；D-070 起拒絕訊息也有 "permission classifier"，不能只比對該詞）一律回 "deny" 並計數。
# 金鑰隨機；HOME＝沙盒假 HOME；OMMD_MODEL＝stub 清單內的 id（D-064 起未設模型不送請求）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REAL_HOME=$HOME
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_TRUST_WORKSPACE=1   # D-114：視同已信任測試資料夾，不出現信任對話框；沒有 D-114 的版本會忽略
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

ROOT="$SB/acc-d057"; mkdir -p "$ROOT" || exit 2
ROOT=$(mktemp -d "$ROOT/run-XXXXXX") || exit 2
mkdir -p "$ROOT/home/.ommd" "$ROOT/proj" "$ROOT/out" "$ROOT/req" "$ROOT/tools" || exit 2
export HOME="$ROOT/home"; SETTINGS="$HOME/.ommd/settings.json"; cd "$ROOT/proj" || exit 2
export OMMD_API_KEY="d057-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="qa-d057-model"
SCEN="$ROOT/scen.json"; OUT="$ROOT/out"

cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
def last_tool_results(req):
    out = []
    c = (req.get("messages") or [{}])[-1].get("content")
    if isinstance(c, list):
        for b in c:
            if isinstance(b, dict) and b.get("type") == "tool_result":
                v = b.get("content")
                if isinstance(v, list): v = "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in v)
                out.append(str(v))
    return out
def find_tool(req, want):
    for t in req.get("tools", []) or []:
        name = t.get("name", "")
        if name.lower() == want:
            props = list(((t.get("input_schema") or {}).get("properties") or {}).keys())
            return name, props
    return None, []
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def log(self, rec):
        n = len([x for x in os.listdir(REQD) if x.endswith(".json")]) + 1
        rec["n"] = n
        with open(os.path.join(REQD, "%03d.json" % n), "w") as f: json.dump(rec, f)
    def do_GET(self):
        self.log({"method": "GET", "path": self.path, "kind": "get"})
        self._json(200, {"data": [{"id": "qa-d057-model", "type": "model", "display_name": "qa-d057-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = json.loads(raw or b"{}"); model = req.get("model", ""); sc = json.load(open(SCEN))
        if b"You are a permission classifier" in raw:
            self.log({"method": "POST", "path": self.path, "kind": "classifier"})
            blocks, stop = [{"type": "text", "text": "deny"}], "end_turn"
        else:
            trs = last_tool_results(req)
            names = [t.get("name") for t in req.get("tools", []) or []]
            rec = {"method": "POST", "path": self.path, "kind": "main", "tool_results": trs, "tools": names}
            if trs:
                blocks, stop = [{"type": "text", "text": "D057-DONE"}], "end_turn"
            else:
                want = sc.get("tool", "bash"); name, props = find_tool(req, want)
                if not name:
                    blocks, stop = [{"type": "text", "text": "STUB-NO-%s-TOOL" % want.upper()}], "end_turn"
                elif want == "bash":
                    key = "command" if "command" in props else (props[0] if props else "command")
                    # REQ-304 FR-304-16：唯讀命令（echo hello）在 auto／plan 直接放行，驗不出模式；改用非唯讀的 sh -c
                    blocks, stop = [{"type": "tool_use", "id": "toolu_d057", "name": name, "input": {key: "sh -c 'echo hello'"}}], "tool_use"
                else:
                    key = "file_path" if "file_path" in props else ("path" if "path" in props else "file_path")
                    blocks, stop = [{"type": "tool_use", "id": "toolu_d057", "name": name, "input": {key: sc["path"], "content": "D057\n"}}], "tool_use"
                rec["tool_use"] = blocks[0].get("name"); rec["input"] = blocks[0].get("input")
            self.log(rec)
        if not req.get("stream"):
            return self._json(200, {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": blocks,
                                    "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        blk = blocks[0]
        if blk["type"] == "text": st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else: st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
        for e, d in [("message_start", {"type": "message_start", "message": {"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [], "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 0}}}),
                     ("content_block_start", {"type": "content_block_start", "index": 0, "content_block": st}),
                     ("content_block_delta", {"type": "content_block_delta", "index": 0, "delta": de}),
                     ("content_block_stop", {"type": "content_block_stop", "index": 0}),
                     ("message_delta", {"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": None}, "usage": {"output_tokens": 1}}),
                     ("message_stop", {"type": "message_stop"})]:
            self.wfile.write(("event: %s\ndata: %s\n\n" % (e, json.dumps(d))).encode()); self.wfile.flush()
        self.close_connection = True
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY

# PTY 驅動（同 SA-203.sh／D-064.sh）
cat > "$ROOT/tools/pty.py" <<'PY'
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
            if b"\x1b[6n" in d: os.write(m, b"\x1b[1;1R")
        if p.poll() is not None: return False
    return True
def clean(b):   # 游標定位（CSI 列;1H）視為換行：SA-210 版面的輸入列、狀態列各在自己的一列
    return re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|\x1b[()][A-Z0-9]|\x1b[=>78]", "", re.sub(r"\x1b\[\d+;1H", "\n", b.decode("utf-8", "replace")))
for st in json.loads(os.environ["STEPS"]):
    if "no" in st:   # REQ-316 FR-316-08：選單項數依工具而異，No 的編號從畫面取；沒有選單就不送鍵
        k = re.findall(r"(\d)\.\s*No\b", clean(bytes(out)))
        if k: os.write(m, k[-1].encode()); out.extend(("\n<<SEND No=%s>>\n" % k[-1]).encode())
        else: out.extend(b"\n<<NO-MENU>>\n")
    elif "send" in st: os.write(m, st["send"].encode()); out.extend(("\n<<SEND %r>>\n" % st["send"]).encode())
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

echo '{"tool":"bash"}' > "$SCEN"
timeout 900 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$ROOT/req" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；OMMD_MODEL=$OMMD_MODEL；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
echo "  真實 HOME sha256 前：$SHA0"

AUTO='{"permissions":{"defaultMode":"auto"}}'
BYP='{"permissions":{"defaultMode":"bypassPermissions"}}'
# summarize：NCLS＝分類器請求數；TR＝第一個 tool_result；TU＝stub 回的 tool_use 名稱
summarize() {
  NCLS=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.kind=="classifier") | .n' "$f"; done | wc -l)
  NMAIN=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.kind=="main") | .n' "$f"; done | wc -l)
  TR=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.kind=="main") | .tool_results[]?' "$f"; done | head -c 600)
  TU=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.kind=="main") | .tool_use // empty' "$f"; done | head -1)
}
# run <tag> <settings JSON> <scen JSON> <ommd 參數…>
run() { local tag=$1 st=$2 sc=$3; shift 3
  printf '%s\n' "$st" > "$SETTINGS"; printf '%s\n' "$sc" > "$SCEN"; rm -f "$ROOT/req"/*
  timeout 90 "$BIN" "$@" </dev/null 2>&1 | head -200 > "$OUT/$tag.out"; RC=${PIPESTATUS[0]}
  summarize; mkdir -p "$OUT/$tag.req"; cp "$ROOT/req"/* "$OUT/$tag.req/" 2>/dev/null
  TR1=$(tr '\n' ' ' <<<"$TR" | cut -c1-220)
  echo "    [$tag] rc=$RC 主請求=$NMAIN 分類器請求=$NCLS tool_use=${TU:-無} tool_result=「$TR1」"
  grep -vE '^\s*$' "$OUT/$tag.out" | head -4 | sed 's/^/      | /'
}
# hello_out：tool_result 的 stdout 是否為 hello（純文字 hello 或 JSON stdout=hello）
hello_out() { local s; s=$(jq -r '.stdout // .output // empty' <<<"$TR" 2>/dev/null | head -1)
  [ "$(printf '%s' "${s:-$TR}" | tr -d '\r' | sed -e 's/[[:space:]]*$//' | head -1)" = hello ]; }

echo "== a settings defaultMode=auto＋--permission-mode bypassPermissions -p \"run echo hello\""
run a "$AUTO" '{"tool":"bash"}' --permission-mode bypassPermissions -p "run echo hello"
{ [ "$TU" != "" ] && hello_out; } && ok a1 "Bash（$TU）已執行，tool_result stdout=hello" || ng a1 "Bash 未執行或 stdout 非 hello（tool_use=${TU:-無}，tool_result=「$TR1」）"
[ "$NCLS" = 0 ] && ok a2 "stub 未收到分類器請求（CLI bypassPermissions 優先於 settings auto）" || ng a2 "stub 收到分類器請求 $NCLS 次"
[ "$RC" = 0 ] && ok a3 "rc=0" || ng a3 "rc=$RC"

echo "== d 不帶 --permission-mode：沿用 settings auto（對照 a）"
run d "$AUTO" '{"tool":"bash"}' -p "run echo hello"
{ [ "$NCLS" -ge 1 ] && ! hello_out; } && ok d "走分類器（$NCLS 次，stub 回 deny），Bash 未執行｜tool_result=「$TR1」" || ng d "分類器請求 $NCLS 次、tool_result=「$TR1」（期望走分類器且未執行）"

echo "== b --permission-mode plan（settings bypassPermissions：若旗標無效 Write 會被執行）"
F="$ROOT/proj/d057-b.txt"; rm -f "$F"
run b "$BYP" "{\"tool\":\"write\",\"path\":\"$F\"}" --permission-mode plan -p "write d057-b.txt"
{ [ -n "$TU" ] && [ ! -e "$F" ] && grep -qi 'plan' <<<"$TR"; } && ok b1 "寫入工具（$TU）未執行，檔案不存在，tool_result 為 plan 模式拒絕「$TR1」" || ng b1 "tool_use=${TU:-無} 檔案存在=$([ -e "$F" ] && echo 是 || echo 否) tool_result=「$TR1」"
rm -f "$F"; run b2 "$BYP" '{"tool":"bash"}' --permission-mode plan -p "run echo hello"
B2_TU=$TU; B2_TR=$TR1; B2_HELLO=$(hello_out && echo 是 || echo 否)
run b2c "$BYP" '{"tool":"bash"}' -p "run echo hello"   # 對照：拿掉 --permission-mode plan，同一命令須執行
{ [ -n "$B2_TU" ] && [ "$B2_HELLO" = 否 ] && hello_out; } && ok b2 "plan 下非唯讀 Bash 未執行（對照不帶旗標有執行）｜tool_result=「$B2_TR」" || ng b2 "tool_use=${B2_TU:-無} plan 下執行=$B2_HELLO 對照執行=$(hello_out && echo 是 || echo 否)（tool_result=「$B2_TR」）"
run bc "$BYP" "{\"tool\":\"write\",\"path\":\"$F\"}" -p "write d057-b.txt"
[ -e "$F" ] && info bc "對照：同 settings（bypassPermissions）不帶旗標 → 檔案寫出（證明 b1 的拒絕來自 --permission-mode plan）" || info bc "對照：不帶旗標檔案未寫出｜tool_result=「$TR1」"
rm -f "$F"

echo "== c --permission-mode acceptEdits（settings {}；預設 Manual 在 -p 會拒絕）"
F="$ROOT/proj/d057-c.txt"; rm -f "$F"
run cc '{}' "{\"tool\":\"write\",\"path\":\"$F\"}" -p "write d057-c.txt"
CC_EXIST=$([ -e "$F" ] && echo 是 || echo 否); CC_TR=$TR1; rm -f "$F"
info cc "對照：不帶旗標 → 檔案寫出=$CC_EXIST｜tool_result=「$CC_TR」"
run c '{}' "{\"tool\":\"write\",\"path\":\"$F\"}" --permission-mode acceptEdits -p "write d057-c.txt"
{ [ -e "$F" ] && [ "$(cat "$F")" = D057 ] && [ "$CC_EXIST" = 否 ]; } && ok c "acceptEdits：cwd 內 Write（$TU）放行，檔案內容 D057（對照組未寫出）｜tool_result=「$TR1」" \
  || ng c "檔案存在=$([ -e "$F" ] && echo 是 || echo 否)、對照=$CC_EXIST｜tool_result=「$TR1」"

echo "== e 互動模式（PTY）--permission-mode plan：狀態行"
F="$ROOT/proj/d057-e.txt"; rm -f "$F"
pty() { local tag=$1 st=$2; shift 2; printf '%s\n' "$st" > "$SETTINGS"; printf '%s\n' "{\"tool\":\"write\",\"path\":\"$F\"}" > "$SCEN"; rm -f "$ROOT/req"/*
  STEPS='[{"wait":"[>❯] ","t":25},{"sleep":2},{"mark":"START"},{"send":"write d057-e.txt"},{"sleep":0.5},{"send":"\r"},{"wait":"Allow this action|Do you want to [^\\n]*\\?|D057-DONE","t":20},{"sleep":1},{"mark":"ASK"},{"no":1},{"sleep":2},{"mark":"TURN"},{"send":"/status"},{"sleep":0.5},{"send":"\r"},{"sleep":3},{"mark":"END"},{"send":"/exit"},{"sleep":0.5},{"send":"\r"},{"sleep":3}]' \
    timeout 150 python3 -I "$ROOT/tools/pty.py" 120 "$BIN" "$@" </dev/null 2>&1 | head -c 1000000 > "$OUT/$tag.screen"
  summarize; mkdir -p "$OUT/$tag.req"; cp "$ROOT/req"/* "$OUT/$tag.req/" 2>/dev/null
  # 狀態行要取整行：先去掉分隔線再取，不能只截畫面前 200 字元（SA-210 版面的分隔線就佔滿了）
  BAR=$(sed 's/─\+//g' "$OUT/$tag.screen" | grep -E '⏵|⏸|esc to interrupt|Shift\+Tab' | tr -s ' ' | sort -u | paste -sd'|')
  STS=$(sed -n '/<<MARK TURN>>/,/<<MARK END>>/p' "$OUT/$tag.screen" | grep -iE 'mode|permission' | tr -s ' ' | head -4 | paste -sd'|' | cut -c1-240)
  ASK=$(sed -n '/<<MARK START>>/,/<<MARK ASK>>/p' "$OUT/$tag.screen" | grep -oE '(Plan|Manual|AcceptEdits) mode[^\n]{0,60}' | head -1)
  echo "    [$tag] 審批提示：「${ASK:-無}」（$(grep -oE '<<(SEND No=[0-9]|NO-MENU)>>' "$OUT/$tag.screen" | head -1)）"
  echo "    [$tag] 狀態行：「$BAR」；/status 模式列：「${STS:-無}」；檔案寫出=$([ -e "$F" ] && echo 是 || echo 否)；tool_result=「$(tr '\n' ' ' <<<"$TR" | cut -c1-160)」"; }
pty e '{}' --permission-mode plan
E_BAR=$BAR; E_STS=$STS; E_ASK=$ASK; E_TR=$TR; E_FILE=$([ -e "$F" ] && echo 是 || echo 否); rm -f "$F"
pty ec '{}'
{ grep -q 'plan mode on' <<<"$E_BAR" && ! grep -q 'plan mode on' <<<"$BAR"; } && ok e1 "互動狀態行顯示 plan：「$E_BAR」（對照不帶旗標：「$BAR」）" || ng e1 "互動狀態行未顯示 plan：「$E_BAR」（對照不帶旗標：「$BAR」）"
# REQ-203 FR-203-01：互動 plan 下的 Write 不得未經同意寫入。現版直接拒絕（usage.md「計畫模式」），D-384（Pending）改為詢問；
# 兩種都須帶 plan mode 字樣且未寫檔，對照（不帶旗標）須出現一般詢問且沒有 plan 字樣。詢問／直接拒絕不在本腳本判定。
{ [ "$E_FILE" = 否 ] && { grep -q '^Plan mode' <<<"$E_ASK" || grep -q 'while in plan mode' <<<"$E_TR"; } && grep -q '^Manual mode' <<<"$ASK" && ! grep -q 'while in plan mode' <<<"$TR"; } \
  && ok e2 "互動 --permission-mode plan 實際生效：審批理由「${E_ASK:-無}」、未寫檔（不帶旗標為「$ASK」）｜tool_result=「$(tr '\n' ' ' <<<"$E_TR" | cut -c1-120)」" \
  || ng e2 "互動 plan：審批理由「${E_ASK:-無}」對照「${ASK:-無}」、檔案寫出=$E_FILE｜tool_result=「$(tr '\n' ' ' <<<"$E_TR" | cut -c1-120)」"
info e3 "/status 模式列：plan 旗標「${E_STS:-無}」；不帶旗標「${STS:-無}」"

echo "== 疑點觀察（不判）"
info D-073 "-p 的 stderr 印「tool calls denied by default」的案：$(for t in a b c d; do grep -q 'denied by default' "$OUT/$t.out" && printf '%s ' "$t"; done)（a／c 實際已放行）"
printf '%s\n' "$AUTO" > "$SETTINGS"; printf '%s\n' '{"tool":"bash"}' > "$SCEN"
run x70 "$AUTO" '{"tool":"bash"}' --permission-mode bypassPermissions -p "run echo hello"
info D-070 "settings auto＋--permission-prompts auto（無 --permission-mode）→ 分類器請求 $NCLS 次、Bash 執行=$(hello_out && echo 是 || echo 否)"

SHA1=$(rsha)
echo "  真實 HOME sha256 後：$SHA1"
[ "$SHA0" = "$SHA1" ] && ok H "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（$SHA1）" || ng H "真實 HOME 設定 sha256 改變：前 $SHA0 後 $SHA1"
echo "  輸出：$OUT"
exit $fail
