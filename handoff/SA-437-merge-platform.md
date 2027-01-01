**Task ID:** SA-437
**PR:** #1218 https://github.com/wusung/oh-my-moda/pull/1218
**分支：** SA-437-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-437-swe-20262796
**Head：** 8fc1a8256100ee08eeb27ef77719492f929b08b4
**標題：** 被擋的讀取不觸發權限 hook
**開立：** task_pr.py 2027-01-01 23:06:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-437：修兩個失敗的 sa437 測試後開 PR

修復內容：
1. crates/oh-my-moda-agent/src/loop_/block_gate.rs：require_ask 中，Deny 規則已有自己的訊息時不再附加 KEY（`permissions.blockReadsOutsideWorkingDirectories`）；NeedsPrompt（如 plan 模式）與 ClassifierFailed 仍附 KEY，確保讀取封鎖原因不被蓋掉。
2. crates/oh-my-moda-config/src/permission/readonly/files.rs：blockReadsOutsideWorkingDirectories 未開啟時，readonly 判定不限制路徑必須在工作目錄內，使 plan 模式下讀取工作目錄外的檔案可放行。

所有 sa437_ 整合測試 14 過 0 不過。

Co-Authored-By: Claude Code <noreply@anthropic.com>
