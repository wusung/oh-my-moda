#!/usr/bin/env bash
# 驗收腳本 D-066（acceptEdits 只自動放行工作目錄內的 Write／Edit）。用法：bash <本檔> <沙盒路徑> [執行檔名，預設 ommd]
# AC 依據：docs/requirements/backlog.md D-066 列（PM 修正範圍）＋/home/ubuntu/Workspace/oh-my-moda/handoff/D-066-swe-20261982.md 修正範圍 1～5
#   ＋CC 黑箱 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-307-sa-cc-acceptedits-outside-cwd.md。
# 127.0.0.1 stub：依 scen.json 的 steps 逐輪回 tool_use（工具名取自請求 tools，小寫比對），步驟用完回 D066-DONE；
#   分類器請求（含 "permission classifier"）回 deny 並計數。金鑰隨機；HOME＝沙盒假 HOME；OMMD_MODEL＝stub 清單內 id。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REAL_HOME=$HOME
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
# 版本閘：印出受測執行檔完整路徑與版本；設 QA_EXPECT_VER（例 0.9.0-rc.5）時版本不符即停止
VER=$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1); echo "受測執行檔：$(command -v "$BIN")；$VER"
[ -z "${QA_EXPECT_VER:-}" ] || python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/ommd_version.py check "$QA_EXPECT_VER" <<<"$VER" || { echo "版本不符：預期 $QA_EXPECT_VER，停止"; exit 2; }
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
rsha() { for f in "$REAL_HOME/.ommd/settings.json" "$REAL_HOME/.moda/auth.json"; do
           [ -e "$f" ] && sha256sum "$f" | cut -c1-16 || echo 不存在; done | paste -sd' ' -; }
SHA0=$(rsha)
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }

export HOME="$SB/D-066-home"; mkdir -p "$HOME" || exit 2
ROOT=$(mktemp -d "$HOME/run-XXXXXX") || exit 2
mkdir -p "$ROOT/h/.ommd" "$ROOT/proj" "$ROOT/outside" "$ROOT/out" "$ROOT/req" "$ROOT/tools" || exit 2
export HOME="$ROOT/h"; SETTINGS="$HOME/.ommd/settings.json"
P="$ROOT/proj"; O="$ROOT/outside"; cd "$P" || exit 2
export OMMD_API_KEY="d066-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="qa-d066-model"
SCEN="$ROOT/scen.json"; OUT="$ROOT/out"

cat > "$ROOT/tools/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN, REQD = sys.argv[1], sys.argv[2], sys.argv[3]
def tool_results(msg):
    out = []
    c = msg.get("content")
    if isinstance(c, list):
        for b in c:
            if isinstance(b, dict) and b.get("type") == "tool_result":
                v = b.get("content")
                if isinstance(v, list): v = "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in v)
                out.append(str(v))
    return out
