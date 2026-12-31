#!/usr/bin/env bash
# 驗收腳本 SA-113（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-094-autocompact.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
. "$(dirname "${BASH_SOURCE[0]}")/ommd_tmp.bash"   # ommd 的暫存目錄放在本次沙盒，結束時刪除
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 隔離使用者層：HOME 指向沙盒子目錄，使 default_write_path() 的 ~/.ommd/settings.json
# 與候選 ~/.claude/settings.json 都落在沙盒內；清除外部 OMMD_SETTINGS_FILE（含舊名）避免寫到他處。
# 不得讀寫真實 ~/.ommd/。
export HOME="$SB/.sa113-home"
rm -rf "$HOME"; mkdir -p "$HOME"
unset OMMD_SETTINGS_FILE OMD_SETTINGS_FILE CLAUDE_CODE_AUTOCOMPACT_WINDOW

# 確保沙盒內有 settings.json，讓 autocompact 寫入沙盒內而不污染 ~/.claude
mkdir -p "$SB/.claude"
echo '{}' > "$SB/.claude/settings.json"

# 1 AC-094-01：/autocompact 無參數 → 顯示對話框含目前百分比與 token 數；Enter 後不變更。
out=$(timeout 20 "$BIN" autocompact </dev/null 2>&1); code=$?
echo "$out" | head -20
# 預設值：REQ-310 FR-310-07「沒有設定時為模型窗口」（OQ-1；取代 REQ-094 原 50%）。對照見 2a：設 50% 後同一判定不成立
is_default() { [ "$2" -eq 0 ] && grep -qE 'auto|整個' <<<"$1" && ! grep -q '50%' <<<"$1"; }
if is_default "$out" "$code"; then
  ok 1 "無設定時顯示預設為整個窗口（auto），exit $code"
else
  ng 1 "無設定時未顯示整個窗口／auto（exit $code）：$out"
fi

# 2 AC-094-02：/autocompact 50% 於 200K 模型 → 下次 compaction 保留 100K；/autocompact 600000 → 保留整個 200K。
out=$(timeout 20 "$BIN" autocompact 50% </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q "50%.*100000"; then
  ok 2a "設 50% → 顯示 50%（約 100000 tokens），exit $code"
else
  ng 2a "設 50% 未達預期（exit $code）：$out"
fi
q=$(timeout 20 "$BIN" autocompact </dev/null 2>&1); qc=$?
is_default "$q" "$qc" && ng 1c "對照失效：已設 50% 仍判為預設值" || ok 1c "對照：設 50% 後查詢不再判為預設值"
out=$(timeout 20 "$BIN" autocompact 600000 </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q "600000"; then
  ok 2b "設 600000（超過 200K 視窗）→ 保留整個視窗，exit $code"
else
  ng 2b "設 600000 未達預期（exit $code）：$out"
fi

# 3 AC-094-03：/autocompact 0 → 自動壓縮停用；上下文塞滿時出現明確提示而非靜默失敗。
out=$(timeout 20 "$BIN" autocompact 0 </dev/null 2>&1); code=$?
echo "$out" | head -20
# AC-094-03 要求停用，提示是「對話填滿窗口時」（NFR-094-03），不是設定當下；填滿時的提示本腳本不驗
q=$(timeout 20 "$BIN" autocompact </dev/null 2>&1)
if [ "$code" -eq 0 ] && grep -q "已關閉" <<<"$out" && grep -q "已關閉" <<<"$q"; then
  ok 3 "設 0 → 已關閉，再查詢仍為已關閉，exit $code"
else
  ng 3 "設 0 未顯示關閉（exit $code）：$out ｜再查：$q"
fi

# 4 AC-094-04：CLAUDE_CODE_AUTOCOMPACT_WINDOW=25% → 新 session 以 25% 生效；對話框顯示 25%。
out=$(CLAUDE_CODE_AUTOCOMPACT_WINDOW=25% timeout 20 "$BIN" autocompact </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q "25%.*50000\|50000.*25%"; then
  ok 4 "環境變數 25% → 顯示 25%（約 50000 tokens；環境變數 CLAUDE_CODE_AUTOCOMPACT_WINDOW），exit $code"
else
  ng 4 "環境變數 25% 未生效（exit $code）：$out"
fi

# 5 AC-094-05：settings 設 autoCompactWindow "30%" → 新 session 預設 30%；/autocompact 80% 後顯示 80% 且 settings 被更新。
cat > "$SB/.claude/settings.json" <<'EOF'
{
  "autoCompactWindow": "30%"
}
EOF
out=$(timeout 20 "$BIN" autocompact </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q "30%"; then
  ok 5a "settings autoCompactWindow 30% → 新 session 顯示 30%，exit $code"
else
  ng 5a "settings 30% 未生效（exit $code）：$out"
fi
out=$(timeout 20 "$BIN" autocompact 80% </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q "80%.*160000\|160000.*80%"; then
  ok 5b "設 80% → 顯示 80%（約 160000 tokens；已寫入 settings），exit $code"
else
  ng 5b "設 80% 未達預期（exit $code）：$out"
fi
settings_after=$(cat "$SB/.claude/settings.json")
if echo "$settings_after" | grep -q "80%"; then
  ok 5c "settings 已更新為 80%"
else
  ng 5c "settings 未被更新為 80%：$settings_after"
fi

# 6 AC-094-06：/autocompact 101% 或 abc → 錯誤訊息、設定不變。
out=$(timeout 20 "$BIN" autocompact 101% </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -ne 0 ] && echo "$out" | grep -qi "不合法"; then
  ok 6a "101% → 錯誤訊息，exit $code"
else
  ng 6a "101% 未回錯誤（exit $code）：$out"
fi
out=$(timeout 20 "$BIN" autocompact abc </dev/null 2>&1); code=$?
echo "$out" | head -20
if [ "$code" -ne 0 ] && echo "$out" | grep -qi "不合法"; then
  ok 6b "abc → 錯誤訊息，exit $code"
else
  ng 6b "abc 未回錯誤（exit $code）：$out"
fi
out=$(timeout 20 "$BIN" autocompact </dev/null 2>&1); code=$?
echo "$out" | head -20
if echo "$out" | grep -q "80%"; then
  ok 6c "非法值後設定不變，仍為 80%（exit $code）"
else
  ng 6c "非法值後設定被改變（exit $code）：$out"
fi

exit $fail
