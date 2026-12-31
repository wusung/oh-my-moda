#!/usr/bin/env bash
# 驗收腳本 D-101（條件來源：handoff/D-101-swe-20262181.md Acceptance Criteria 1～3；backlog D-101 Notes）。
# 用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 判定：以 stderr 的載入訊息（Loaded N plugin(s) from …）與 safe mode 忽略訊息判定；exit code 另行記錄比對。
#   -p 會呼叫模型，以本地 127.0.0.1 stub 回應，避免連真端點；載入判定不以 exit code 為準。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
# stub 清理：腳本結束（正常、失敗、逾時、被中斷）時依記下的 PID 終止本腳本啟動的 stub；只終止仍是本 shell 子行程者（避免 PID 重用）。
QA_PIDS=()
qa_stop_stubs() { local p; for p in ${QA_PIDS[@]+"${QA_PIDS[@]}"}; do [ "$(ps -o ppid= -p "$p" 2>/dev/null | tr -d ' ')" = "$$" ] && kill "$p" 2>/dev/null; done; }
trap qa_stop_stubs EXIT
trap 'exit 130' INT; trap 'exit 143' TERM; trap 'exit 129' HUP
export HOME="$SB/D-101-home-$$"; mkdir -p "$HOME" || exit 2
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

ROOT="$SB/D-101-work-$$"; mkdir -p "$ROOT/plug/d101-plugin/d101-skill" "$ROOT/serve" "$ROOT/stub" || exit 2
printf '%s\n' '---' 'name: d101-skill' 'description: d101 test skill' '---' 'D101 body' > "$ROOT/plug/d101-plugin/d101-skill/SKILL.md"
PD="$ROOT/plug/d101-plugin"
python3 -I -c 'import zipfile,sys; z=zipfile.ZipFile(sys.argv[1],"w"); z.writestr("d101-skill/SKILL.md", open(sys.argv[2]).read()); z.close()' \
  "$ROOT/serve/plugin.zip" "$PD/d101-skill/SKILL.md" || exit 2
PORT=$((20000 + RANDOM % 20000)); URL="http://127.0.0.1:$PORT/plugin.zip"
python3 -I -m http.server "$PORT" --bind 127.0.0.1 --directory "$ROOT/serve" >/dev/null 2>&1 &
QA_PIDS+=($!)
SRV=$!; sleep 1

# stub 模型伺服器：-p hello 需要模型回應，避免連真端點
cat > "$ROOT/stub/model.py" <<'PY'
import json, http.server
class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a): pass
    def _json(self, obj):
        b = json.dumps(obj).encode()
        self.send_response(200); self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(b))); self.end_headers(); self.wfile.write(b)
    def do_GET(self): self._json({"data": [{"id": "stub", "type": "model", "display_name": "stub"}], "has_more": False})
    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length") or 0))
        self._json({"id": "msg_stub", "type": "message", "role": "assistant", "model": "stub",
                    "content": [{"type": "text", "text": "STUB-DONE"}],
                    "stop_reason": "end_turn", "stop_sequence": None,
                    "usage": {"input_tokens": 1, "output_tokens": 1}})
PORTF, = __import__("sys").argv[1:2]
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); open(PORTF, "w").write(str(s.server_address[1])); s.serve_forever()
PY
MODELPORT="$ROOT/stub/port"; : > "$MODELPORT"
python3 -I "$ROOT/stub/model.py" "$MODELPORT" >/dev/null 2>&1 & MODELSRV=$!
QA_PIDS+=($!)
for _ in $(seq 1 50); do [ -s "$MODELPORT" ] && break; sleep 0.2; done
export OMMD_BASE_URL="http://127.0.0.1:$(cat "$MODELPORT")" OMMD_API_KEY="fake" OMMD_TRUST_WORKSPACE=1

# 基準：不帶外掛旗標的 exit code（判定 safe mode 的 exit 行為不變）
timeout 60 "$BIN" -p hello </dev/null >"$ROOT/base.out" 2>&1; rc_base=$?

# 1 -p --plugin-dir 載入
out1=$(timeout 60 "$BIN" --plugin-dir "$PD" -p hello </dev/null 2>&1); rc1=$?
grep -qF "Loaded 1 plugin(s) from $PD" <<<"$out1" && ok 1 "-p --plugin-dir 載入（rc=$rc1）" || { ng 1 "-p --plugin-dir 未見載入訊息（rc=$rc1）"; echo "$out1" | head -20; }

# 2 -p --plugin-url 載入
out2=$(timeout 60 "$BIN" --plugin-url "$URL" -p hello </dev/null 2>&1); rc2=$?
grep -qF "Loaded 1 plugin(s) from $URL" <<<"$out2" && ok 2 "-p --plugin-url 載入（rc=$rc2）" || { ng 2 "-p --plugin-url 未見載入訊息（rc=$rc2）"; echo "$out2" | head -20; }

# 3 safe mode 下 --plugin-dir 被忽略，exit 行為與基準相同
out3=$(timeout 60 "$BIN" --safe-mode --plugin-dir "$PD" -p hello </dev/null 2>&1); rc3=$?
if grep -qF "Loaded " <<<"$out3"; then ng 3 "safe mode 仍載入 --plugin-dir（rc=$rc3）"; echo "$out3" | head -20
elif ! grep -qF "Safe mode: ignoring --plugin-dir" <<<"$out3"; then ng 3 "safe mode 未顯示忽略訊息（rc=$rc3）"; echo "$out3" | head -20
elif [ "$rc3" -ne "$rc_base" ]; then ng 3 "safe mode exit=$rc3 與基準 exit=$rc_base 不同"
else ok 3 "safe mode 忽略 --plugin-dir，exit=$rc3 同基準"; fi

# 4 safe mode 下 --plugin-url 被忽略
out4=$(timeout 60 "$BIN" --safe-mode --plugin-url "$URL" -p hello </dev/null 2>&1); rc4=$?
if grep -qF "Loaded " <<<"$out4"; then ng 4 "safe mode 仍載入 --plugin-url（rc=$rc4）"; echo "$out4" | head -20
elif [ "$rc4" -ne "$rc_base" ]; then ng 4 "safe mode exit=$rc4 與基準 exit=$rc_base 不同"
else ok 4 "safe mode 忽略 --plugin-url，exit=$rc4 同基準"; fi

# 5 stream-json 亦載入 --plugin-dir（交接單未列，backlog 修正範圍「含 stream-json」）
out5=$(timeout 60 "$BIN" --plugin-dir "$PD" --output-format stream-json -p hello </dev/null 2>&1); rc5=$?
grep -qF "Loaded 1 plugin(s) from $PD" <<<"$out5" && ok 5 "stream-json --plugin-dir 載入（rc=$rc5）" || { ng 5 "stream-json 未見載入訊息（rc=$rc5）"; echo "$out5" | head -20; }

kill "$SRV" 2>/dev/null; wait "$SRV" 2>/dev/null
kill "$MODELSRV" 2>/dev/null; wait "$MODELSRV" 2>/dev/null
exit $fail