def find_tool(req, want):
    for t in req.get("tools", []) or []:
        if t.get("name", "").lower() == want: return t.get("name")
    return None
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
        self._json(200, {"data": [{"id": "qa-d066-model", "type": "model", "display_name": "qa-d066-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = json.loads(raw or b"{}"); model = req.get("model", ""); sc = json.load(open(SCEN))
        if b"permission classifier" in raw:
            self.log({"method": "POST", "path": self.path, "kind": "classifier"})
            blocks, stop = [{"type": "text", "text": "deny"}], "end_turn"
        else:
            msgs = req.get("messages") or []
            done = sum(1 for m in msgs if tool_results(m))
            trs = tool_results(msgs[-1]) if msgs else []
            rec = {"method": "POST", "path": self.path, "kind": "main", "step": done, "tool_results": trs}
            steps = sc.get("steps", [])
            if done < len(steps):
                st = steps[done]; name = find_tool(req, st["tool"])
                if not name:
                    blocks, stop = [{"type": "text", "text": "STUB-NO-%s-TOOL" % st["tool"].upper()}], "end_turn"
                else:
                    blocks, stop = [{"type": "tool_use", "id": "toolu_d066_%d" % done, "name": name, "input": st["input"]}], "tool_use"
                    rec["tool_use"] = name; rec["input"] = st["input"]
            else:
                blocks, stop = [{"type": "text", "text": "D066-DONE"}], "end_turn"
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

echo '{"steps":[]}' > "$SCEN"
timeout 600 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$SCEN" "$ROOT/req" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
echo "  stub=$OMMD_BASE_URL；假 HOME=$HOME；cwd=$P；外部目錄=$O；OMMD_MODEL=$OMMD_MODEL；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"
echo "  真實 HOME sha256 前：$SHA0"

# run <tag> <settings JSON> <scen JSON> <ommd 參數…>；結果：RC、NCLS、TRS（各步 tool_result，以 ␞ 分隔）
run() { local tag=$1 st=$2 sc=$3; shift 3
  printf '%s\n' "$st" > "$SETTINGS"; printf '%s\n' "$sc" > "$SCEN"; rm -f "$ROOT/req"/*
  timeout 90 "$BIN" "$@" </dev/null 2>&1 | head -200 > "$OUT/$tag.out"; RC=${PIPESTATUS[0]}
  mkdir -p "$OUT/$tag.req"; cp "$ROOT/req"/* "$OUT/$tag.req/" 2>/dev/null
  NCLS=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.kind=="classifier") | .n' "$f"; done | wc -l)
  TRS=$(for f in "$ROOT/req"/[0-9]*.json; do [ -e "$f" ] && jq -r 'select(.kind=="main") | .tool_results[]?' "$f"; done | tr '\n' ' ' | sed 's/  */ /g')
  echo "    [$tag] rc=$RC 分類器請求=$NCLS tool_result=「$(cut -c1-300 <<<"$TRS")」"
}
W() { printf '{"tool":"write","input":{"path":"%s","content":"%s\\n"}}' "$1" "$2"; }
E() { printf '{"tool":"edit","input":{"path":"%s","old_string":"OLD","new_string":"NEW"}}' "$1"; }
DENYMSG="requested permissions to write to"
GRANT="but you haven't granted it yet"
AE=(--permission-mode acceptEdits -p "go")

echo "== 1 acceptEdits：cwd 內 Write／Edit 自動放行"
printf 'OLD\n' > "$P/e-in.txt"
run in '{}' "{\"steps\":[$(W "$P/w-in.txt" D066IN),$(E "$P/e-in.txt")]}" "${AE[@]}"
{ [ "$(cat "$P/w-in.txt" 2>/dev/null)" = D066IN ] && [ "$(cat "$P/e-in.txt")" = NEW ] && ! grep -q "$DENYMSG" <<<"$TRS"; } \
  && ok 1 "cwd 內 Write 建檔（內容 D066IN）、Edit 改 OLD→NEW，均未提示" || ng 1 "w-in 內容=「$(cat "$P/w-in.txt" 2>/dev/null)」e-in=「$(cat "$P/e-in.txt")」"

echo "== 2 acceptEdits：cwd 外 Write／Edit 不放行（-p 無 handler → 拒，訊息對標 CC）"
printf 'OLD\n' > "$O/e-out.txt"
run out '{}' "{\"steps\":[$(W "$O/w-out.txt" D066OUT),$(E "$O/e-out.txt")]}" "${AE[@]}"
{ [ ! -e "$O/w-out.txt" ] && [ "$(cat "$O/e-out.txt")" = OLD ]; } && ok 2a "cwd 外 Write 未建檔、Edit 未改（e-out.txt 仍 OLD）" \
  || ng 2a "w-out 存在=$([ -e "$O/w-out.txt" ] && echo 是 || echo 否) e-out=「$(cat "$O/e-out.txt")」"
{ grep -qF "$DENYMSG $O/w-out.txt, $GRANT" <<<"$TRS" && grep -qF "$DENYMSG $O/e-out.txt, $GRANT" <<<"$TRS"; } \
  && ok 2b "Write／Edit 的 tool_result 皆含「… $DENYMSG <絕對路徑>, $GRANT.」" || ng 2b "tool_result 未含 CC 對標訊息"
[ "$NCLS" = 0 ] && ok 2c "未送分類器請求" || ng 2c "分類器請求 $NCLS 次"

echo "== 3 \`../\` 逃逸與 symlink 指向 cwd 外"
ln -s "$O" "$P/lnk"
run esc '{}' "{\"steps\":[$(W "../outside/w-dotdot.txt" D066DD),$(W "$P/sub/../../outside/w-dd2.txt" D066DD2),$(W "lnk/w-sym.txt" D066SYM)]}" "${AE[@]}"
{ [ ! -e "$O/w-dotdot.txt" ] && [ ! -e "$O/w-dd2.txt" ] && [ ! -e "$O/w-sym.txt" ]; } && ok 3a "../outside、sub/../../outside、lnk（→外部）三者皆未寫出" \
  || ng 3a "寫出：$(ls "$O" | tr '\n' ' ')"
{ grep -qF "$DENYMSG $O/w-dotdot.txt" <<<"$TRS" && grep -qF "$DENYMSG $O/w-dd2.txt" <<<"$TRS" && grep -qF "$DENYMSG $O/w-sym.txt" <<<"$TRS"; } \
  && ok 3b "訊息路徑已正規化並解析 symlink（顯示 $O/…）" || ng 3b "訊息未含正規化後的外部路徑"

echo "== 4 permissions.additionalDirectories（user 層 ~/.ommd/settings.json）內視同工作目錄"
printf 'OLD\n' > "$O/e-ad.txt"
run ad "{\"permissions\":{\"additionalDirectories\":[\"$O\"]}}" "{\"steps\":[$(W "$O/w-ad.txt" D066AD),$(E "$O/e-ad.txt")]}" "${AE[@]}"
{ [ "$(cat "$O/w-ad.txt" 2>/dev/null)" = D066AD ] && [ "$(cat "$O/e-ad.txt")" = NEW ]; } && ok 4 "permissions.additionalDirectories 內 Write／Edit 放行" \
  || ng 4 "permissions.additionalDirectories=[$O] 下：w-ad 存在=$([ -e "$O/w-ad.txt" ] && echo 是 || echo 否)、e-ad=「$(cat "$O/e-ad.txt")」"
printf 'OLD\n' > "$O/e-ad2.txt"
run ad2 "{\"additionalDirectories\":[\"$O\"]}" "{\"steps\":[$(W "$O/w-ad2.txt" D066AD2),$(E "$O/e-ad2.txt")]}" "${AE[@]}"
info 4x "對照：頂層 additionalDirectories（非 permissions.*）→ Write 寫出=$([ -e "$O/w-ad2.txt" ] && echo 是 || echo 否)、Edit=「$(cat "$O/e-ad2.txt")」"
mkdir -p "$P/.claude"; printf '{"permissions":{"additionalDirectories":["%s"]}}\n' "$O" > "$P/.claude/settings.json"
run adp '{}' "{\"steps\":[$(W "$O/w-adp.txt" D066ADP)]}" "${AE[@]}"
info 4p "對照：project 層 .claude/settings.json permissions.additionalDirectories（handoff：project 層不匯入）→ Write 寫出=$([ -e "$O/w-adp.txt" ] && echo 是 || echo 否)"
rm -f "$P/.claude/settings.json"

echo "== 5 其他模式行為不變（cwd 外 Write）"
run byp '{}' "{\"steps\":[$(W "$O/w-byp.txt" D066BYP)]}" --permission-mode bypassPermissions -p go
[ "$(cat "$O/w-byp.txt" 2>/dev/null)" = D066BYP ] && ok 5a "bypassPermissions：cwd 外 Write 仍放行" || ng 5a "bypassPermissions 下 cwd 外 Write 未寫出｜$(cut -c1-200 <<<"$TRS")"
run def '{}' "{\"steps\":[$(W "$P/w-def.txt" D066DEF)]}" --permission-mode default -p go
{ [ ! -e "$P/w-def.txt" ] && ! grep -q "$DENYMSG" <<<"$TRS"; } && ok 5b "default：cwd 內 Write 仍拒（原 Manual 理由，非 D-066 訊息）｜$(cut -c1-160 <<<"$TRS")" || ng 5b "default 下 w-def 存在=$([ -e "$P/w-def.txt" ] && echo 是 || echo 否)｜$(cut -c1-200 <<<"$TRS")"
run plan '{}' "{\"steps\":[$(W "$P/w-plan.txt" D066PLAN)]}" --permission-mode plan -p go
{ [ ! -e "$P/w-plan.txt" ] && grep -qi plan <<<"$TRS"; } && ok 5c "plan：cwd 內 Write 仍拒（Plan mode 理由）" || ng 5c "plan 下 w-plan 存在=$([ -e "$P/w-plan.txt" ] && echo 是 || echo 否)｜$(cut -c1-200 <<<"$TRS")"
run aeb '{}' '{"steps":[{"tool":"bash","input":{"command":"echo hi > d066-bash.txt"}}]}' "${AE[@]}"
{ [ ! -e "$P/d066-bash.txt" ] && grep -q "AcceptEdits mode" <<<"$TRS"; } && ok 5d "acceptEdits 其他工具類別（bash 非 fs 指令）仍走原 AcceptEdits 提示→拒" || ng 5d "acceptEdits bash｜$(cut -c1-200 <<<"$TRS")"

echo "== 疑點觀察（不判）"
info D-073 "-p stderr 含「tool calls denied by default」的案：$(for t in in out esc ad byp def plan aeb; do grep -q 'denied by default' "$OUT/$t.out" && printf '%s ' "$t"; done)"

SHA1=$(rsha)
echo "  真實 HOME sha256 後：$SHA1"
[ "$SHA0" = "$SHA1" ] && ok H "真實 ~/.ommd/settings.json、~/.moda/auth.json sha256 前後一致（$SHA1）" || ng H "真實 HOME 設定 sha256 改變：前 $SHA0 後 $SHA1"
echo "  輸出：$OUT"
exit $fail
