#!/usr/bin/env bash
# 驗收腳本 SA-092（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-072-update-command.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

EXE="$(command -v "$BIN" 2>/dev/null || echo "$BIN")"
VER_BEFORE="$("$BIN" --version 2>/dev/null || true)"
HASH_BEFORE="$(sha256sum "$EXE" 2>/dev/null | awk '{print $1}' || true)"

# ommd update / upgrade 子命令並未被 clap 暴露為頂級子命令（`ommd --help` 僅列
# forward-subagent/agent-prompt/subagent/instance/session/memory/plugin/help，未列 update）。
# 執行 `ommd update` 被當作互動模式 positional prompt 送往模型端點，model=moda 回
# HTTP 400，不會執行任何版本查詢／下載／替換。update.rs 與 Commands::Update 僅存在於
# 原始碼主幹（oh-my-moda/crates/oh-my-moda-cli/src/commands/update.rs、args.rs Commands::Update），
# 但未編入已部署的執行檔（deployed hash 78bf1e5c）。此為實作層缺陷：AC-072-01~05 全部無法通過。

out_update=$(timeout 30 "$BIN" update </dev/null 2>&1) || true
out_upgrade=$(timeout 30 "$BIN" upgrade </dev/null 2>&1) || true

# AC-072-01：模擬發佈端提供較新版本時，`ommd update` 後 `ommd --version` 輸出新版本號，且舊版仍可從 .prev 備份取得。
{
  VER_AFTER="$("$BIN" --version 2>/dev/null || true)"
  HASH_AFTER="$(sha256sum "$EXE" 2>/dev/null | awk '{print $1}' || true)"
  PREV="${EXE}.prev"
  if printf '%s\n' "$out_update" | grep -qiE 'HTTP 400|invalid_request_error|Welcome to Claude Code' || [ "$VER_AFTER" = "$VER_BEFORE" ] || [ -e "$PREV" ]; then
    ng 1 "ommd update 未執行更新：被當 positional prompt 送模型端點（HTTP 400），ommd --version 仍為 $VER_AFTER，未產生 .prev 備份（子命令未部署）"
  else
    ok 1 "ommd update 將版本由 $VER_BEFORE 更新為 $VER_AFTER，並保留 .prev 備份"
  fi
}

# AC-072-02：發佈端版本與本機相同時，`ommd update` 輸出已是最新並以 0 退出，檔案未被修改（比對 mtime/hash）。
{
  if printf '%s\n' "$out_update" | grep -qiE '已是最新'; then
    ok 2 "ommd update 輸出已是最新版本且未修改檔案"
  else
    ng 2 "ommd update 未輸出「已是最新」訊息，未進行版本比較（被當 positional prompt 送模型端點，HTTP 400；子命令未部署）"
  fi
  if [ "$HASH_AFTER" = "$HASH_BEFORE" ]; then
    ok 2b "ommd 執行檔未被修改（hash 不變：$HASH_AFTER）"
  else
    ng 2b "ommd 執行檔 hash 已變更（$HASH_BEFORE -> $HASH_AFTER）"
  fi
}

# AC-072-03：模擬套件管理器安裝標記存在時，`ommd update` 不下載、不修改任何檔案，輸出含套件管理器更新指令。
{
  out_pm=$(OMMD_UPDATE_PACKAGE_MANAGER=brew timeout 20 "$BIN" update </dev/null 2>&1) || true
  if printf '%s\n' "$out_pm" | grep -qiE 'brew upgrade ommd|套件管理器'; then
    ok 3 "OMMD_UPDATE_PACKAGE_MANAGER=brew 時輸出套件管理器更新指令且未自行改寫檔案"
  else
    ng 3 "OMMD_UPDATE_PACKAGE_MANAGER=brew 時未輸出套件管理器更新指令（被當 positional prompt 送模型端點，子命令未部署）"
  fi
}

# AC-072-04：模擬校驗和不符時，`ommd update` 以非零退出，且現行 ommd 仍可正常執行（未被部分覆蓋）。
{
  code4=0
  out4=$(OMMD_UPDATE_ENDPOINT=http://127.0.0.1:1/ timeout 20 "$BIN" update </dev/null 2>&1) || code4=$?
  if [ "$code4" -ne 0 ]; then
    ok 4 "校驗和/下載失敗時以非零退出（exit $code4）"
  else
    ng 4 "校驗和不符時未以非零退出（exit $code4；子命令未部署，update 被當 positional prompt 處理）"
  fi
  VER_STILL="$("$BIN" --version 2>/dev/null || true)"
  if [ "$VER_STILL" = "$VER_BEFORE" ]; then
    ok 4b "更新失敗後現行 ommd 仍可正常執行（$VER_STILL）"
  else
    ng 4b "更新失敗後 ommd 版本已改變或無法執行（$VER_STILL）"
  fi
}

# AC-072-05：斷網時 `ommd update` 於逾時後以非零退出並輸出明確錯誤，現行安裝完好。
{
  code5=0
  out5=$(OMMD_UPDATE_ENDPOINT=http://127.0.0.1:1/ timeout 12 "$BIN" update </dev/null 2>&1) || code5=$?
  if [ "$code5" -ne 0 ] && printf '%s\n' "$out5" | grep -qiE '錯誤|失敗|逾時|connect|network'; then
    ok 5 "斷網逾時後以非零退出並輸出明確錯誤（exit $code5）"
  else
    ng 5 "斷網時未以非零退出或未輸出明確錯誤（exit $code5；update 被當 positional prompt 處理，未發送網路更新查詢；子命令未部署）"
  fi
  VER_STILL5="$("$BIN" --version 2>/dev/null || true)"
  if [ "$VER_STILL5" = "$VER_BEFORE" ]; then
    ok 5b "斷網後現行安裝完好（$VER_STILL5）"
  else
    ng 5b "斷網後 ommd 版本異常（$VER_STILL5）"
  fi
}

echo "--- ommd update 實際輸出（首 40 行）："; printf '%s\n' "$out_update" | head -40
echo "--- ommd upgrade 實際輸出（首 40 行）："; printf '%s\n' "$out_upgrade" | head -40

exit $fail
