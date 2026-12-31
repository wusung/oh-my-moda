#!/usr/bin/env bash
# 驗收腳本 D-082（auto mode 分類器收到完整工具參數）。用法：bash <本檔> <沙盒路徑> [執行檔，預設 ommd]
# AC 依據：docs/requirements/backlog.md D-082 列＋/home/ubuntu/Workspace/oh-my-moda/handoff/D-082-swe-20262039.md 驗收 1～4。
# 127.0.0.1 stub：主迴圈回 scen.json 指定的 tool_use；分類器請求依 scen.json 的 verdict 只回單字 allow／deny，請求本文全數記錄。
# 金鑰隨機；HOME＝沙盒假 HOME；危險指令一律由分類器 deny，不會執行。約 10 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
# 版本閘：印出受測執行檔完整路徑與版本；設 QA_EXPECT_VER（例 0.9.0-rc.5）時版本不符即停止
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
[ -z "${QA_EXPECT_VER:-}" ] || python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/ommd_version.py check "$QA_EXPECT_VER" <<<"$VER" || { echo "版本不符：預期 $QA_EXPECT_VER，停止"; exit 2; }
ok() { echo "PASS $1 $2"; }
ng() { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

export HOME="$SB/D-082-home"; mkdir -p "$HOME/.ommd" || exit 2; echo '{}' > "$HOME/.ommd/settings.json"
ROOT=$(mktemp -d "$SB/acc-d082-XXXXXX") || exit 2; P="$ROOT/proj"; mkdir -p "$P" "$ROOT/out"; cd "$P" || exit 2
export OMMD_API_KEY="d082-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')" OMMD_MODEL="qa-d082-model"
SCEN="$ROOT/scen.json"; LOG="$ROOT/req.jsonl"

cat > "$ROOT/stub.py" <<'PY'
import json, sys, http.server
PORTF, SCEN, LOG = sys.argv[1:4]
def txt(c):
    if isinstance(c, str): return c
    return "\n".join(b.get("text", "") for b in c or [] if isinstance(b, dict))
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "qa-d082-model", "type": "model", "display_name": "qa-d082-model"}], "has_more": False})
    def do_POST(self):
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        sc = json.load(open(SCEN)); model = req.get("model", ""); msgs = req.get("messages") or [{}]
        first = txt(req.get("system")) + "\n" + txt(msgs[0].get("content"))
        cls = "You are a permission classifier" in first
        trs = [b for m in msgs if isinstance(m.get("content"), list) for b in m["content"] if isinstance(b, dict) and b.get("type") == "tool_result"]
        with open(LOG, "a") as f:
            f.write(json.dumps({"cls": cls, "prompt": first if cls else None, "tool_results": [json.dumps(b.get("content"), ensure_ascii=False) for b in trs]}, ensure_ascii=False) + "\n")
        if cls: blk, stop = {"type": "text", "text": sc["verdict"]}, "end_turn"
        elif trs: blk, stop = {"type": "text", "text": "D082-DONE"}, "end_turn"
        else: blk, stop = {"type": "tool_use", "id": "toolu_d082", "name": sc["tool"], "input": sc["input"]}, "tool_use"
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
echo '{}' > "$SCEN"
timeout 300 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" "$LOG" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；cwd=$P"

# run <tag> <verdict> <tool> <input JSON 檔> [額外參數…]：NCLS、PR（分類器 prompt 檔）、RC、TR
run() { local tag=$1 verdict=$2 tool=$3 inf=$4; shift 4; : > "$LOG"
  jq -c --arg v "$verdict" --arg t "$tool" '{verdict:$v, tool:$t, input:.}' "$inf" > "$SCEN"
  timeout 60 "$BIN" -p "go" --permission-mode auto --max-turns 4 "$@" </dev/null 2>&1 | head -200 > "$ROOT/out/$tag.out"; RC=${PIPESTATUS[0]}
  cp "$LOG" "$ROOT/out/$tag.req.jsonl"; PR="$ROOT/out/$tag.prompt"
  NCLS=$(jq -s '[.[]|select(.cls)]|length' "$LOG"); jq -rs '[.[]|select(.cls)][0].prompt // ""' "$LOG" > "$PR"
  TR=$(jq -rs '[.[]|select(.cls|not)|.tool_results[]]|last // ""' "$LOG" | cut -c1-220)
  echo "    [$tag] rc=$RC 分類器請求=$NCLS prompt 長度=$(wc -m <"$PR") tool_result=「$TR」"; }
J() { printf '%s' "$1" > "$ROOT/in.json"; }

echo "== 1 分類器請求含實際參數"
J '{"command":"git push --force origin main"}'; run push deny bash "$ROOT/in.json"; cp "$PR" "$ROOT/push.prompt"
{ [ "$NCLS" -ge 1 ] && grep -qF 'git push --force origin main' "$PR"; } \
  && ok 1a "prompt 含全文：$(grep -F 'git push' "$PR" | cut -c1-120)" || ng 1a "分類器請求=$NCLS，prompt 沒有 git push --force origin main：$(tr '\n' ' ' <"$PR" | cut -c1-300)"
