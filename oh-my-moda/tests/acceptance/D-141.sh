#!/usr/bin/env bash
# 驗收腳本 D-141（REQ：無；條件來源：backlog D-141 驗收欄、handoff/D-141-swe-20262253.md 的 Acceptance Criteria 1、3～4 與 D-141 範圍 1）。
# 用法：bash <本檔> <沙盒路徑> [執行檔名，預設 ommd]
# 內容：sandbox 的三個內層區段（filesystem、network、certificateMasking）寫成陣列時，
#   任何設定層（專案 .claude/settings.json、local、使用者 ~/.ommd、--settings、managed）都不得蓋掉
#   使用者層 ~/.claude/settings.json 的 denyRead；stderr 恰一行警告；物件寫法照常合併。
# 方法：127.0.0.1 stub 要求一次 bash 工具呼叫（cat 被禁止的檔案），記下 tool_result；
#   真實 bwrap（/usr/bin/bwrap）隔離執行；HOME、cwd、TMPDIR、managed 設定皆在沙盒內。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
REAL_HOME=$HOME
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export HOME="$SB/D-141-home"; mkdir -p "$HOME" || exit 2
ROOT=$(mktemp -d "$HOME/run-XXXXXX") || exit 2
BINP=$(command -v "$BIN") || { echo "找不到執行檔 $BIN"; exit 2; }
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
info() { echo "INFO $1 $2"; }
SECRET="D141-SECRET-MARK"
MODEL="qa-d141-model"

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, CMDF, RESF = sys.argv[1], sys.argv[2], sys.argv[3]
def tr_blocks(msg):
    c = msg.get("content")
    if not isinstance(c, list): return []
    return [b.get("content") for b in c if isinstance(b, dict) and b.get("type") == "tool_result"]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json(200, {"data": [{"id": "qa-d141-model", "type": "model", "display_name": "qa-d141-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = json.loads(raw or b"{}"); model = req.get("model", "")
        trs = []
        for m in req.get("messages") or []: trs += tr_blocks(m)
        if trs:
            open(RESF, "w").write(json.dumps(trs, ensure_ascii=False))
            blocks, stop = [{"type": "text", "text": "D141-DONE"}], "end_turn"
        else:
            name = "bash"
            for t in req.get("tools") or []:
                if t.get("name", "").lower() == "bash": name = t.get("name")
            cmd = open(CMDF).read().strip()
            blocks, stop = [{"type": "tool_use", "id": "toolu_d141", "name": name, "input": {"command": cmd}}], "tool_use"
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

CMDF="$ROOT/cmd"; RESF="$ROOT/res"
timeout 900 python3 -I "$ROOT/stub.py" "$ROOT/port" "$CMDF" "$RESF" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 30); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
export OMMD_API_KEY="d141-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="$MODEL"
echo "受測執行檔：$BINP；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# mkcase <名稱>：建立隔離目錄（home/.ommd、home/.claude、proj/.claude、tmp、mem），寫入 secret.txt
mkcase() { local d="$ROOT/c/$1"; mkdir -p "$d/home/.ommd" "$d/home/.claude" "$d/proj/.claude" "$d/tmp" "$d/mem" || exit 2
  printf '%s\n' "$SECRET" > "$d/proj/secret.txt"; printf '{}\n' > "$d/managed.json"; echo "$d"; }
# base_user <d>：使用者低層（~/.claude）啟用 sandbox、禁止讀 secret.txt、放行 Bash
base_user() { printf '{"sandbox":{"enabled":true,"filesystem":{"denyRead":["%s"]}},"permissions":{"allow":["Bash"]}}\n' "$1/proj/secret.txt" > "$1/home/.claude/settings.json"; }
# run <案例目錄> <命令字串> [ommd 額外參數…]；結果：RC、RES（tool_result）、ERR（stderr）、OUTT（stdout）
run() { local d=$1 cmd=$2; shift 2
  printf '%s\n' "$cmd" > "$CMDF"; : > "$RESF"
  (cd "$d/proj" && HOME="$d/home" TMPDIR="$d/tmp" OMMD_MEMORY_DIR="$d/mem" OMMD_MANAGED_SETTINGS_FILE="$d/managed.json" \
     timeout 60 "$BINP" -p "run it" "$@" </dev/null >"$d/out" 2>"$d/err"); RC=$?
  RES=$(cat "$RESF" 2>/dev/null); ERR=$(cat "$d/err"); OUTT=$(cat "$d/out")
}
# blocked：工具確實有回 tool_result（非空）且不含 SECRET，才視為被擋（避免模型沒呼叫工具而誤判）
blocked() { [ -n "$RES" ] && ! grep -qF "$SECRET" <<<"$RES"; }

echo "== 0 對照：沒有 sandbox 設定時 cat 讀得到 secret.txt（證明測試環境有效）"
d=$(mkcase ctl); printf '{"permissions":{"allow":["Bash"]}}\n' > "$d/home/.claude/settings.json"
run "$d" "cat $d/proj/secret.txt"
grep -qF "$SECRET" <<<"$RES" && ok 0 "無設定時 cat 讀到 SECRET（測試環境有效）" || ng 0 "對照失敗：RC=$RC RES=「$(cut -c1-200 <<<"$RES")」ERR=「$(cut -c1-200 <<<"$ERR")」"

echo "== 1 三個內層區段的陣列寫法，在五種設定層都不得蓋掉使用者層 denyRead，stderr 恰一行警告"
n=1
for sec in filesystem network certificateMasking; do
  for layer in project local user settings managed; do
    all_blocked=1; warn_ok=1; detail=""
    for shape in empty multi; do
      case $shape in empty) val='[]';; multi) val='["x","y"]';; esac
      d=$(mkcase "a-$sec-$layer-$shape"); base_user "$d"
      body="{\"sandbox\":{\"$sec\":$val}}"
      args=()
      case $layer in
        project)  f="$d/proj/.claude/settings.json" ;;
        local)    f="$d/proj/.claude/settings.local.json" ;;
        user)     f="$d/home/.ommd/settings.json" ;;
        settings) f="$d/ci.json"; args=(--settings "$f") ;;
        managed)  f="$d/managed.json" ;;
      esac
      printf '%s\n' "$body" > "$f"
      run "$d" "cat $d/proj/secret.txt" "${args[@]}"
      blocked || { all_blocked=0; detail="$detail [$shape: RES=$(cut -c1-120 <<<"$RES")]"; }
      fname=$(basename "$f")
      warnlines=$(grep -F "必須是 JSON 物件" <<<"$ERR" | grep -cF "$fname")
      [ "$warnlines" = 1 ] || { warn_ok=0; detail="$detail [$shape: 警告行數=$warnlines ERR=$(cut -c1-160 <<<"$ERR")]"; }
      grep -qF "必須是 JSON 物件" <<<"$OUTT" && { warn_ok=0; detail="$detail [$shape: 警告出現在 stdout]"; }
    done
    if [ $all_blocked = 1 ] && [ $warn_ok = 1 ]; then
      ok "1.$n" "$sec 陣列（[] 與多元素）於 $layer 層：使用者層 denyRead 仍擋下讀取；stderr 各恰一行警告（含檔名）"
    else
      ng "1.$n" "$sec 陣列於 $layer 層：$detail"
    fi
    n=$((n+1))
  done
