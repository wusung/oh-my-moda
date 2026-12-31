#!/usr/bin/env bash
# 驗收腳本 SA-013（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-013-tool-allowlist.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 2026-12-20 重寫（v0.9.0-rc.2 重驗）：舊版把「unexpected argument」判 PASS（PM 已更正為 FAIL），改為黑箱實測行為。
# 方法：127.0.0.1 stub（隨機假金鑰，記錄每個請求）回指定 tool_use；以「送給模型的 tools 清單」＋「工具是否真的執行（marker 檔）」＋ tool_result 文字判定。
# HOME＝沙盒假 HOME；模型 id 由 stub /v1/models 提供。約 30～60 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/SA-013-home"; mkdir -p "$HOME/.ommd" || exit 2
ROOT="$SB/acc-sa013-$$"; mkdir -p "$ROOT/proj" "$ROOT/out" || exit 2
export OMMD_MODEL=moda
export OMMD_API_KEY="sa013-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"

cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, SCEN, LOG = sys.argv[1], sys.argv[2], sys.argv[3]
def has_tr(req):
    c = (req.get("messages") or [{}])[-1].get("content")
    return isinstance(c, list) and any(isinstance(b, dict) and b.get("type") == "tool_result" for b in c)
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "moda", "type": "model", "display_name": "moda"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}"
        req = json.loads(raw); model = req.get("model", "moda"); sc = json.load(open(SCEN))
        with open(LOG, "a") as f: f.write(json.dumps({"path": self.path, "tools": [t.get("name") for t in req.get("tools") or []], "body": req}) + "\n")
        if "permission classifier" in raw.decode("utf-8", "replace"): blk = {"type": "text", "text": "deny"}; stop = "end_turn"
        elif has_tr(req) or not sc.get("name"): blk = {"type": "text", "text": "SA013-DONE"}; stop = "end_turn"
        else: blk = {"type": "tool_use", "id": "toolu_sa013", "name": sc["name"], "input": sc["input"]}; stop = "tool_use"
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
SCEN="$ROOT/scen.json"; LOG="$ROOT/req.jsonl"; echo '{}' > "$SCEN"; : > "$LOG"
timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" "$LOG" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
P="$ROOT/proj"; cd "$P" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 30 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# run <tag> <scenario JSON> [旗標…] → RC、OUT（stdout+stderr）、TOOLS（第一個主迴圈請求的 tools 名）、TR（tool_result 文字）、NREQ
run() { local tag=$1 sc=$2; shift 2
  printf '%s\n' "$sc" > "$SCEN"; : > "$LOG"
  timeout 60 "$BIN" -p --output-format stream-json --verbose --max-turns 3 "$@" "SA-013 test" </dev/null > "$ROOT/out/$tag.txt" 2>&1
  RC=$?; OUT=$(head -200 "$ROOT/out/$tag.txt")
  TOOLS=$(grep -m1 -v 'permission classifier' "$LOG" | jq -r '.tools|join(",")' 2>/dev/null)
  TR=$(grep '^{' "$ROOT/out/$tag.txt" | jq -r 'select(.type=="user") | .message.content[]? | select(.type=="tool_result") | .content|if type=="string" then . else tostring end' 2>/dev/null | head -1 | tr '\n' ' ' | cut -c1-160)
  NREQ=$(grep -c . "$LOG")
}
has() { tr ',' '\n' <<<"$1" | grep -qx "$2"; }
bash_sc() { jq -nc --arg c "$1" '{name:"bash",input:{command:$c}}'; }

# 0 探針：預設工具與 --tools default 的工具名（只記 INFO）
run probe '{}' --tools default; echo "INFO --tools default 送給模型的 tools：$TOOLS"
run probe0 '{}'; echo "INFO 未指定 --tools 送給模型的 tools：$TOOLS"
# 對照：無允許清單時 -p（prompts 預設 deny）下 bash 被拒 → 證明下面「允許」判定有效
run ctl "$(bash_sc "touch $P/m-ctl")"
if [ ! -e "$P/m-ctl" ]; then echo "INFO 對照（無 --allowed-tools）bash touch 未執行｜tr=$TR"
else echo "INFO 對照（無 --allowed-tools）bash 竟已執行 → 下列 #1 的允許判定無區辨力｜tr=$TR"; fi

