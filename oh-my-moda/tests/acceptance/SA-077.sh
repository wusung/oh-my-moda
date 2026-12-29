#!/usr/bin/env bash
# 驗收腳本 SA-077（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-020-interactive.md；部署 ommd @ 45f6d236d）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
export PATH="$HOME/.cargo/bin:$PATH"
export HOME="$SB/SA-077-home"; rm -rf "$HOME"; mkdir -p "$HOME"

# 127.0.0.1 模型 stub（參考 SA-272.sh）：避免將真實模型回覆（如 "System operational. Ready for commands."）
# 誤判為互動模式；只比對 ommd 自己印的互動畫面。
W="$SB/.qa-SA-077"; rm -rf "$W"; mkdir -p "$W"
cat > "$W/stub.py" <<'PY'
import json, sys, http.server
PORTF = sys.argv[1]
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, o):
        b = json.dumps(o).encode(); self.send_response(200); self.send_header("content-type", "application/json"); self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "stub", "type": "model"}], "has_more": False})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        b = {"type": "text", "text": "SA077-STUB-OK"}
        msg = {"id": "m", "type": "message", "role": "assistant", "model": "stub", "stop_sequence": None}
        self._json(dict(msg, content=[b], stop_reason="end_turn", usage={"input_tokens": 1, "output_tokens": 1}))
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); s.handle_error = lambda *a: None; open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
timeout 60 python3 -I "$W/stub.py" "$W/port" & STP=$!; trap 'kill $STP 2>/dev/null' EXIT
for _ in $(seq 1 50); do [ -s "$W/port" ] && break; sleep 0.1; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$W/port")" OMMD_API_KEY="sa077-$(head -c12 /dev/urandom | od -An -tx1 | tr -d ' \n')" OMMD_MODEL=stub
for v in $(env | sed -n 's/^\(\(OMMD\|ANTHROPIC\|MODA\|CLAUDE_CODE\)_[A-Za-z0-9_]*\)=.*/\1/p'); do
  case "$v" in OMMD_BASE_URL|OMMD_API_KEY|OMMD_MODEL) ;; *) unset "$v" ;; esac
done
RUN() { timeout 40 "$BIN" "$@" </dev/null; }

echo "  HOME=$HOME；bin=$BIN；$("$BIN" --version 2>/dev/null | head -1)"

# AC-020-01: `ommd --interactive`（無 -p）進入互動提示符，輸入 exit 後回傳並以 0 結束。
#   lead 更正 2026-12-30：-p 是非互動模式，優先於已棄用的 --interactive，所以
#   `--interactive -p` 不會出現互動畫面；改用 `--interactive --trust-workspace`，不帶 -p。
#   需互動 TTY：用 (sleep; printf 'exit\n') 餵輸入 + timeout，寫檔抓 rc（不使用 script/tmux，遵守 git-guard 規定）。
#   改為要求出現 ommd 自己印的互動畫面（Type /help / Welcome to oh my jet），而不只是「有輸出」。
(sleep 1; printf 'exit\n'; sleep 1) | timeout 50 "$BIN" --interactive --trust-workspace >"$W/ac1.out" 2>"$W/ac1.err"; rc=$?
out=$(cat "$W/ac1.out")
echo "  [AC-020-01] rc=$rc out='$(echo "$out" | head -4 | tr '\n' ' ')'"
if [ "$rc" = 0 ] && echo "$out" | grep -q 'Type /help for available commands' && echo "$out" | grep -q 'Welcome to oh my jet'; then
  ok AC-020-01 "--interactive 進入互動提示符並啟動（出現互動畫面），輸入 exit 後 rc=0"
else
  ng AC-020-01 "--interactive 未進入互動提示符或 exit 非零結束（rc=$rc；stderr：$(tail -2 "$W/ac1.err" | tr '\n' ' ')'"
fi

# AC-020-02: 未提供 --interactive 時，CLI 不會進入互動模式，直接執行單一指令。
#   改為只比對 ommd 自己印的互動畫面（Type /help / Welcome to oh my jet / ❯ 輸入列），不比對模型回覆。
out=$(RUN -p "test" 2>&1); rc=$?
echo "  [AC-020-02] rc=$rc out='$(echo "$out" | head -4 | tr '\n' ' ')'"
if [ "$rc" = 0 ] && ! echo "$out" | grep -qiE 'Type /help for available commands|Welcome to oh my jet|❯'; then
  ok AC-020-02 "未給 --interactive 時不進入互動模式，直接執行並退出（rc=0）"
else
  ng AC-020-02 "未給 --interactive 時仍進入互動模式或未直接退出（rc=$rc）"
fi

echo "  產物：$SB/SA-077-home（沙盒內隔離 HOME）"
exit $fail
