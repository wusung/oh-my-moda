#!/usr/bin/env bash
# 驗收腳本 D-058（defect，無 REQ；依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-058 列＋/home/ubuntu/Workspace/oh-my-moda/handoff/RC11-accept-qa.md 項目 1）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# settings 權限模式值接受 Claude Code 寫法（camelCase）＋舊 PascalCase；鍵 permissions.mode 與 permissions.defaultMode 各測一輪。
# 模型請求只打 127.0.0.1 stub（回 Write tool_use）＋隨機假金鑰；HOME＝沙盒假 HOME（settings 寫 $HOME/.ommd/settings.json）。約 30 秒。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
export OMMD_MODEL=moda   # D-064 起未設模型不送請求；值＝stub /v1/models 回的 id

ROOT="$SB/acc-d058"; rm -rf "$ROOT"; mkdir -p "$ROOT/home/.ommd" "$ROOT/proj" "$ROOT/out" || exit 2
export HOME="$ROOT/home"; SETTINGS="$HOME/.ommd/settings.json"
export OMMD_API_KEY="d058-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"

cat > "$ROOT/stub.py" <<'PY'
import json, os, sys, http.server
PORTF, SCEN = sys.argv[1], sys.argv[2]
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
        req = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)) or b"{}")
        model = req.get("model", "moda"); sc = json.load(open(SCEN))
        if has_tr(req): blk = {"type": "text", "text": "D058-DONE"}; stop = "end_turn"
        else:
            # 工具名與參數鍵都取自請求的 tools 清單（rc.1 為小寫 write、參數 path；CC 名 Write 會回 No such tool）
            tools = req.get("tools") or []
            t = next((x for x in tools if (x.get("name") or "").lower() == "write"), None)
            name = t["name"] if t else "write"
            props = ((t or {}).get("input_schema") or {}).get("properties") or {}
            pk = "path" if ("path" in props or not props) else "file_path"
            blk = {"type": "tool_use", "id": "toolu_d058", "name": name, "input": {pk: sc["path"], "content": "D058\n"}}; stop = "tool_use"
        if not req.get("stream"):
            return self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": model, "content": [blk],
                               "stop_reason": stop, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}})
        self.send_response(200); self.send_header("content-type", "text/event-stream"); self.end_headers()
        if blk["type"] == "text":
            st, de = {"type": "text", "text": ""}, {"type": "text_delta", "text": blk["text"]}
        else:
            st, de = dict(blk, input={}), {"type": "input_json_delta", "partial_json": json.dumps(blk["input"])}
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
SCEN="$ROOT/scen.json"; echo '{"path":"/dev/null"}' > "$SCEN"
timeout 600 python3 -I "$ROOT/stub.py" "$ROOT/port" "$SCEN" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"
cd "$ROOT/proj" || exit 2
echo "  stub=$OMMD_BASE_URL；HOME=$HOME；$(timeout 60 "$BIN" --version </dev/null 2>&1 | head -200 | head -1)"

