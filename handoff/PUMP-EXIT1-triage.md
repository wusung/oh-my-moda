## Root Cause
pump.sh 在沒有未追蹤檔案（或超過 30 分鐘的未追蹤檔案）時，會以 exit 1 結束，因為最後執行的命令是條件測試 `[ ${#untr[@]} -gt 0 ]`，在陣列為空時返回 1（偽）。

## Evidence
檔案：/home/ubuntu/Workspace/oh-my-moda/scripts/pump.sh
行號：454-456
  if [ ${#untr[@]} -gt 0 ]; then
    push "lead-untracked" 3600 "$LEAD" "推進器（事實核對）：主 working tree 有 ${#untr[@]} 個超過 30 分鐘未處理的未追蹤／未提交檔案：$(printf '%s ' "${untr[@]:0:15}")。請直接裁決並處理（commit 只提交這些路徑／加 .gitignore／移到正確位置），不用問使用者；不屬於你的半成品先問原角色。$NS"
  fi

當陣列 `untr` 為空時，條件測試返回 1，導致腳本以 exit 1 結束。

## Suggested Fix
修改腳本在沒有未追蹤檔案時以 exit 0 結束，例如：

  if [ ${#untr[@]} -gt 0 ]; then
    push "lead-untracked" 3600 "$LEAD" "推進器（事實核殺）：主 working tree 有 ${#untr[@]} 個超過 30 分鐘未處理的未追蹤／未提交檔案：$(printf '%s ' "${untr[@]:0:15}")。請直接裁決並處理（commit 只提交這些路徑／加 .gitignore／移到正確位置），不用問使用者；不屬於你的半成品先問原角色。$NS"
    exit $?
  else
    exit 0
  fi

這樣當有未追蹤檔案時，腳本會以 push 命令的退出狀態結束（成功則 0，失敗則非零）；當無未追蹤檔案時，明確以 0 結束，避免誤判失敗。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** pump.sh 行 484-486 確認存在 bug：`if [ ${#untr[@]} -gt 0 ]; then ... fi` 當 `untr` 陣列為空時條件測試返回 1，且無 `else exit 0` 分支，導致 pump.sh 可能以 exit 1 結束而非正常退出。建議修復尚未應用（pump.sh 目前仍為原始程式碼）。結論：需要修，派 swe-N 從 main 開分支修正 pump.sh 行 484-486，加入 `else exit 0` 分支，走批次合入。
**派給誰:** swe-N（從 main 開 worktree，修改 scripts/pump.sh：在 `if [ ${#untr[@]} -gt 0 ]; then ... fi` 後加入 `else exit 0`，commit 並走批次合入）
**不需修:** 否（pump.sh 退出碼 bug 需要修正）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/PUMP-EXIT1-triage.md
**預計驗證方式:** 
- 確認 pump.sh 行 484-486 已加入 `else exit 0` 分支，
- 確認 `bash -n scripts/pump.sh` 語法檢查通過，
- 確認修正分支經批次合入 main 後，pump.sh 在無未追蹤檔案時以 exit 0 結束，