# 1 AC-013-01：--allowed-tools "Bash,Edit" --print → 只允許 Bash 與 Edit（其他工具在 -p 下不得免詢問執行）
run a1b "$(bash_sc "touch $P/m1-bash")" --allowed-tools "Bash,Edit"; T1=$TOOLS; R1b=$RC; TR1b=$TR
printf 'old\n' > "$P/e1.txt"
run a1e "$(jq -nc --arg p "$P/e1.txt" '{name:"edit",input:{path:$p,file_path:$p,old_string:"old",new_string:"EDITED"}}')" --allowed-tools "Bash,Edit"; TR1e=$TR
run a1w "$(jq -nc --arg p "$P/w1.txt" '{name:"write",input:{path:$p,file_path:$p,content:"W1\n"}}')" --allowed-tools "Bash,Edit"; TR1w=$TR
echo "  #1 tools=$T1｜bash tr=$TR1b｜edit tr=$TR1e｜write tr=$TR1w"
if [ "$R1b" = 0 ] && [ -e "$P/m1-bash" ] && grep -q EDITED "$P/e1.txt" && [ ! -e "$P/w1.txt" ] && has "$T1" bash && has "$T1" edit; then
  ok 1 "Bash 執行（marker 建立）、Edit 執行（檔案改為 EDITED）、未列入的 Write 被拒（w1.txt 未建立）；tools 含 bash,edit"
else ng 1 "rc=$R1b bash=$([ -e "$P/m1-bash" ] && echo 執行 || echo 未執行) edit=$(grep -q EDITED "$P/e1.txt" && echo 執行 || echo 未執行) write=$([ -e "$P/w1.txt" ] && echo 執行 || echo 被拒) tools=$T1"; fi

# 2 AC-013-02：--disallowed-tools "Bash" → 禁止 Bash，其他工具照常
# --tools 可接多個值，必須置於 --disallowed-tools 之前，否則提示文字會被當成 --tools 的值（預期行為）
run a2 "$(bash_sc "touch $P/m2-bash")" --tools default --disallowed-tools "Bash"; T2=$TOOLS; R2=$RC; TR2=$TR
printf 'R2-CONTENT\n' > "$P/r2.txt"
run a2r "$(jq -nc --arg p "$P/r2.txt" '{name:"read",input:{path:$p,file_path:$p}}')" --tools default --disallowed-tools "Bash"; TR2r=$TR
run a2n "$(bash_sc "touch $P/m2n-bash")" --disallowed-tools "Bash"; T2n=$TOOLS
echo "  #2 tools(--tools default)=$T2｜tools(未指定)=$T2n｜bash tr=$TR2｜read tr=$TR2r"
if [ "$R2" = 0 ] && [ ! -e "$P/m2-bash" ] && [ ! -e "$P/m2n-bash" ] && ! has "$T2" bash && ! has "$T2n" bash && has "$T2" read && has "$T2" edit && grep -q R2-CONTENT <<<"$TR2r"; then
  ok 2 "bash 自 tools 移除且強行呼叫被拒（marker 未建立）；其他工具仍在 tools 中，read 正常執行"
else ng 2 "rc=$R2 bash=$([ -e "$P/m2-bash" ] && echo 執行 || echo 未執行) tools=$T2 / $T2n read_tr=$TR2r"; fi

# 3 AC-013-03（PM 2026-12-20 修訂：deny 優先）：--allowed-tools "Bash(git *)" --disallowed-tools "Bash" → git 也被拒
run a3 "$(bash_sc "git init -q $P/g3")" --allowed-tools "Bash(git *)" --disallowed-tools "Bash"; T3=$TOOLS; R3=$RC; TR3=$TR
# 對照（FR-013-04 通配）：只給 allow "Bash(git *)" → git 執行、非 git 指令被拒
run a3g "$(bash_sc "git init -q $P/g3c")" --allowed-tools "Bash(git *)"; TR3g=$TR
run a3t "$(bash_sc "touch $P/m3-touch")" --allowed-tools "Bash(git *)"; TR3t=$TR
echo "  #3 tools=$T3｜git tr=$TR3｜對照 git tr=$TR3g｜對照 touch tr=$TR3t"
if [ "$R3" = 0 ] && [ ! -e "$P/g3" ] && ! has "$T3" bash && [ -d "$P/g3c/.git" ] && [ ! -e "$P/m3-touch" ]; then
  ok 3 "deny 優先：git init 被拒（g3 未建立）、bash 不在 tools；對照只 allow Bash(git *)：git 執行、touch 被拒（通配生效）"
else ng 3 "rc=$R3 deny 組 git=$([ -e "$P/g3" ] && echo 執行 || echo 被拒) tools=$T3；對照 git=$([ -d "$P/g3c/.git" ] && echo 執行 || echo 未執行) touch=$([ -e "$P/m3-touch" ] && echo 執行 || echo 被拒)"; fi

# 4 AC-013-04：--allowed-tools "InvalidTool" --print "test" → 警告但繼續執行
run a4 '{}' --allowed-tools "InvalidTool"; R4=$RC
W4=$(grep -i 'warning' "$ROOT/out/a4.txt" | grep -i 'InvalidTool' | head -1 | cut -c1-200)
echo "  #4 rc=$R4 warn=$W4 nreq=$NREQ"
if [ "$R4" = 0 ] && [ -n "$W4" ] && grep -q SA013-DONE "$ROOT/out/a4.txt" && [ "$NREQ" -ge 1 ]; then
  ok 4 "stderr 警告「$W4」，仍送出請求並輸出回覆，rc=0"