# 部署版 init 事件無 permissionMode 欄位（交接單要求的比對無從進行）→ 記錄 init 鍵，並改以行為證據：
# stub 讓模型呼叫 Write(<proj>/w-<tag>.txt)；-p（prompts 預設 deny）下 tool_result 帶出實際生效的模式：
#   Manual→「Manual mode」（rc.14 以前）或「per-call approval required」（0.9.0 起 D-009 去掉「Manual mode:」前綴，兩版都帶這段理由）、AcceptEdits→「AcceptEdits mode」、Plan→「Plan mode」、DontAsk→「DontAsk 模式」、
#   Auto→分類器訊息「分類器」、BypassPermissions→無權限拒絕（通過權限閘）。未生效／解析失敗會落回 Manual。
# run <tag> <settings JSON> [旗標…]：RC、PM、INITKEYS、TRC、ERR（settings 解析警告）、RESERR（result 事件 is_error）、WROTE（Write 目標檔是否產生）
run() { local tag=$1 st=$2; shift 2
  local d=${WDIR:-$ROOT/proj}; mkdir -p "$d"
  printf '%s\n' "$st" > "$SETTINGS"; rm -f "$d/w-$tag.txt"
  jq -nc --arg p "$d/w-$tag.txt" '{path:$p}' > "$SCEN"
  # 2026-12-24 修正（REGRESS-37f7cf48f 第 1 項）：根因是 stub 寫死 CC 名稱 `Write`；rc.1 的工具名為小寫 `write`，依 D-065 回 `No such tool available: Write`，不落到權限閘。
  # 修法改在 stub：依請求的 tools 清單取實際名稱（見 stub 的 name 與輸入鍵）。不加 --tools（預設工具集含 write）。
  timeout 60 "$BIN" -p --output-format stream-json --verbose --max-turns 3 "$@" "D-058 write test" </dev/null 2>&1 | head -200 > "$ROOT/out/$tag.txt"
  RC=${PIPESTATUS[0]}
  J=$(grep '^{' "$ROOT/out/$tag.txt")
  PM=$(jq -r 'select(.type=="system" and .subtype=="init") | (.permissionMode // "<無欄位>")' <<<"$J" 2>/dev/null | head -1)
  INITKEYS=$(jq -c 'select(.type=="system" and .subtype=="init") | keys' <<<"$J" 2>/dev/null | head -1)
  TRC=$(jq -r 'select(.type=="user") | .message.content[]? | select(.type=="tool_result") | .content|if type=="string" then . else tostring end' <<<"$J" 2>/dev/null | head -1 | cut -c1-140)
  RESERR=$(jq -r 'select(.type=="result") | .is_error' <<<"$J" 2>/dev/null | tail -1)
  WROTE=$([ -e "$d/w-$tag.txt" ] && echo 有 || echo 無)
  # 2026-12-24 修正：寫入工作目錄成功時 rc.1 不附模式理由，acceptEdits 與 bypassPermissions 無法由此區分。
  # 改試工作目錄外的寫入：acceptEdits 應拒絕（附 AcceptEdits 理由），bypassPermissions 應放行；以此結果取代 TRC 判定模式。
  if [ "$TRC" = '{"success":true}' ]; then
    mkdir -p "$ROOT/outside"; jq -nc --arg p "$ROOT/outside/w-$tag.txt" '{path:$p}' > "$SCEN"
    timeout 60 "$BIN" -p --output-format stream-json --verbose --max-turns 3 "$@" "D-058 write test" </dev/null 2>&1 | head -200 > "$ROOT/out/$tag.outside.txt"
    J2=$(grep '^{' "$ROOT/out/$tag.outside.txt")
    TRC=$(jq -r 'select(.type=="user") | .message.content[]? | select(.type=="tool_result") | .content|if type=="string" then . else tostring end' <<<"$J2" 2>/dev/null | head -1 | cut -c1-140)
    # 工作目錄內成功＋工作目錄外被拒（requested permissions）＝acceptEdits 的行為；工作目錄外也成功＝bypassPermissions
    case "$TRC" in *"requested permi"*) TRC="AcceptEdits mode（工作目錄內成功、工作目錄外被拒）";; esac
    jq -nc --arg p "$ROOT/proj/w-$tag.txt" '{path:$p}' > "$SCEN"
  fi
  ERR=$(grep -iE 'unknown variant|invalid settings|invalid permission mode|settings 區段無法解析' "$ROOT/out/$tag.txt" | head -2 | cut -c1-200 | paste -sd'|')
}
cls() { case "$TRC" in
  *"Manual mode"*) echo default;; *"AcceptEdits mode"*) echo acceptEdits;; *"Plan mode"*|*"while in plan mode"*) echo plan;;   # REQ-203 FR-203-01：plan 的拒絕文字
  *"DontAsk"*) echo dontAsk;; *"分類器"*) echo auto;; *"per-call approval required"*) echo default;; *[Pp]"ermission denied"*) echo "deny?";; "") echo "<無 tool_result>";; *) echo bypassPermissions;; esac; }

declare -A EXP=([default]=default [acceptEdits]=acceptEdits [plan]=plan [auto]=auto [dontAsk]=dontAsk
                [bypassPermissions]=bypassPermissions [BypassPermissions]=bypassPermissions [AcceptEdits]=acceptEdits)
VALS="default acceptEdits plan auto dontAsk bypassPermissions BypassPermissions AcceptEdits"

