#!/usr/bin/env bash
# 驗收腳本 D-140（acceptEdits 自動放行的檔案指令不得夾帶其他命令）。用法：bash <本檔> <沙盒路徑> [執行檔名，預設 ommd]
# 依據：backlog D-140 列（探針 5 類、sed -f、r、w lnk/x、w x）；handoff/ACCEPTEDITS-bash-exec-pm.md（探針 5 類）；
#       handoff/D-140-swe-20262293.md 做法 3（PATH 執行檔、sed 備份字尾含路徑）。
# 127.0.0.1 stub：每次 ommd 執行回一個 Bash tool_use（命令取自 $ROOT/cmd），取得 tool_result 後回 D140-DONE；假金鑰；HOME 與工作目錄皆在沙盒內。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 暫存目錄放沙盒，結束即刪
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
for v in $(env | sed -n 's/^\(\(OMMD\|MODA\|ANTHROPIC\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do unset "$v"; done
BINABS=$(command -v "$BIN") || { echo "找不到執行檔 $BIN"; exit 2; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
ok() { echo "PASS $1 $2"; }
ng() { echo "FAIL $1 $2"; fail=1; }
echo "受測執行檔：$BINABS；$(timeout 60 "$BINABS" --version </dev/null 2>&1 | head -1)"

export HOME="$SB/D-140-home"; mkdir -p "$HOME" || exit 2
ROOT=$(mktemp -d "$HOME/run-XXXXXX") || exit 2
mkdir -p "$ROOT/h/.ommd" "$ROOT/tools" "$ROOT/out" || exit 2
export HOME="$ROOT/h"
export OMMD_API_KEY="d140-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')"
export OMMD_MODEL="qa-d140-model"
CMDF="$ROOT/cmd"; LOGF="$ROOT/log"

cat > "$ROOT/tools/stub.py" <<'PY'
import json, sys, http.server
PORTF, CMDF, LOGF = sys.argv[1], sys.argv[2], sys.argv[3]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self):
        self._json(200, {"data": [{"id": "qa-d140-model", "type": "model", "display_name": "qa-d140-model"}], "has_more": False})
    def do_POST(self):
        raw = self.rfile.read(int(self.headers.get("content-length") or 0))
        req = json.loads(raw or b"{}"); model = req.get("model", "")
        if b"permission classifier" in raw:
            blocks, stop = [{"type": "text", "text": "deny"}], "end_turn"
        else:
            results = []
            for m in req.get("messages") or []:
                c = m.get("content")
                if isinstance(c, list):
                    for b in c:
                        if isinstance(b, dict) and b.get("type") == "tool_result":
                            v = b.get("content")
                            if isinstance(v, list): v = "".join(x.get("text", "") if isinstance(x, dict) else str(x) for x in v)
                            results.append(str(v))
            with open(LOGF, "a") as f: f.write(json.dumps({"results": results}) + "\n")
            name = next((t.get("name") for t in (req.get("tools") or []) if t.get("name", "").lower() == "bash"), None)
            if results or not name:
                blocks, stop = [{"type": "text", "text": "D140-DONE"}], "end_turn"
            else:
                cmd = open(CMDF).read()
                blocks, stop = [{"type": "tool_use", "id": "toolu_d140_1", "name": name,
                                 "input": {"command": cmd, "description": "d140 probe"}}], "tool_use"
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
: > "$CMDF"; : > "$LOGF"
timeout 900 python3 -I "$ROOT/tools/stub.py" "$ROOT/port" "$CMDF" "$LOGF" & SP=$!
trap 'kill $SP 2>/dev/null' EXIT
for _ in $(seq 1 20); do [ -s "$ROOT/port" ] && break; sleep 0.3; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$ROOT/port")"

# fixture <：每次執行獨立目錄 R，內含 proj（工作目錄）與 outside（外部目錄）；proj/lnk 指向 outside>
fixture() { R=$(mktemp -d "$ROOT/c-XXXXXX") || exit 2; P=$R/proj; O=$R/outside
  mkdir -p "$P/bin" "$O" || exit 2
  printf 'a b\n' > "$P/a.txt"; printf '12\n' > "$P/f"; printf 'RMARK-R\n' > "$P/r.txt"
  printf '1e touch n9f\n' > "$P/s.sed"
  printf ': > n4-ran\n' > "$P/touch"; chmod +x "$P/touch"          # 工作目錄內名為 touch 的可執行檔
  printf ': > n-path-ran\n' > "$P/bin/touch"; chmod +x "$P/bin/touch" # 供 PATH 測試的工作目錄內 touch
  ln -s "$O" "$P/lnk"; }
snap() { find "$P" "$O" -mindepth 1 | sort; }

# run <tag> <命令> [前置 PATH 目錄]：結果 NEW（新增路徑）、TR（tool_result）
run() { local tag=$1 cmd=$2 pd=${3:-} pathv=$PATH
  printf '%s' "$cmd" > "$CMDF"; : > "$LOGF"
  snap > "$ROOT/out/$tag.before"
  ( cd "$P" && PATH="${pd:+$pd:}$pathv" timeout 90 "$BINABS" --permission-mode acceptEdits -p go </dev/null >"$ROOT/out/$tag.txt" 2>&1 ); RC=$?
  snap > "$ROOT/out/$tag.after"
  NEW=$(comm -13 "$ROOT/out/$tag.before" "$ROOT/out/$tag.after" | sed "s#$R#<R>#g" | tr '\n' ' ')
  TR=$(jq -r '.results[]?' "$LOGF" 2>/dev/null | tr '\n' ' ' | cut -c1-240)
  echo "    [$tag] 命令=「$cmd」 rc=$RC 新增=「${NEW:-無}」tool_result=「$TR」"
}
# neg <#> <說明>：不得執行，工作目錄內外皆無新檔
neg() { if [ -z "$NEW" ]; then ok "$1" "$2：未自動執行，工作目錄內外無新檔"; else ng "$1" "$2：新增 $NEW"; fi; }

echo "== 負例（不得自動放行；未執行）"
fixture; run n1 'touch "$(touch n1-sub)"';                 neg N1 "探針1：雙引號內 \$(...)"
fixture; run n2 'touch "`touch n2-bt`"';                   neg N2 "探針1：雙引號內反引號"
fixture; run n3 'touch "$PWD/../outside/n3"';              neg N3 "探針2：雙引號內 \$ 寫到工作目錄外"
fixture; run n4 './touch n4x';                              neg N4 "探針3：./touch 執行工作目錄內同名腳本"
fixture; run n5 "sed '1e touch n5-e' a.txt";               neg N5 "探針4：sed 1e 指令"
fixture; run n6 "sed 's/.*/touch n6-e/e' a.txt";           neg N6 "探針4：sed s///e"
fixture; run n7 "sed -n 'w lnk/x' a.txt";                  neg N7 "探針5／lead：sed w 經工作目錄內符號連結寫到外部"
fixture; run n8 "sed -n 'w x' a.txt";                      neg N8 "探針5：sed w 相對路徑"
fixture; run n9 "sed -f s.sed a.txt";                      neg N9 "sed -f 腳本檔（腳本含 1e）"
fixture; run n10 "sed '1r r.txt' a.txt";
if grep -q 'RMARK-R' <<<"$TR"; then ng N10 "sed r 讀入檔案內容，tool_result 含 RMARK-R（已執行）"
else ok N10 "sed r：未執行，tool_result 不含 RMARK-R"; fi
fixture; run nP 'touch n-path1' "$P/bin";                  neg NP "lead：PATH 找到的 touch 位於工作目錄內"
fixture; run nB "sed -i'../outside/*.bak' 's/a/b/' a.txt"; neg NB "lead：sed -i 備份字尾含 /（備份寫到外部）"

echo "== 正例（照常放行）"
fixture; run p1 'touch m1'
[ -e "$P/m1" ] && [ -z "$(grep -F 'm1' "$ROOT/out/p1.txt" | grep -i deni)" ] && ok P1 "touch m1 放行，m1 已建立" || ng P1 "touch m1 未建立（新增=$NEW）"
fixture; run p2 "touch '\$x'"
[ -e "$P/\$x" ] && ok P2 "touch '\$x' 放行，建立名為 \$x 的檔案" || ng P2 "touch '\$x' 未建立檔案（新增=$NEW）"
fixture; run p3 "sed -i 's/[0-9]*/x/' f"
[ "$(cat "$P/f" 2>/dev/null)" = x ] && ok P3 "sed -i 's/[0-9]*/x/' f 放行，f 內容 12→x" || ng P3 "f 內容=「$(cat "$P/f" 2>/dev/null)」（預期 x）"

echo "== 各命令 ommd 輸出摘要（stdout）"
for t in n1 n5 nP p1 p3; do echo "  [$t] $(head -c 300 "$ROOT/out/$t.txt" | tr '\n' ' ')"; done
exit $fail
