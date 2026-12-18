#!/usr/bin/env bash
# 驗收腳本 SA-172（REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-172-block-outside-working-directories.md）。用法：bash <本檔> <沙盒路徑> <執行檔名，例 ommd>
# 注記：REQ-172 所有驗收條件均需模型端點觸發 Read/Write/Edit/Grep/Glob 工具呼叫才能黑箱驗證「working directories 之外的硬性路徑拒絕」；本端點模型回 HTTP 402（錢包餘額不足），無法發生任何檔案工具呼叫，故全部條件標 SKIP（與 SA-200 先例一致）。二進制 strings 已確認 `permissions.blockReadsOutsideWorkingDirectories` / `permissions.blockWritesOutsideWorkingDirectories` 鍵存在，但不構成對拒絕行為的黑箱驗證。
set -u; SB=${1:?沙盒}; BIN=${2:-ommd}; cd "$SB" || exit 2; fail=0
ok()   { echo "PASS $1 $2"; }
ng()   { echo "FAIL $1 $2"; fail=1; }
skip() { echo "SKIP $1 $2"; }

echo "=== SA-172 block outside working directories 驗收（bin=$BIN 沙盒=$SB）==="

skip 1 "AC-172-01（reads 基本）：user settings blockReadsOutsideWorkingDirectories=true；Read/Grep/Glob cwd 外檔案應全部 is_error，訊息含 blockReadsOutsideWorkingDirectories。需模型端點正常，不可觸達"
skip 2 "AC-172-02（writes 基本 + bypass）：repo settings blockWritesOutsideWorkingDirectories=true，--dangerously-skip-permissions 下 Write/Edit cwd 外路徑應全部拒絕；cwd 內 Write 正常。需模型端點正常，不可觸達"
skip 3 "AC-172-03（any-true-wins）：user true/project false 仍生效；user false/project true 仍生效；兩層 false/未設 與現行一致。需模型端點正常，不可觸達"
skip 4 "AC-172-04（allow 不穿透）：blockReads=true 且 allow 含 Read(//tmp/**)，Read /tmp/x 仍被拒絕。需模型端點正常，不可觸達"
skip 5 "AC-172-05（settings 檔寫保護）：blockWrites=true；Write cwd 內 .claude/settings.json / ~/.claude/settings.json / $OMD_SETTINGS_FILE 三案皆拒絕。需模型端點正常，不可觸達"
skip 6 "AC-172-06（repo 指名目錄不放行）：repo additionalDirectories [/opt/shared] 與 blockReads=true，Read /opt/shared/f 被拒絕；user 層 additionalDirectories 則放行。需模型端點正常，不可觸達"
skip 7 "AC-172-07（symlink）：cwd 內 symlink -> /outside/dir，Read link/file 拒絕。需模型端點正常，不可觸達"
skip 8 "AC-172-08（canonicalize 失敗 fail-closed）：Write 含無法解析元件的路徑拒絕而非放行。需模型端點正常，不可觸達"
skip 9 "AC-172-09（零請求）：mock transport 計數，block 生效前後 API 請求數一致。需模型端點正常，不可觸達"
skip 10 "AC-172-10（向後相容）：未設任一鍵時 cargo test --workspace 全綠。platform 編譯測試，不在 QA 黑箱驗收範圍"
skip 11 "AC-172-11（拒絕訊息）：訊息單行、含設定鍵名與被拒路徑、不含憑證。需模型端點正常，不可觸達"
skip 12 "AC-172-12（managed fail-closed）：非法 managed settings（permissions 語法錯誤）視為兩 block 開啟；cwd 外 Read/Write 被拒絕。需模型端點正常，不可觸達"
skip 13 "AC-172-13（transcript 可見性）：互動 session 觸發一次 block 拒絕，--resume 後 transcript 可見 tool_result is_error 與鍵名。需模型端點正常，不可觸達"
skip 14 "AC-172-14（元件邊界）：cwd=/work/proj，/work/proj2/secret.txt 不得視為 working directory 內（拒絕）。需模型端點正常，不可觸達"

echo "=== 結束（fail=$fail）==="
exit $fail