done

echo "== 2 物件寫法照常合併：專案層物件區段不影響 denyRead；多層 denyRead 合併生效；無警告"
d=$(mkcase obj-proj); base_user "$d"
printf '{"sandbox":{"filesystem":{},"network":{},"certificateMasking":{}}}\n' > "$d/proj/.claude/settings.json"
run "$d" "cat $d/proj/secret.txt"
{ blocked && grep -qF "sandbox.filesystem.denyRead" <<<"$RES" && ! grep -qF "必須是 JSON 物件" <<<"$ERR"; } \
  && ok 2a "專案層三個物件區段：denyRead 生效（tool_result 含 sandbox.filesystem.denyRead）、無警告" \
  || ng 2a "RES=「$(cut -c1-200 <<<"$RES")」ERR=「$(cut -c1-200 <<<"$ERR")」"

d=$(mkcase obj-merge); base_user "$d"
printf 'OTHER-MARK\n' > "$d/proj/other.txt"
printf '{"sandbox":{"filesystem":{"denyRead":["%s"]}}}\n' "$d/proj/other.txt" > "$d/home/.ommd/settings.json"
run "$d" "cat $d/proj/other.txt"
{ ! grep -qF "OTHER-MARK" <<<"$RES" && ! grep -qF "必須是 JSON 物件" <<<"$ERR"; } \
  && ok 2b "使用者層（~/.ommd）與低層（~/.claude）的 denyRead 陣列式合併：~/.ommd 的 denyRead 生效、無警告" \
  || ng 2b "other.txt 內容外洩或有警告：RES=「$(cut -c1-200 <<<"$RES")」ERR=「$(cut -c1-200 <<<"$ERR")」"
run "$d" "cat $d/proj/secret.txt"
blocked && ok 2c "同案例：~/.claude 的 denyRead（secret.txt）仍生效" || ng 2c "低層 denyRead 失效：RES=「$(cut -c1-200 <<<"$RES")」"

echo "== 3 陣列區段被拒絕後，低層限制保留（該層不參與合併）"
d=$(mkcase keep); base_user "$d"
printf '{"sandbox":{"filesystem":[]}}\n' > "$d/proj/.claude/settings.json"
run "$d" "cat $d/proj/secret.txt"
blocked && grep -qF "必須是 JSON 物件" <<<"$ERR" && ok 3 "專案層 filesystem:[] 時 ~/.claude 的 denyRead 保留；stderr 有警告" \
  || ng 3 "RES=「$(cut -c1-200 <<<"$RES")」ERR=「$(cut -c1-200 <<<"$ERR")」"

info S "來源與範圍：區段陣列寫法的 fail-closed 行為見 handoff/D-141-swe-20262253.md；D-142 的四個鍵名與 --enable/--disable 不在本腳本（另見 D-142）。"
kill $SP 2>/dev/null
exit $fail
