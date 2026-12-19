#!/usr/bin/env bash
# 驗收腳本 SA-096（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-076-statusline.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0

ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

# AC-076-01：設定 statusLine.command 為 echo "[test]"，啟動會話後狀態列顯示 [test]。
skip 1 "需模型端點與 UI 狀態列會話；非互動 CLI 無法黑箱狀態列顯示（原始碼證據：settings.rs:145 statusLine 區段，statusline.rs write_status_line:96）"

# AC-076-02：腳本 cat stdin 到檔案，驗證 JSON 含 model.display_name、context_window.used_percentage、workspace.current_dir、session_id、version。
skip 2 "需模型端點將會話狀態 JSON 經 stdin 傳給 statusLine 腳本；非互動 CLI 無法提供會話 stdin（原始碼證據：REQ-076 FR-076-02 欄位於 statusline.rs StatusLineSettings:15-30）"

# AC-076-03：refreshInterval: 1 的腳本每秒至少執行一次；event 觸發多次在 300ms 內合併為一次。
skip 3 "需 UI 事件觸發與狀態列重跑機制；非互動 CLI 無法模擬（原始碼證據：statusline.rs refresh_interval:27、effective_refresh_interval:38）"

# AC-076-04：腳本 sleep 30 時，T+5s 後狀態列仍顯示上次輸出且 UI 不卡頓；腳本被終止。
skip 4 "需 UI 執行與 5s 逾時終止機制；非互動 CLI 無法模擬（原始碼證據：NFR-076-02 5s 逾時）"

# AC-076-05：輸出含惡意控制序列時，終端不執行（被過濾僅允許 ANSI SGR 與 OSC 8）。
skip 5 "需 UI 終端渲染與控制碼消毒；非互動 CLI 無法模擬（原始碼證據：NFR-076-03 控制碼消毒）"

# AC-076-06：/statusline delete 後 settings 中 statusLine 欄位消失，狀態列恢復預設。
skip 6 "/statusline 為 slash command，需互動會話；非互動 CLI 無法執行（原始碼證據：slash_commands.rs handle_statusline:567-588、statusline.rs remove_status_line:124）"

exit $fail
