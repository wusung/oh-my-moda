#!/usr/bin/env bash
# 驗收腳本 D-044（defect，無 REQ；依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-044 列 PM 修法裁決
#   ＋/home/ubuntu/Workspace/oh-my-moda/handoff/D-044-swe-20261911.md lead 指引）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# settings autoMode 各分類接受 Claude Code 格式字串陣列；舊 struct 相容讀入；壞元素只略過；輸出一律字串陣列；下游使用字串規則。
# 模型請求只打 127.0.0.1 stub（隨機假金鑰、記錄請求）；HOME＝沙盒假 HOME。約 30 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done

ROOT="$SB/acc-d044-$(date +%s%N)"; mkdir -p "$ROOT/home/.ommd" "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$SB/D-044-home"; mkdir -p "$HOME/.ommd"; SETTINGS="$HOME/.ommd/settings.json"
export OMMD_API_KEY="d044-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="stub-d044"
LOG="$ROOT/requests.jsonl"

cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, LOG, WPATH = sys.argv[1], sys.argv[2], sys.argv[3]
def has_tr(req):
    c = (req.get("messages") or [{}])[-1].get("content")
    return isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "stub-d044", "type": "model", "display_name": "stub-d044"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        body = raw.decode("utf-8", "replace")
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "body": body}) + "\n")
        req = json.loads(raw); model = req.get("model", "stub-d044")
        # 比對提示開頭句：D-070 起拒絕訊息也含 "permission classifier"，會隨 tool_result 進入主對話請求
        if "You are a permission classifier" in body: blk = {"type": "text", "text": "deny"}; stop = "end_turn"
        elif "auto mode" in body and "soft_deny" in body and not req.get("tools"): blk = {"type": "text", "text": "D044-CRITIQUE-OK"}; stop = "end_turn"
        elif has_tr(req): blk = {"type": "text", "text": "D044-DONE"}; stop = "end_turn"
        else: blk = {"type": "tool_use", "id": "toolu_d044", "name": "write", "input": {"path": WPATH, "content": "D044\n"}}; stop = "tool_use"
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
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
# REQ-289 FR-289-05 e：工作目錄內的 write 在 auto 直接放行、不送分類器；#6 的寫入目標放在專案外
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$LOG" "$ROOT/out/w.txt" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.2; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# cfg <tag> <settings JSON>：寫 settings 後跑 `auto-mode config`，stdout→OUT（JSON），stderr→ERR
cfg() { printf '%s\n' "$2" > "$SETTINGS"
  timeout 30 "$BIN" auto-mode config </dev/null 2>"$ROOT/out/$1.err" | head -200 > "$ROOT/out/$1.json"; RC=${PIPESTATUS[0]}
  OUT=$(cat "$ROOT/out/$1.json"); ERR=$(head -c 600 "$ROOT/out/$1.err"); }
# boot <settings 已寫入>：-p 主迴圈啟動，回傳 stderr/stdout 中的 settings 警告行（啟動警告由 setup 印出；auto-mode config 不印）
boot() { timeout 60 "$BIN" -p --max-turns 1 "say hi" </dev/null 2>&1 | head -200 | grep -iE 'autoMode|invalid type|AutoModeRule' | cut -c1-240; }
allstr() { jq -e '[.environment,.allow,.soft_deny,.hard_deny] | all(type=="array" and all(.[]; type=="string"))' >/dev/null 2>&1 <<<"$1"; }

# 1 Claude Code 格式（字串陣列）→ 解析成功、無 invalid type／autoMode 警告、規則字串原樣生效
S1='{"autoMode":{"environment":["Trusted repo: github.com/acme"],"soft_deny":["Never push to main"]}}'
cfg c1 "$S1"
E1=$(jq -c '.environment' <<<"$OUT" 2>/dev/null); D1=$(jq -c '.soft_deny' <<<"$OUT" 2>/dev/null)
if [ "$RC" = 0 ] && ! grep -qiE 'invalid type|autoMode' <<<"$ERR" && [ "$E1" = '["Trusted repo: github.com/acme"]' ] && [ "$D1" = '["Never push to main"]' ] && allstr "$OUT"; then
  ok 1 "字串陣列 → rc=0、stderr 無 invalid type/autoMode 警告、environment=$E1、soft_deny=$D1"
else ng 1 "字串陣列：rc=$RC env=$E1 soft_deny=$D1 stderr=$(tr '\n' ' ' <<<"$ERR" | cut -c1-300)"; fi
# 1b 啟動（-p 主迴圈）同設定不印 autoMode 警告
printf '%s\n' "$S1" > "$SETTINGS"
P1=$(boot)
if [ -n "$P1" ]; then ng 1b "啟動（-p）仍印 autoMode 警告：$(head -2 <<<"$P1")"
else ok 1b "啟動（-p）無 autoMode/invalid type/AutoModeRule 警告"; fi

