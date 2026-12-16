#!/usr/bin/env bash
# 驗收腳本 SA-087（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-067-auto-mode-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# 隔離設定檔：僅在沙盒內產生，不改 ~/.claude/、不依賴沙盒外檔案，不讀不印金鑰。
export OMMD_SETTINGS_FILE="$SB/ommd-sa087-settings.json"
rm -f "$OMMD_SETTINGS_FILE"

# 判斷「auto-mode 子命令不可用（未暴露，或退回互動模式回 HTTP 400）」。
unavailable() { grep -qiE 'HTTP 400|model endpoint|Invalid model name|Welcome to Claude|未識別的子命令|unrecognized subcommand' "$1" 2>/dev/null; }

# 1 AC-067-01：使用者未設定任何 autoMode 時，`ommd auto-mode config` 輸出的 JSON 與 `ommd auto-mode defaults` 輸出的規則等價。
printf '{}\n' > "$OMMD_SETTINGS_FILE"
C1=$(mktemp); D1=$(mktemp)
timeout 20 "$BIN" auto-mode config </dev/null >"$C1" 2>&1
timeout 20 "$BIN" auto-mode defaults </dev/null >"$D1" 2>&1
if { unavailable "$C1" || unavailable "$D1"; } || ! jq -e . "$C1" >/dev/null 2>&1 || ! jq -e . "$D1" >/dev/null 2>&1; then
  ng 1 "auto-mode config / defaults 子命令不可用（未暴露或進入互動模式回 HTTP 400），無法產出合法 JSON"; echo "--- config ---"; head -20 "$C1"; echo "--- defaults ---"; head -20 "$D1"
else
  if diff -q <(jq -S . "$C1") <(jq -S . "$D1") >/dev/null 2>&1; then ok 1 "未設定 autoMode 時 config 與 defaults 輸出等價"; else ng 1 "config 與 defaults 輸出不等價"; head -20 "$C1" "$D1"; fi
fi
rm -f "$C1" "$D1"

# 2 AC-067-02：加入自訂 allow 規則後 config 顯示自訂值，其餘為預設；reset -y 後 config 完全等同 defaults。
printf '{"autoMode":{"allow":[{"label":"custom:bash-ls","description":"自訂唯讀 ls","tool":"bash","pattern":"ls *"}]}}\n' > "$OMMD_SETTINGS_FILE"
C2=$(mktemp); D2=$(mktemp); R2=$(mktemp); C2b=$(mktemp)
timeout 20 "$BIN" auto-mode config </dev/null >"$C2" 2>&1
timeout 20 "$BIN" auto-mode defaults </dev/null >"$D2" 2>&1
timeout 20 "$BIN" auto-mode reset -y </dev/null >"$R2" 2>&1
timeout 20 "$BIN" auto-mode config </dev/null >"$C2b" 2>&1
if { unavailable "$C2" || unavailable "$D2" || unavailable "$R2" || unavailable "$C2b"; } || ! jq -e . "$C2" >/dev/null 2>&1 || ! jq -e . "$D2" >/dev/null 2>&1 || ! jq -e . "$C2b" >/dev/null 2>&1; then
  ng 2 "auto-mode config / defaults / reset -y 子命令不可用，無法驗證自訂規則與重置"; echo "--- config(設自訂後) ---"; head -20 "$C2"; echo "--- reset -y ---"; head -20 "$R2"; echo "--- config(重置後) ---"; head -20 "$C2b"
else
  has_custom=$(jq -e '.allow[]? | select(.label=="custom:bash-ls")' "$C2" >/dev/null 2>&1 && echo yes || echo no)
  if [ "$has_custom" = "yes" ] && diff -q <(jq -S . "$C2b") <(jq -S . "$D2") >/dev/null 2>&1; then
    ok 2 "自訂 allow 規則出現在 config；reset -y 後 config 與 defaults 完全相同"
  else
    ng 2 "自訂規則未正確顯示或 reset -y 後 config 與 defaults 不同"; head -20 "$C2" "$C2b" "$D2"
  fi