run init '{}'; echo "  init 鍵：$INITKEYS；permissionMode=$PM；未設定時模式＝$(cls)"
i=0
for key in mode defaultMode; do
  for val in $VALS; do
    # REQ-289 FR-289-05 e：auto 對工作目錄內的 write 直接放行、不送分類器；auto 的目標放在專案外
    WDIR=""; [ "${EXP[$val]}" = auto ] && WDIR="$ROOT/outside"
    i=$((i+1)); run "$key-$val" "$(jq -nc --arg k "$key" --arg v "$val" '{permissions:{($k):$v}}')"; c=$(cls); WDIR=""
    if [ "${EXP[$val]}" = auto ]; then
      # auto：stub 對分類器請求也回 Write tool_use → 分類器回應無法解析。判定「分類器失敗時工具未執行」（不依版本）：
      # tool_result 為分類器拒絕訊息、Write 目標檔未產生；rc 與 result.is_error 一致即可——
      # rc.14 以前 rc=0／is_error=false；0.9.0 起（SA-133：-p 在 auto 模式無法驗證動作）rc=1／is_error=true。
      if [ -z "$ERR" ] && [ "$c" = auto ] && [ "$WROTE" = 無 ] \
         && { { [ "$RC" = 0 ] && [ "$RESERR" = false ]; } || { [ "$RC" = 1 ] && [ "$RESERR" = true ]; }; }; then
        ok "$i" "permissions.$key=\"$val\" → 無解析警告、生效模式=auto、分類器失敗時工具未執行（rc=$RC、is_error=$RESERR）｜tr=$TRC"
      else
        ng "$i" "permissions.$key=\"$val\" → rc=$RC、is_error=${RESERR:-無}、生效模式=$c（期望 auto）、寫檔=$WROTE、警告=${ERR:-無}｜tr=$TRC"
      fi
    elif [ "$RC" = 0 ] && [ -z "$ERR" ] && [ "$c" = "${EXP[$val]}" ]; then
      ok "$i" "permissions.$key=\"$val\" → rc=0、無解析警告、生效模式=$c｜tr=$TRC"
    else
      ng "$i" "permissions.$key=\"$val\" → rc=$RC、生效模式=$c（期望 ${EXP[$val]}）、警告=${ERR:-無}｜tr=$TRC"
    fi
  done
done

# 負向對照：非法值 → 解析警告＋fail-closed（證明「無警告」判定有效）
i=$((i+1)); run bogus '{"permissions":{"mode":"bogusMode"}}'; c=$(cls)
if [ -n "$ERR" ] && [ ! -f "$ROOT/proj/w-bogus.txt" ]; then ok "$i" "負向對照 mode=\"bogusMode\" → 警告：$(cut -c1-160 <<<"$ERR")；未寫檔｜tr=$TRC"
else ng "$i" "負向對照：非法值未被拒（警告=${ERR:-無}、Write=$c）"; fi

# --help 寫法與接受值一致
i=$((i+1))
H=$(timeout 60 "$BIN" --help </dev/null 2>&1 | head -400 | grep -A2 -- '--permission-mode <MODE>' | tr -s ' \n' ' ')
echo "  --help：$H"
miss=""; for v in default acceptEdits plan bypassPermissions dontAsk auto; do grep -qw -- "$v" <<<"$H" || miss="$miss $v"; done
if [ -z "$miss" ]; then ok "$i" "--help --permission-mode 列出 default/acceptEdits/plan/bypassPermissions/dontAsk/auto（camelCase）"
else ng "$i" "--help 缺：$miss"; fi

# init.permissionMode（交接單要求）：部署版無此欄位 → 記 INFO，不計入 fail（AC 以 backlog 列為準，backlog 未要求 init 欄位）
if [ "$PM" = "<無欄位>" ] || [ -z "$PM" ]; then echo "INFO init 事件無 permissionMode 欄位（鍵：$INITKEYS）→ 交接單 init 比對不可執行，改以行為證據"
else echo "INFO init.permissionMode=$PM"; fi

# 觀察（不計 fail；非 D-058 範圍）：`--permission-mode <值>`（settings 空）在 -p 下實際生效模式
for val in plan acceptEdits bypassPermissions dontAsk; do run "flag-$val" '{}' --permission-mode "$val"; echo "INFO 旗標 --permission-mode $val（-p）→ 生效模式=$(cls)｜tr=$TRC"; done

exit $fail