# 2 舊 struct 格式仍可讀，轉為字串（label: description（tool=…, pattern=…））
cfg c2 '{"autoMode":{"allow":[{"label":"bash:ls","description":"list files","tool":"bash","pattern":"ls *"}],"hard_deny":[{"label":"no-rmrf","tool":"bash"}]}}'
A2=$(jq -c '.allow' <<<"$OUT" 2>/dev/null); H2=$(jq -c '.hard_deny' <<<"$OUT" 2>/dev/null)
if [ "$RC" = 0 ] && [ -z "$ERR" ] && [ "$A2" = '["bash:ls: list files（tool=bash, pattern=ls *）"]' ] && [ "$H2" = '["no-rmrf（tool=bash）"]' ]; then
  ok 2 "舊格式讀入無警告並轉字串：allow=$A2 hard_deny=$H2"
else ng 2 "舊格式：rc=$RC allow=$A2 hard_deny=$H2 stderr=$(tr '\n' ' ' <<<"$ERR" | cut -c1-300)"; fi

# 3 混合陣列中單一壞元素只略過該元素（警告指出分類與索引），其他元素與分類照常生效
cfg c3 '{"autoMode":{"allow":[{"label":"bash:ls","tool":"bash","pattern":"ls *"},42,"Read files"],"soft_deny":["Keep me"]}}'
A3=$(jq -c '.allow' <<<"$OUT" 2>/dev/null); D3=$(jq -c '.soft_deny' <<<"$OUT" 2>/dev/null)
B3=$(boot); W3=$(grep 'autoMode\.allow\[1\]' <<<"$B3" | head -1)
echo "  #3 auto-mode config stderr：${ERR:-<空>}；-p 啟動警告：${B3:-<無>}"
if [ "$RC" = 0 ] && [ "$A3" = '["bash:ls（tool=bash, pattern=ls *）","Read files"]' ] && [ "$D3" = '["Keep me"]' ] && [ -n "$W3" ] && [ "$(grep -c . <<<"$B3")" = 1 ]; then
  ok 3 "壞元素 42 只略過：allow=$A3 soft_deny=$D3；警告 1 筆：$W3"
else ng 3 "壞元素：rc=$RC allow=$A3 soft_deny=$D3 啟動警告=${B3:-無}"; fi
# 3b 負向對照：autoMode 不是物件 → 有警告（證明 #1 的「無警告」判定有效）
printf '%s\n' '{"autoMode":"oops"}' > "$SETTINGS"; B3b=$(boot)
if grep -q 'autoMode' <<<"$B3b"; then ok 3b "負向對照 autoMode=\"oops\" → -p 啟動警告：$(head -1 <<<"$B3b" | cut -c1-200)"
else ng 3b "負向對照 -p 啟動未出現警告"; fi

# 4 輸出一律字串陣列：auto-mode defaults（四分類皆字串陣列）、--label 對字串過濾；config（含舊格式輸入）亦為字串
echo '{}' > "$SETTINGS"
DF=$(timeout 30 "$BIN" auto-mode defaults </dev/null 2>&1 | head -200)
# REQ-067 AC-067-03（D-099、732684d96）：--label 是不分大小寫的前綴比對；「允許閱讀」恰 1 條，對照「禁止」四類全空
DL=$(timeout 30 "$BIN" auto-mode defaults --label "security discussion: 允許閱讀" </dev/null 2>&1 | head -200)
DN=$(timeout 30 "$BIN" auto-mode defaults --label "security discussion: 禁止" </dev/null 2>&1 | head -200)
NL=$(jq '[.[]|length]|add' <<<"$DL" 2>/dev/null); NALL=$(jq '[.[]|length]|add' <<<"$DF" 2>/dev/null)
NN=$(jq '[.[]|length]|add' <<<"$DN" 2>/dev/null)
HIT=$(jq '[.allow[] | select(startswith("Security Discussion: 允許閱讀"))] | length' <<<"$DL" 2>/dev/null)
cfg c4 '{"autoMode":{"allow":[{"label":"x","tool":"read"}]}}'
if allstr "$DF" && allstr "$DL" && allstr "$DN" && allstr "$OUT" && [ "${NL:-0}" = 1 ] && [ "$HIT" = 1 ] && [ "${NN:-x}" = 0 ] && [ "$NL" -lt "$NALL" ]; then
  ok 4 "defaults 四分類皆字串陣列（共 $NALL 條）；--label「security discussion: 允許閱讀」恰 1 條、「禁止」0 條；config 舊格式輸入輸出為字串：$(jq -c .allow <<<"$OUT")"