fi
rm -f "$C2" "$D2" "$R2" "$C2b"

# 3 AC-067-03：`defaults --label "bash"` 僅輸出 label 以 bash 開頭（不分大小寫）的規則。
D3=$(mktemp)
timeout 20 "$BIN" auto-mode defaults --label bash </dev/null >"$D3" 2>&1
if unavailable "$D3" || ! jq -e . "$D3" >/dev/null 2>&1; then
  ng 3 "auto-mode defaults --label 子命令不可用，無法輸出過濾後的 JSON"; head -20 "$D3"
else
  only_bash=$(jq -e '(.[].[]? // empty) | select(.label | ascii_downcase | startswith("bash"))' "$D3" >/dev/null 2>&1 && echo yes || echo no)
  has_non_bash=$(jq -e '(.[].[]? // empty) | select(.label | ascii_downcase | startswith("bash") | not)' "$D3" >/dev/null 2>&1 && echo yes || echo no)
  # jq over the whole settings object: categories are environment/allow/soft_deny/hard_deny
  non_bash_count=$(jq -r '[.environment,.allow,.soft_deny,.hard_deny] | map(.[]? // empty) | map(select(.label | ascii_downcase | startswith("bash") | not)) | length' "$D3" 2>/dev/null)
  if [ "$only_bash" = "yes" ] && [ "$non_bash_count" = "0" ]; then
    ok 3 "defaults --label bash 僅輸出 label 以 bash 開頭的規則"
  else
    ng 3 "defaults --label bash 出現非 bash 前綴規則或無法過濾"; head -20 "$D3"
  fi
fi
rm -f "$D3"

# 4 AC-067-04：`reset`（無 -y）在非互動環境下必須拒絕執行並提示需要確認，不得靜默刪除設定。
R4=$(mktemp)
printf '{"autoMode":{"allow":[{"label":"x","tool":"bash"}]}}\n' > "$OMMD_SETTINGS_FILE"
timeout 20 "$BIN" auto-mode reset </dev/null >"$R4" 2>&1; RC4=$?
if unavailable "$R4"; then
  ng 4 "auto-mode reset 子命令不可用（未暴露或進入互動模式回 HTTP 400），無法在非互動環境下驗證拒絕行為"; head -20 "$R4"
elif [ "$RC4" -eq 0 ] && ! grep -qiE '拒絕|必須指定 -y|非互動|確認' "$R4"; then
  ng 4 "reset 無 -y 在非互動環境未被拒絕（退出碼 0 且無確認提示），可能靜默刪除設定"; head -20 "$R4"
else
  ok 4 "reset 無 -y 在非互動環境被拒絕並提示需要確認"
fi
rm -f "$R4"

# 5 AC-067-05：設定檔無 autoMode 區段時 `reset -y` 退出碼為 0 且設定檔內容不變。
printf '{"model":{"name":"moda"}}\n' > "$OMMD_SETTINGS_FILE"
cp "$OMMD_SETTINGS_FILE" "$SB/ommd-sa087-settings.before.json"
R5=$(mktemp)
timeout 20 "$BIN" auto-mode reset -y </dev/null >"$R5" 2>&1; RC5=$?
if unavailable "$R5"; then
  ng 5 "auto-mode reset -y 子命令不可用，無法驗證無 autoMode 區段時的 no-op 行為"; head -20 "$R5"
elif [ "$RC5" -ne 0 ] || ! diff -q "$OMMD_SETTINGS_FILE" "$SB/ommd-sa087-settings.before.json" >/dev/null 2>&1; then
  ng 5 "reset -y 無 autoMode 區段時退出碼非 0 或設定檔內容被變更"; echo "--- reset -y output ---"; head -20 "$R5"
else
  ok 5 "reset -y 無 autoMode 區段時退出碼 0 且設定檔內容不變（no-op）"
fi
rm -f "$R5" "$SB/ommd-sa087-settings.before.json"

exit $fail
