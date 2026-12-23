**Task ID:** SA-217
**PR:** #732 https://github.com/wusung/oh-my-moda/pull/732
**分支：** SA-217-swe-20262344
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20262344
**Head：** c126810460a64993b26ac5c8ff328539b5062082
**標題：** SA-217: agent-prompt 以指定代理執行，名稱不明確時列出候選
**開立：** task_pr.py 2026-12-23 21:12:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**本 PR 只能在出版 hold 期間合入。**

`ommd agent-prompt` 的名稱符合多個代理時，現在會列出所有符合的名稱並以結束碼 1 結束，不再顯示 `agent not found`。

- **比對規則（FR-217-03）**：依序為名稱完全相同、不分大小寫相同、名稱包含該字串。後兩條符合多個時不送請求。
- **空白參數**：代理或提示詞是空字串或只有空白時視為缺少參數，不送請求，結束碼 2。`--json` 用法不變。
- **以指定代理執行（驗收 #1、#4a、#4b）**：main 已由 D-084（PR #630）修好，這裡只補測試，確認請求含該代理的 prompt 且只提供其 `tools` 清單內的工具。

`docs/usage.md` 已更新比對規則，標明 v0.11.0 起、尚未出版。

## 測試

- 新增 `tests/sa217_agent_prompt.rs` 10 項，以本機 stub 收到的請求內容與請求數判定，全部通過。修正前其中 3 項失敗：標籤不明確、只差大小寫的同名代理、空白參數。
- 整個 workspace 的測試分組跑完。機器負載約 50 時有 4 項與本 PR 無關的測試失敗：`sa201_paste_collapse` 3 項重跑通過；`replacing_five_thousand_lines_takes_less_than_a_second`（門檻 1 秒）單獨重跑 3 次通過 2 次。
- 本機測試的基底是 main `3c24de025`，不含之後合入的 D-213、D-219；與最新 main 合併沒有衝突。

## 任務資料

- Task ID：SA-217；分支 `SA-217-swe-20262344`
- Worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-217-swe-20262344`
- 派工單：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-217-swe-20262344.md`
- Commit：`c12681046`
- 驗收條件：AC-217-01～04、FR-217-06，測試對應見派工單 Reply；AC-217-05 由 CI 判定

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #732 ed4abfea90674e115ac827ca81856d254ec3a719（pr_merge.py）