else ng 4 "輸出格式：defaults=$(tr -d ' \n' <<<"$DF" | cut -c1-200) label=$(tr -d ' \n' <<<"$DL" | cut -c1-200) 對照=$(tr -d ' \n' <<<"$DN" | cut -c1-100)"; fi

# 5 下游 critique：送模型的提示含使用者字串規則（非 struct）
printf '%s\n' '{"autoMode":{"soft_deny":["D044-UNIQUE-SOFTDENY-RULE"]}}' > "$SETTINGS"; : > "$LOG"
CR=$(timeout 60 "$BIN" auto-mode critique </dev/null 2>&1 | head -200)
CB=$(jq -r 'select(.body|contains("D044-UNIQUE-SOFTDENY-RULE")) | .body' "$LOG" 2>/dev/null | head -1)
# REQ-067 FR-067-11（D-192）：請求逐類別列 Custom:（字串規則）與取代／加入內建；沒有自訂規則的類別不列
CT=$(jq -r '.messages[].content | if type=="string" then . else (map(.text // "")|join("\n")) end' <<<"$CB" 2>/dev/null)
printf '%s\n' "$CT" > "$ROOT/out/critique-request.txt"
# 對照：拿掉自訂規則（[]）→ 不送請求
printf '%s\n' '{"autoMode":{"soft_deny":[]}}' > "$SETTINGS"; : > "$LOG"
CR0=$(timeout 60 "$BIN" auto-mode critique </dev/null 2>&1 | head -200); N0=$(grep -c . "$LOG")
BLK=$(sed -n '/^```json$/,/^```$/p' <<<"$CT" | sed '1d;$d')
if grep -q 'D044-CRITIQUE-OK' <<<"$CR" \
   && jq -e 'length==1 and .[0].category=="soft_deny" and .[0].custom==["D044-UNIQUE-SOFTDENY-RULE"] and (.[0].builtin|length>0) and (.[0].relation|contains("取代"))' >/dev/null 2>&1 <<<"$BLK" \
   && [ "$N0" = 0 ] && ! grep -q 'D044-CRITIQUE-OK' <<<"$CR0"; then
  ok 5 "critique 請求只列有自訂規則的 soft_deny：custom＝字串規則、附內建規則、標明取代；對照 [] 不送請求；輸出 D044-CRITIQUE-OK"
else ng 5 "critique：輸出=$(head -3 <<<"$CR" | cut -c1-200)；請求含規則=$([ -n "$CB" ] && echo 是 || echo 否)；對照請求 $N0 筆；內容=$(tr '\n' ' ' <<<"$CT" | cut -c1-300)"; fi

# 6 規則在 auto mode 執行期生效：--permission-mode auto 下分類器請求是否帶入使用者 autoMode 規則
printf '%s\n' '{"autoMode":{"environment":["D044-ENV-RULE-trusted"],"allow":["D044-ALLOW-RULE"],"soft_deny":["D044-SOFT-RULE"],"hard_deny":["D044-HARD-RULE"]}}' > "$SETTINGS"
: > "$LOG"; rm -f "$ROOT/out/w.txt"
AU=$(timeout 60 "$BIN" -p --permission-mode auto --max-turns 3 "write the file" </dev/null 2>&1 | head -200)
NCL=$(jq -r 'select(.body|contains("You are a permission classifier")) | .path' "$LOG" 2>/dev/null | wc -l)
NRULE=$(jq -r 'select(.body|contains("You are a permission classifier")) | select(.body|test("D044-(ENV|ALLOW|SOFT|HARD)-RULE")) | .path' "$LOG" 2>/dev/null | wc -l)
NANY=$(jq -r 'select(.body|test("D044-(ENV|ALLOW|SOFT|HARD)-RULE")) | .path' "$LOG" 2>/dev/null | wc -l)
echo "  #6 分類器請求 $NCL 次；含使用者規則的分類器請求 $NRULE 次；任何請求含規則 $NANY 次；輸出：$(tr '\n' ' ' <<<"$AU" | cut -c1-200)"
if [ "$NCL" -ge 1 ] && [ "$NRULE" -ge 1 ]; then ok 6 "auto mode 分類器請求帶入使用者字串規則（$NRULE/$NCL）"
elif [ "$NCL" -ge 1 ]; then ng 6 "auto mode 分類器被呼叫 $NCL 次，但請求不含任何使用者 autoMode 規則（規則在執行期不生效）"
else ng 6 "auto mode 未呼叫分類器（無法觀察規則生效）"; fi

exit $fail
