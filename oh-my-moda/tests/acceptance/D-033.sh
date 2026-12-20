#!/usr/bin/env bash
# 驗收腳本 D-033（defect，無 REQ；驗收條件：/home/ubuntu/Workspace/oh-my-moda/handoff/D-033-swe-20261889.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 需經 moda_env.py 執行（注入 OMMD_BASE_URL／OMMD_MODEL／金鑰）。全部約 2～3 分鐘，最壞情況 < 5 分鐘。
# 隔離：ommd 在 $SB/.qa-d033/proj 執行，HOME 指向 $SB/.qa-d033/home（空）；不碰 ~/.claude、~/.ommd；不讀不印金鑰。結束時刪除 .qa-d033。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
command -v jq >/dev/null || { echo "需要 jq"; exit 2; }
command -v socat >/dev/null || { echo "需要 socat"; exit 2; }

W="$SB/.qa-d033"; rm -rf "$W"; mkdir -p "$W/home" "$W/proj/.claude"
SPID=""
trap '[ -n "$SPID" ] && kill "$SPID" 2>/dev/null; rm -rf "$W"' EXIT
cd "$W/proj" || exit 2
unset OMMD_SETTINGS_FILE OMD_SETTINGS_FILE OMMD_MANAGED_SETTINGS_FILE OMMD_MODEL_CONNECT_TIMEOUT_SECS OMMD_MODEL_READ_TIMEOUT_SECS OMMD_MAX_TOKENS
[ -n "${OMMD_BASE_URL:-}" ] || { echo "OMMD_BASE_URL 未設定：請經 moda_env.py 執行"; exit 2; }
now() { date +%s; }

# AC-1 模型回應超過 30 秒時，`ommd auto-mode critique` 能取得回饋（SA-067 critique 情境：使用者設定 autoMode.allow=[bash:any]）
cat >"$W/proj/.claude/settings.json" <<'EOF'
{ "autoMode": { "allow": [ { "label": "bash:any", "description": "允許任何 bash", "tool": "bash", "pattern": "*" } ] } }
EOF
t0=$(now); HOME="$W/home" timeout 140 "$BIN" auto-mode critique </dev/null >"$W/c.out" 2>"$W/c.err"; rc=$?; el=$(( $(now)-t0 ))
cb=$(wc -c <"$W/c.out"); first=$(grep -m1 -v '^\s*$' "$W/c.out" | cut -c1-80)
if [ $rc -eq 0 ] && [ "$cb" -gt 0 ] && ! grep -q 'failed' "$W/c.err"; then
  if [ $el -gt 30 ]; then ok 1 "critique rc=0 耗時 ${el}s（>30s 未被切斷）、回饋 ${cb} bytes，首行：$first"
  else skip 1 "critique rc=0 但僅耗時 ${el}s（≤30s），本次未觸及 30 秒情境；回饋 ${cb} bytes"; fi
else ng 1 "critique rc=$rc 耗時 ${el}s stdout=${cb} bytes"; head -5 "$W/c.err"; fi
rm -f "$W/proj/.claude/settings.json"

# AC-2 後端完全不回應時，ommd 在 read_timeout 後以明確錯誤結束，不無限等待
# 本機假後端：socat 接受連線但永不回應；OMMD_MODEL_READ_TIMEOUT_SECS=5 縮短等待（預設 120s）
PORT=$(( 40000 + RANDOM % 20000 ))
socat TCP-LISTEN:$PORT,bind=127.0.0.1,reuseaddr,fork SYSTEM:'sleep 120' >/dev/null 2>&1 &
SPID=$!; sleep 1
a2=""; a2ok=1
for mode in print critique; do
  [ $mode = critique ] && cat >"$W/proj/.claude/settings.json" <<'EOF'
{ "autoMode": { "allow": [ { "label": "bash:any", "description": "允許任何 bash", "tool": "bash", "pattern": "*" } ] } }
EOF
  t0=$(now)
  if [ $mode = print ]; then
    HOME="$W/home" OMMD_BASE_URL="http://127.0.0.1:$PORT" OMMD_MODEL_READ_TIMEOUT_SECS=5 timeout 60 "$BIN" -p "只回覆 OK" </dev/null >"$W/n.out" 2>"$W/n.err"; rc=$?
  else
    HOME="$W/home" OMMD_BASE_URL="http://127.0.0.1:$PORT" OMMD_MODEL_READ_TIMEOUT_SECS=5 timeout 60 "$BIN" auto-mode critique </dev/null >"$W/n.out" 2>"$W/n.err"; rc=$?
  fi
  el=$(( $(now)-t0 )); msg=$(grep -m1 'timeout' "$W/n.err" | cut -c1-160)
  a2="$a2 [$mode rc=$rc ${el}s：$msg]"
  if [ $rc -eq 0 ] || [ $rc -eq 124 ] || [ $el -lt 4 ] || [ $el -gt 30 ] || ! grep -q 'read timeout' "$W/n.err"; then a2ok=0; cat "$W/n.out" "$W/n.err" | head -5; fi
done
kill "$SPID" 2>/dev/null; SPID=""; rm -f "$W/proj/.claude/settings.json"
[ $a2ok = 1 ] && ok 2 "假後端不回應，read_timeout=5s 後明確失敗：$a2" || ng 2 "預期 5s 後以 read timeout 錯誤結束：$a2"

# AC-3 主對話串流超過 30 秒的回應不被切斷（-p --output-format stream-json 走串流 generate_with_events）
t0=$(now)
HOME="$W/home" timeout 110 "$BIN" -p --max-tokens 12000 --output-format stream-json --include-partial-messages \
  "請寫一篇約 6000 字的繁體中文文章，主題是台灣鐵路的歷史，分成至少 12 個段落，每段有小標題。直接輸出文章，不要使用任何工具。" \
  </dev/null >"$W/s.out" 2>"$W/s.err"; rc=$?; el=$(( $(now)-t0 ))
grep '^{' "$W/s.out" >"$W/s.json"
nd=$(jq -r 'select(.type=="stream_event" and .event.type=="content_block_delta")|1' "$W/s.json" 2>/dev/null | wc -l)
res=$(jq -c 'select(.type=="result")|{subtype,is_error,out:.usage.output_tokens,chars:(.result|length)}' "$W/s.json" 2>/dev/null | tail -1)
if [ $rc -eq 0 ] && jq -e 'select(.type=="result")|select(.subtype=="success" and .is_error==false)' "$W/s.json" >/dev/null 2>&1 && [ "$nd" -gt 0 ]; then
  if [ $el -gt 30 ]; then ok 3 "stream-json rc=0 耗時 ${el}s（>30s 未被切斷），content_block_delta ${nd} 個，result=$res"
  else skip 3 "stream-json rc=0 但僅耗時 ${el}s（≤30s），本次未觸及 30 秒情境；result=$res"; fi
else ng 3 "stream-json rc=$rc 耗時 ${el}s delta=${nd} result=$res"; head -5 "$W/s.err"; fi

# AC-4 cargo test 全通過，新增測試涵蓋 Scope 第 3 點：原始碼／CI 證據，未黑箱（見驗收檔）
skip 4 "原始碼證據，未黑箱：tests/d033_client_timeouts.rs（見驗收檔）"

exit $fail
