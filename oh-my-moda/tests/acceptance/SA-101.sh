#!/usr/bin/env bash
# 驗收腳本 SA-101（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-082-insights-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 隔離：HOME 指向沙盒內的暫存家目錄，會話庫（~/.moda/sessions）與報告目錄（~/.claude/usage-data）都在沙盒內，
# 不讀寫真正的 ~/.claude/、~/.moda/。會話由腳本自行產生（格式：<uuid>.json SessionRecord + <uuid>.messages.jsonl HistoryEntry）。
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
BIN_PATH=$(command -v "$BIN" || echo "$BIN")

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

QA_HOME="$SB/.qa-sa101-home"
rm -rf "$QA_HOME"; mkdir -p "$QA_HOME/.claude" "$QA_HOME/.moda/sessions"
export HOME="$QA_HOME"
unset OMMD_USAGE_DATA_DIR OMMD_SESSIONS_DIR CLAUDE_CONFIG_DIR
USAGE_DATA="$HOME/.claude/usage-data"
REPORT="$USAGE_DATA/report.html"
SESS="$HOME/.moda/sessions"
N_SESS=230

echo "## 環境：bin=$BIN_PATH 版本=$(timeout 60 "$BIN_PATH" --version </dev/null 2>&1 | head -1) HOME=$HOME"

# 產生 N_SESS 個假會話（每個 2 條、約 100+ token，不會被當成過短會話略過）。
now=$(date +%s)
long_txt=$(printf 'please explain how this function works and write the code for the parser module %.0s' 1 2 3)
for i in $(seq 1 "$N_SESS"); do
  id=$(cat /proc/sys/kernel/random/uuid)
  ts=$((now - i * 60))
  printf '{"id":"%s","created_unix":%d,"last_used_unix":%d,"runs":1,"pr":null,"name":null,"cwd":"%s","task":null}\n' \
    "$id" "$ts" "$ts" "$SB" > "$SESS/$id.json"
  { printf '{"type":"user","text":"session %d: %s"}\n' "$i" "$long_txt"
    printf '{"type":"assistant","text":"answer %d: %s"}\n' "$i" "$long_txt"; } > "$SESS/$id.messages.jsonl"
done
echo "## 已產生假會話：$(ls -1 "$SESS"/*.json | wc -l) 個（$SESS）"

run_insights() { timeout 60 "$BIN_PATH" insights </dev/null 2>&1 | head -200; }

# 第 1 次執行（全新 usage-data；網路經不可達 proxy，用以佐證 #5 不連線）
out1=$(HTTPS_PROXY=http://127.0.0.1:9 HTTP_PROXY=http://127.0.0.1:9 ALL_PROXY=http://127.0.0.1:9 run_insights)
echo "--- run1"; echo "$out1" | head -10
hdr1=$(grep -Eo '[0-9]+ sessions \([0-9]+ total\)' "$REPORT" 2>/dev/null | head -1)
copy_after1=$(ls -1 "$USAGE_DATA"/report-*.html 2>/dev/null | head -1)

# 1 AC-082-01：執行 `/insights` 後 `~/.claude/usage-data/report.html` 存在且可離線開啟，內含 analyzed/total 標頭。
ext=$(grep -Eio '(src|href)="https?://' "$REPORT" 2>/dev/null | wc -l)
if [ -f "$REPORT" ] && [ -n "$hdr1" ] && [ "$ext" -eq 0 ]; then
  ok 1 "report.html 存在、標頭「$hdr1」、外部資源引用數=$ext（自包含）"
else
  ng 1 "report.html 不存在／無標頭／含外部資源（hdr='$hdr1' ext=$ext）"
fi

# 4 AC-082-04：會話數多於 200 時，標頭顯示 `200 sessions (N total)` 且 N>200。
if [[ "$hdr1" =~ ^200\ sessions\ \(([0-9]+)\ total\)$ ]] && [ "${BASH_REMATCH[1]}" -gt 200 ]; then
  ok 4 "$N_SESS 個會話時標頭為「$hdr1」（N=${BASH_REMATCH[1]}>200）"
else
  ng 4 "$N_SESS 個會話時標頭為「$hdr1」，預期 200 sessions (N total) 且 N>200"
fi

# 2 AC-082-02：連續執行兩次，目錄內出現兩份帶時間戳副本，最新檔內容被覆寫。
sleep 1
out2=$(run_insights)
echo "--- run2"; echo "$out2" | head -10
copies=$(ls -1 "$USAGE_DATA"/report-*.html 2>/dev/null | wc -l)
newest=$(ls -1t "$USAGE_DATA"/report-*.html 2>/dev/null | head -1)
hdr2=$(grep -Eo '[0-9]+ sessions \([0-9]+ total\)' "$REPORT" 2>/dev/null | head -1)
if [ "$copies" -ge 2 ] && [ -n "$newest" ] && cmp -s "$REPORT" "$newest" && ! cmp -s "$REPORT" "$copy_after1"; then
  ok 2 "兩次後 timestamped 副本 $copies 份（$(ls -1 "$USAGE_DATA"/report-*.html | xargs -n1 basename | tr '\n' ' ')）；report.html=最新副本且已覆寫（標頭 $hdr1 → $hdr2）"
else
  ng 2 "copies=$copies；report.html 與最新副本相同=$(cmp -s "$REPORT" "$newest" && echo y || echo n)；與第 1 次副本不同=$(cmp -s "$REPORT" "$copy_after1" && echo n || echo y)"
  ls -la "$USAGE_DATA"
fi

# 3 AC-082-03：30+ 天前的報告檔於下次啟動時被清理（以 fake mtime 驗證）。
echo old > "$USAGE_DATA/report-old.html"; touch -d "40 days ago" "$USAGE_DATA/report-old.html"
echo recent > "$USAGE_DATA/report-recent.html"; touch -d "5 days ago" "$USAGE_DATA/report-recent.html"
out3=$(run_insights)
if [ ! -e "$USAGE_DATA/report-old.html" ] && [ -e "$USAGE_DATA/report-recent.html" ]; then
  ok 3 "40 天前 report-old.html 已清理，5 天前 report-recent.html 保留"
else
  ng 3 "old 存在=$([ -e "$USAGE_DATA/report-old.html" ] && echo y || echo n)，recent 存在=$([ -e "$USAGE_DATA/report-recent.html" ] && echo y || echo n)（輸出：$out3）"
fi

# 5 AC-082-05：`/insights` 以本機啟發式生成報告，不發計費 API 請求，token 用量不計入 /usage 統計。
# 第 1 次執行時 HTTP(S)_PROXY 指向不可達位址，仍成功產生報告且無 HTTP／端點錯誤 → 未連線模型端點。
if [ -n "$hdr1" ] && ! grep -Eqi 'HTTP [0-9]{3}|invalid_request_error|api key|connection refused|proxy' <<<"$out1"; then
  ok 5 "網路經不可達 proxy 下仍本機產生報告（輸出：$(echo "$out1" | tail -1)）；無模型端點請求"
else
  ng 5 "疑似嘗試連線模型端點或報告未產生（輸出：$out1）"
fi

exit $fail
