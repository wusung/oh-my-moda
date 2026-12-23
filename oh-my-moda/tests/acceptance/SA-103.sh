#!/usr/bin/env bash
# 驗收腳本 SA-103（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-103-cloud.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 需經 moda_env.py 執行（注入金鑰）；HOME 隔離到沙盒內 .qa-home-SA-103（ommd 會寫 ~/.moda/sessions），每次重跑先清空。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
export HOME="$SB/.qa-home-SA-103"; rm -rf "$HOME"; mkdir -p "$HOME"

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }
# run <秒> <參數…>：輸出 ommd 合併輸出（head -200），最後一行 __EXIT=<code>
run()  { local s=$1; shift; timeout "$s" "$BIN" "$@" </dev/null 2>&1 | head -200; echo "__EXIT=${PIPESTATUS[0]}"; }
code() { sed -n 's/^__EXIT=//p' <<<"$1" | tail -1; }
sid()  { grep -oE 'Session: [0-9a-f-]{36}' <<<"$1" | head -1 | cut -d' ' -f2; }
show() { echo "$1" | head -12 | sed 's/^/    | /'; }

# AC-103-01：`--cloud "test session" --print "hello"` 建立新雲端會話並輸出會話 ID
out=$(run 40 --cloud "test session" --print "hello"); c=$(code "$out"); id1=$(sid "$out")
echo "[1] exit=$c"; show "$out"
if [ "$c" = 0 ] && [ -n "$id1" ]; then ok 1 "建立新會話並輸出會話 ID $id1"; else ng 1 "未輸出會話 ID 或非零結束（exit $c）"; fi

# AC-103-02：`--cloud <既有 session ID> --print "test"` 附加至指定會話並正常回應
# 先建種子會話（記住暗號），再以其 ID 附加；附加後回報同一 ID 且能答出暗號＝正常附加
out=$(run 40 --cloud "qa seed" --print "Remember the code word ZEBRA42. Reply only OK."); seed=$(sid "$out")
echo "[2] seed=$seed exit=$(code "$out")"
out=$(run 40 --cloud "$seed" --print "What is the code word from earlier in this conversation? Reply with the word only. Do not use tools."); c=$(code "$out")
echo "[2] exit=$c"; show "$out"
if [ -n "$seed" ] && [ "$c" = 0 ] && grep -q "Session: $seed" <<<"$out" && grep -q 'ZEBRA42' <<<"$out"; then
  ok 2 "以既有 ID 附加（Session 同 ID）並正常回應"
else ng 2 "未附加至既有會話 $seed（exit $c）"; fi

# AC-103-03：`--cloud "https://claude.ai/code/<id>" --print "test"` 解析 URL 並附加至該會話
# 3a 用種子會話 ID 組 URL：應回報 Session 為 URL 內的 ID（附加，不是另建新會話）
out=$(run 40 --cloud "https://claude.ai/code/$seed" --print "Reply with the single word OK. Do not use tools."); c=$(code "$out"); got=$(sid "$out")
echo "[3a] exit=$c url-id=$seed session=$got"; show "$out"
if [ -n "$seed" ] && [ "$got" = "$seed" ]; then ok 3 "URL 解析出 ID 並附加至該會話"
else ng 3 "URL https://claude.ai/code/$seed 未附加至 $seed（回報 Session $got，exit $c）"; fi
# 3b REQ 原文範例 URL（abc123）：記錄行為供判讀（不存在的會話，應附加或明確報錯，不應默默另建新會話）
out=$(run 40 --cloud "https://claude.ai/code/abc123" --print "Reply with the single word OK. Do not use tools.")
echo "[3b] exit=$(code "$out")"; show "$out"

# AC-103-04：無效 session ID 或 URL → 明確錯誤訊息、非崩潰（exit≠101）
errpat='(^|[^a-z])(error|invalid|not found|no such|unknown)([^a-z]|$)|錯誤|無效|找不到|不存在'
for arg in "00000000-0000-0000-0000-000000000000" "https://example.com/not-a-cloud-session" "https://claude.ai/code/"; do
  out=$(run 40 --cloud "$arg" --print "Reply with the single word OK. Do not use tools."); c=$(code "$out")
  echo "[4] --cloud '$arg' exit=$c"; show "$out"
  body=$(grep -v '^__EXIT=' <<<"$out" | grep -v 'deprecated' )
  if [ "$c" = 101 ] || grep -q "panicked" <<<"$out"; then ng 4 "'$arg' 崩潰（exit $c）"
  elif [ "$c" != 0 ] && grep -qiE "$errpat" <<<"$body"; then ok 4 "'$arg' 明確錯誤（exit $c）"
  else ng 4 "'$arg' 無錯誤訊息（exit $c，未崩潰）"; fi
done

exit $fail
