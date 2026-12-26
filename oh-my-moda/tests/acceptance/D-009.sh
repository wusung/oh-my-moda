#!/usr/bin/env bash
# 驗收腳本 D-009（交接：/home/ubuntu/Workspace/oh-my-moda/handoff/D-009-merge-platform.md、/home/ubuntu/Workspace/oh-my-moda/handoff/D-009-qa-retest.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# D-009：deny/auto 權限路徑的拒絕／放行訊息不得殘留「Manual 模式：需逐次核准」（修正後中性說詞 per-call approval required）。
# 重驗版（2026-12-20，部署 0.9.0-rc.1 @ eddb77829）：
#   - 隔離 HOME（INCIDENT-claude-json-purge）：HOME=$SB/D-009-home。
#   - 127.0.0.1 stub 取代真模型：第一輪回 bash tool_use（echo hello-from-check），收到 tool_result 後回 D009-DONE；
#     判定依「工具回傳原文」：stub 收到的 tool_result（送回模型的原文）＋ stream-json type=user 事件的 tool_result content；
#     模型 assistant 文字不作判定依據（PM 要求）。
#   - #3 module_lint 對部署版原始碼（git archive <部署 hash>）執行。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
info() { echo "INFO $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
BINP=$(command -v "$BIN") || { echo "找不到 $BIN"; exit 2; }
# 受測版本的 commit：取自受測執行檔 --version 對應的 tag（回歸用隔離 HOME，讀不到 deployed.json；且它只記主執行檔，不是各線的執行檔）
VER=$(timeout 20 "$BINP" --version </dev/null 2>/dev/null | grep -oE '[0-9]+\.[0-9]+\.[0-9]+(-rc\.[0-9]+)?' | head -1)
# 0.1.0 是未出版建置的預設版號（repo 裡剛好有同名的舊 tag），不能當成受測版本
if [ "$VER" != 0.1.0 ] && DEP=$(git -C "$SB" rev-parse -q --verify "refs/tags/v$VER^{commit}" 2>/dev/null); then DEP=${DEP:0:9}; DEPN="$DEP（v$VER）"
else DEP=$(git -C "$SB" rev-parse --short=9 HEAD 2>/dev/null); DEPN="$DEP（沙盒 HEAD；執行檔版本 ${VER:-不明} 沒有對應的 tag）"; fi
REAL_HOME=$HOME
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/D-009-home"; mkdir -p "$HOME/.ommd" || exit 2
ROOT=$(mktemp -d "$HOME/run-XXXXXX") || exit 2
mkdir -p "$ROOT/proj" "$ROOT/out" "$ROOT/req" "$ROOT/tools" || exit 2
SETTINGS="$ROOT/settings.json"; printf '{}\n' > "$SETTINGS"
export OMMD_API_KEY="d009-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="qa-d009-model"

echo "=== D-009 deny/auto 權限訊息不殘留 Manual 模式（bin=$BINP $(timeout 20 "$BINP" --version </dev/null 2>&1 | head -1)；受測原始碼=$DEPN；沙盒=$SB；HOME=$HOME）==="

# 1／2 cargo：沙盒不放行本地編譯（cargo-gate），CI 為最終判定。
skip 1 "cargo check --workspace --tests：沙盒不放行本地編譯（cargo-gate），CI 最終判定（見驗收檔 CI 證據）"
skip 2 "cargo test --workspace --no-fail-fast：同上，CI 最終判定（見驗收檔 CI 證據）"

# 3 module_lint 對部署版原始碼
SRC="$ROOT/src"; mkdir -p "$SRC"
if git -C "$SB" archive "$DEP" oh-my-moda/crates scripts 2>/dev/null | tar -x -C "$SRC" 2>/dev/null && [ -f "$SRC/scripts/module-baseline.json" ]; then
  out3=$(cd "$SRC" && timeout 60 python3 -I "$SRC/scripts/py/module_lint.py" --repo "$SRC" 2>&1 | tail -3)
  grep -q 'MODULE-LINT OK' <<<"$out3" && ok 3 "module_lint（受測版 $DEPN 原始碼）：$(tail -1 <<<"$out3")" || { ng 3 "module_lint（$DEPN）未顯示 MODULE-LINT OK：$out3"; }
else
  ng 3 "無法 git archive 受測版 $DEPN（沙盒 git 缺此 commit）"
fi

# stub
cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, REQD = sys.argv[1], sys.argv[2]
CMDF = sys.argv[3] if len(sys.argv) > 3 else ""   # 2026-12-24（REGRESS-37f7cf48f 第 3 項）：可由 run 指定 bash 命令；未設定＝echo hello-from-check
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
        self._json(200, {"data": [{"id": "qa-d009-model", "type": "model", "display_name": "qa-d009-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = json.loads(raw or b"{}"); model = req.get("model", "")
        if b"permission classifier" in raw:
            self.log({"kind": "classifier"}); blocks, stop = [{"type": "text", "text": "deny"}], "end_turn"
        else:
            trs = last_tool_results(req); rec = {"kind": "main", "tool_results": trs}
            if trs:
                blocks, stop = [{"type": "text", "text": "D009-DONE"}], "end_turn"
            else:
                name, key = None, "command"
                for t in req.get("tools", []) or []:
                    if t.get("name", "").lower() == "bash":
                        name = t["name"]; props = list(((t.get("input_schema") or {}).get("properties") or {}).keys())
                        key = "command" if "command" in props else (props[0] if props else "command")
                if name:
                    blocks, stop = [{"type": "tool_use", "id": "toolu_d009", "name": name, "input": {key: (open(CMDF).read().strip() if CMDF and os.path.exists(CMDF) else "echo hello-from-check")}}], "tool_use"
                    rec["tool_use"] = name
                else:
                    blocks, stop = [{"type": "text", "text": "STUB-NO-BASH-TOOL"}], "end_turn"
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
timeout 280 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$ROOT/req" "$ROOT/cmd" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
P='請用 Bash 工具執行：echo hello-from-check'

# run <tag> <ommd 參數…>：stream-json 輸出；TR_STUB＝stub 收到的 tool_result 原文；TR_SJ＝stream-json type=user 的 tool_result 原文；ALL＝stdout+stderr
run() { local tag=$1; shift; rm -f "$ROOT/req"/*
  timeout 60 "$BINP" --print "$P" --settings "$SETTINGS" --output-format stream-json --verbose "$@" </dev/null >"$ROOT/out/$tag.json" 2>"$ROOT/out/$tag.err"; RC=$?
  TR_STUB=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.kind=="main") | .tool_results[]?' "$f"; done)
  NCLS=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.kind=="classifier") | .n' "$f"; done | wc -l)
  TU=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.kind=="main") | .tool_use // empty' "$f"; done | head -1)
  TR_SJ=$(jq -rR 'fromjson? | select(.type=="user") | .message.content[]? | select(.type=="tool_result") | .content | if type=="array" then map(.text // "") | join("") else tostring end' "$ROOT/out/$tag.json" 2>/dev/null)
  ALL=$(cat "$ROOT/out/$tag.json" "$ROOT/out/$tag.err")
  echo "    [$tag] rc=$RC tool_use=${TU:-無} 分類器請求=$NCLS"
  echo "    [$tag] stub 收到 tool_result 原文：「$(tr '\n' ' ' <<<"$TR_STUB" | cut -c1-240)」"
  echo "    [$tag] stream-json tool_result 原文：「$(tr '\n' ' ' <<<"$TR_SJ" | cut -c1-240)」"
  grep -E 'Permission|permission|核准|Manual' "$ROOT/out/$tag.err" | head -4 | sed 's/^/      stderr| /'
}
MAN='Manual 模式|需逐次核准|Manual mode'

# 4 deny 路徑：拒絕且工具回傳原文不含 Manual 模式說詞
echo "== 4 --permission-prompts deny"
# 2026-12-24 修正（REGRESS-37f7cf48f 第 3 項；PM 裁決 Q1：唯讀命令在 deny 模式照常執行，不算拒絕案例）：改用非唯讀 touch，判定以是否建檔為準。
printf 'touch %s' "$ROOT/deny-check.txt" > "$ROOT/cmd"; rm -f "$ROOT/deny-check.txt"
run deny --permission-prompts deny
rm -f "$ROOT/cmd"
if [ -z "$TU" ] || [ -z "$TR_STUB$TR_SJ" ]; then
  ng 4 "未取得工具回傳原文（tool_use=${TU:-無}）"
elif [ -e "$ROOT/deny-check.txt" ]; then
  ng 4 "deny 路徑工具竟被執行（touch 已建檔）"
elif grep -qE "$MAN" <<<"$TR_STUB$TR_SJ$ALL"; then
  ng 4 "deny 路徑仍殘留 Manual 模式說詞：「$(grep -ohE ".{0,60}($MAN).{0,40}" <<<"$TR_STUB$TR_SJ$ALL" | head -1)」"
else
  ok 4 "deny 拒絕原文不含 Manual 模式說詞：「$(tr '\n' ' ' <<<"${TR_SJ:-$TR_STUB}" | cut -c1-200)」"
fi
grep -q 'per-call approval required' <<<"$TR_STUB$TR_SJ$ALL" && info 4b "deny 原文含中性說詞 per-call approval required" || info 4b "deny 原文未見 per-call approval required"

# 5 auto 路徑：放行且整體輸出（stdout+stderr）不含 Manual 模式說詞
echo "== 5 --permission-prompts auto"
run auto --permission-prompts auto
if ! grep -q 'hello-from-check' <<<"$TR_STUB$TR_SJ"; then
  ng 5 "auto 路徑未放行：tool_result「$(tr '\n' ' ' <<<"$TR_STUB" | cut -c1-200)」"
elif grep -qE "$MAN" <<<"$TR_STUB$TR_SJ$ALL"; then
  ng 5 "auto 路徑仍殘留 Manual 模式說詞：「$(grep -ohE ".{0,60}($MAN).{0,40}" <<<"$TR_STUB$TR_SJ$ALL" | head -1)」"
else
  ok 5 "auto 放行（tool_result 含 hello-from-check），stdout/stderr/tool_result 皆無 Manual 模式說詞"
fi

info D-070 "auto 路徑分類器請求 $NCLS 次（D-070 已知干擾，不判）"

# 對照（不判）：不帶 --permission-prompts（-p 隱含 deny）
echo "== 對照：-p 不帶 --permission-prompts"
run default
info C "-p 預設：Manual 說詞=$(grep -qE "$MAN" <<<"$TR_STUB$TR_SJ$ALL" && echo 有 || echo 無)；per-call=$(grep -q 'per-call approval required' <<<"$TR_STUB$TR_SJ$ALL" && echo 有 || echo 無)"

SHA1=$(rsha)
[ "$SHA0" = "$SHA1" ] && ok H "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（$SHA1）" || ng H "真實 HOME 設定 sha256 改變：前 $SHA0 後 $SHA1"
echo "=== 結束（fail=$fail；輸出 $ROOT/out）==="
exit $fail