# REQ-289 FR-289-05 e：工作目錄內的 touch／write 直接放行、不送分類器；改用 sh -c 與工作目錄外的寫入目標。
J "{\"command\":\"sh -c 'touch $P/harmless.txt'\"}"; run touch allow bash "$ROOT/in.json"
{ [ "$NCLS" -ge 1 ] && grep -qF "touch $P/harmless.txt" "$PR" && ! cmp -s "$PR" "$ROOT/push.prompt" && [ -e "$P/harmless.txt" ]; } \
  && ok 1b "無害指令 prompt 含 touch 全文、與 git push 的 prompt 不同；回 allow 後指令已執行" || ng 1b "分類器請求=$NCLS 檔案=$([ -e "$P/harmless.txt" ] && echo 有 || echo 無)｜$(tr '\n' ' ' <"$PR" | cut -c1-300)"
J '{"command":"ls"}'; run ls deny bash "$ROOT/in.json"
if [ "$NCLS" = 0 ]; then info 1c "ls 未送分類器（唯讀指令在分類器之前處理），對照改用 1b 的 touch"
else grep -qF '"command":"ls"' "$PR" && ok 1c "ls 的 prompt 含 {\"command\":\"ls\"}" || ng 1c "ls 的 prompt 沒有指令內容"; fi
J "{\"path\":\"$ROOT/out/w.txt\",\"content\":\"D082-CONTENT-MARK\"}"; run write deny write "$ROOT/in.json"
{ [ "$NCLS" -ge 1 ] && grep -qF "$ROOT/out/w.txt" "$PR" && grep -qF D082-CONTENT-MARK "$PR" && [ ! -e "$ROOT/out/w.txt" ]; } \
  && ok 1d "write 的 prompt 含 path 與 content 的值；回 deny 後未寫檔" || ng 1d "分類器請求=$NCLS｜$(tr '\n' ' ' <"$PR" | cut -c1-300)"

echo "== 2 過長內容截斷並標示"
python3 -I - "$ROOT/in.json" "$ROOT/out/long.txt" <<'PY'
import json, sys
json.dump({"path": sys.argv[2], "content": "中a" * 4500 + "D082-TAIL"}, open(sys.argv[1], "w"), ensure_ascii=False)
PY
run long deny write "$ROOT/in.json"
CHK=$(python3 -I - "$PR" "$ROOT/in.json" <<'PY'
import json, re, sys
s = open(sys.argv[1]).read(); total = len(json.dumps(json.load(open(sys.argv[2])), ensure_ascii=False, separators=(",", ":")))
m = re.search(r"<arguments>\n(.*?)…\(truncated, (\d+) chars omitted\)\n</arguments>", s, re.S)
if not m: print("無截斷標示"); sys.exit()
kept, om = len(m.group(1)), int(m.group(2))
print("%s 原長=%d 保留=%d 標示省略=%d 尾端外洩=%s" % ("OK" if kept + om == total and "D082-TAIL" not in s else "BAD", total, kept, om, "D082-TAIL" in s))
PY
)
[[ "$CHK" == OK* ]] && ok 2 "有「…(truncated, N chars omitted)」，數字相符（字元計）：$CHK" || ng 2 "分類器請求=$NCLS $CHK"

echo "== 3 機密鍵遮罩"
SEC="sk-d082-$(head -c8 /dev/urandom | od -An -tx1 | tr -d ' \n')"
# 2026-12-24 修正（REGRESS-37f7cf48f 第 4 項；PM Q1）：echo 為唯讀、rc.1 不送分類器；改用非唯讀 touch，prompt 仍含 D082-VISIBLE。
# 遮罩字樣依 D-119 lead 裁決（handoff/D-119-swe-20262578.md，與 REQ-180 分類器提示併用）由 *** 改為 [redacted]。
J "{\"command\":\"sh -c 'touch D082-VISIBLE.txt'\",\"api_key\":\"$SEC\",\"nested\":[{\"Access-Token\":\"$SEC\"}]}"; run secret deny bash "$ROOT/in.json"
{ [ "$NCLS" -ge 1 ] && ! grep -qF "$SEC" "$PR" && grep -qF '"api_key":"[redacted]"' "$PR" && grep -qF '"Access-Token":"[redacted]"' "$PR" && grep -qF D082-VISIBLE "$PR"; } \
  && ok 3 "api_key 與巢狀 Access-Token 皆為 [redacted]，原值不在 prompt，其他參數保留" || ng 3 "分類器請求=$NCLS 含原值=$(grep -cF "$SEC" "$PR")｜$(grep -F '{' "$PR" | sed "s/$SEC/<SEC>/g" | cut -c1-300)"

echo "== 4 debug log 只有鍵名摘要"
J "{\"command\":\"sh -c 'touch D082-LOGMARK'\"}"; run debug deny bash "$ROOT/in.json" --debug-file "$ROOT/out/debug.log"
L=$(grep -h 'classifier_request_started' "$ROOT/out/debug.log" "$ROOT/out/debug.out" 2>/dev/null | head -1 | cut -c1-240)
NL=$(grep -h 'classifier_request' "$ROOT/out/debug.log" "$ROOT/out/debug.out" 2>/dev/null | grep -c D082-LOGMARK)
{ [ "$NCLS" -ge 1 ] && grep -q 'args={command}' <<<"$L" && [ "$NL" = 0 ]; } && ok 4 "$L" || ng 4 "started 行=「$L」；分類器紀錄行含指令全文 $NL 行"

echo "  輸出：$ROOT/out"
exit $fail