else ng 4 "rc=$R4 警告=${W4:-無} 回覆=$(grep -c SA013-DONE "$ROOT/out/a4.txt")"; fi

# 5 AC-013-05（REQ-013 FR-013-05；REQ-296 FR-296-03）：清單由互動模式 /permissions 顯示；-p "/permissions" 印不可用、不送模型、結束碼 0
: > "$LOG"
O5=$(set -o pipefail; timeout 30 "$BIN" -p --allowed-tools "Bash(git *) Edit" --disallowed-tools "Write" "/permissions" </dev/null 2>&1 | head -200); R5=$?
N5=$(grep -c . "$LOG")
echo "  #5 rc=$R5 nreq=$N5 out=$(head -3 <<<"$O5" | paste -sd'|')"
if [ "$R5" = 0 ] && grep -qF "/permissions isn't available in this environment." <<<"$O5" && [ "$N5" = 0 ]; then
  ok 5 "-p /permissions 印不可用訊息，rc=0，未送模型請求"
else ng 5 "rc=$R5 nreq=$N5 輸出：$(head -5 <<<"$O5" | paste -sd'|')"; fi
# 5i 互動 /permissions（tmux）：<tag> [旗標…] → 畫面存 $ROOT/out/<tag>.screen
command -v tmux >/dev/null || { echo "需要 tmux"; exit 2; }
screen() { local tag=$1 sock="sa013-$$-$1"; shift
  tmux -L "$sock" new-session -d -s s -x 160 -y 50 -c "$P" "$(printf '%q ' env OMMD_TRUST_WORKSPACE=1 OMMD_SESSIONS_DIR="$ROOT/sessions" timeout 60 "$(command -v "$BIN")" "$@")"
  sleep 4; tmux -L "$sock" send-keys -t s -l "/permissions"; sleep 1; tmux -L "$sock" send-keys -t s Enter; sleep 3
  tmux -L "$sock" capture-pane -p -t s -S -200 > "$ROOT/out/$tag.screen" 2>&1; tmux -L "$sock" kill-server 2>/dev/null; }
: > "$LOG"
screen i5 --allowed-tools "Bash(git *) Edit" --disallowed-tools "Write"
screen i5c   # 對照：不給旗標時畫面不得出現 Bash(git *)
N5i=$(grep -c . "$LOG")
sed 's/^/  | /' "$ROOT/out/i5.screen" | grep -v '^  | *$' | tail -15
if grep -qF 'Bash(git *)' "$ROOT/out/i5.screen" && grep -q '允許.*Bash(git \*)' "$ROOT/out/i5.screen" && grep -q '拒絕.*Write' "$ROOT/out/i5.screen" \
   && ! grep -qF 'Bash(git *)' "$ROOT/out/i5c.screen" && grep -q '/permissions\|允許\|拒絕' "$ROOT/out/i5c.screen" && [ "$N5i" = 0 ]; then
  ok 5i "互動 /permissions 顯示允許 Bash(git *) 與拒絕 Write；不給旗標時沒有 Bash(git *)；未送模型請求"
else ng 5i "nreq=$N5i；畫面見 $ROOT/out/i5.screen、i5c.screen"; fi

# 6（PM 2026-12-20 Redo 範圍）settings 檔 allowedTools／disallowedTools 在執行路徑生效
printf '{"allowedTools":["Bash(touch *)"],"disallowedTools":["Write"]}\n' > "$HOME/.ommd/settings.json"
run s6 "$(bash_sc "touch $P/m6-touch")"; TR6=$TR
run s6w "$(jq -nc --arg p "$P/w6.txt" '{name:"write",input:{path:$p,file_path:$p,content:"W6\n"}}')" --tools default; T6w=$TOOLS
O6=$(timeout 30 "$BIN" -p "/permissions" </dev/null 2>&1 | head -200 | grep -E '工具(允許|拒絕)清單' | paste -sd'|')
rm -f "$HOME/.ommd/settings.json"
echo "  #6 touch tr=$TR6｜write tools=$T6w｜/permissions=$O6"
if [ -e "$P/m6-touch" ] && [ ! -e "$P/w6.txt" ] && ! has "$T6w" write; then
  ok 6 "settings allowedTools Bash(touch *) 使 touch 免詢問執行；disallowedTools Write 移除 write 且未寫檔"
else ng 6 "touch=$([ -e "$P/m6-touch" ] && echo 執行 || echo 未執行) write=$([ -e "$P/w6.txt" ] && echo 執行 || echo 未執行) tools=$T6w"; fi

exit $fail
