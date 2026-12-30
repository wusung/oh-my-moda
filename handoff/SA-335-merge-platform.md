**Task ID:** SA-335
**PR:** #1021 https://github.com/wusung/oh-my-moda/pull/1021
**分支：** SA-335-swe-20262674
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-335-swe-20262674
**Head：** 6ee78d52f410a27910bf7b7d07d7e4b9031ecd92
**標題：** 恢復會話時在畫面重播先前的對話
**開立：** task_pr.py 2026-12-30 07:38:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-335，REQ-010 FR-010-15～23、AC-010-13～21）

互動模式以 `--resume`、`--continue`、`--session-id`、`--fork-session` 或 `/resume` 恢復會話時，現在會先在畫面印出先前的對話，與 Claude Code 相同。以前只印 `Session: <id> (loaded)`。

- 顯示最後 200 筆訊息，格式與進行中相同，但沒有耗時列。
- 工具錯誤只依紀錄的標記顯示；沒有結果的呼叫顯示 `Interrupted`。
- 壓縮過的會話從最後一次壓縮之後開始，前面有一行說明與會話紀錄檔路徑。
- `/resume` 選定會話後先清除畫面。取消或找不到會話時，畫面不變。
- `-p`，以及 stdin 或 stdout 不是終端時，輸出不變。

## 做法

- `history/replay.rs` 決定顯示哪些內容，`tool_render/replay.rs` 印工具呼叫，`interactive/replay.rs` 依序印出。工具標頭、結果、Markdown 與使用者訊息都用進行中的同一套函式。
- 內容取自已載入記憶體的紀錄，不重新讀檔，也不寫檔。
- 不認得的紀錄行會略過。

## 行為變更（需列入 v0.12.0 changelog）

- 恢復會話時，畫面會多出先前的對話；`/resume` 會清除畫面。

## 限制

- `Write`、`Edit` 顯示工具的結果文字，不顯示差異，因為紀錄沒有檔案原內容。
- 以 `/<技能>` 送出的訊息只顯示技能目錄那一行，紀錄中沒有原本的命令。
- `/goal` 自動接續的提示會顯示成使用者訊息。
- `/teleport` 不重播，規格沒有列入。

## 測試（GitHub Actions）

- 單元測試：200 筆範圍、配對結果、補上的結果、壓縮點、系統代送的文字。
- 端到端 `sa335_`（pty 與本機 stub）：AC-010-13～21。其中 AC-010-13 先實際對話，再以四種方式恢復，逐列比對兩個畫面。
- 既有測試改了兩處等待條件（`sa201_paste_collapse`、`sa347_compact_interactive`）：原本等的文字現在會先出現在重播內容中。
- 測試用的畫面模擬器 `d217_support/screen.rs` 補上 `ESC D`；缺少它時，重播後的游標位置會算錯。
- 執行版本：agent 的 `--lib tool_render`、`history`、`skill` 在 `382470b0d` 通過；最終 commit `6ee78d52f` 只改上述模擬器，cli 整套（2854 項）與 `sa335_` 兩次都通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1021 e2679f43f43736db80d85ca45935c4f774c9c62c（pr_merge.py）
