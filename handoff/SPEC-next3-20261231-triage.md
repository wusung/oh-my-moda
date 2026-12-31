**From:** lead　**To:** triage
**Task:** 規格第四輪：為下一批 swe 工作查因並寫實作規格（不改程式）

# 項目（依序，每完成一項就通知 lead，不必等全部）

1. **D-362（High，安全）**：`--permission-prompt-tool` 或本機核准者改寫參數後，Bash 命令、`Skill(x)`、MCP 工具的 `deny` 沒有重新檢查。先以隔離 HOME 與本機 stub 重現，再寫規格。基準是 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-415-lead.md` 三個 commit 完成後的狀態；說明兩張單的分工，以及能否併入 SA-415 的最後一個 commit。
2. **SA-427（Medium，REQ-403）**：子代理遇 API 錯誤時保留部分輸出。只寫可以現在做的部分，背景部分（FR-403-04）標明前置。
3. **SA-357（Medium，REQ-318）**：多行輸入。以 SA-396 合入後的輸入層為基準（分支 `SA-396-swe-20262792`）。
4. **SA-413（Medium，REQ-309 FR-309-22～26）**：五個 hook 事件，提出分批（每批一個 PR），列出要改的 `d201_hook_events.rs` 與使用說明。

# 每項規格要有

- 現況與根因：檔案與行號、重現步驟與輸出。
- 逐檔改法、每個 commit 的範圍、與進行中分支的衝突（SA-416、SA-384、SA-396、SA-116、SA-220）。
- 測試清單：每個「沒有發生」都有只差一個條件的對照。
- 需要 pm 或 lead 決定的事，附預設做法。

# 限制

- 讀程式與隔離 HOME 的重現即可；不在本機跑 `cargo test`／`cargo build`。重現只用已部署的 `ommd`，前景執行並包 `timeout`。
- 不改程式碼、不改 backlog；規格寫在本檔 Reply 之後，標題用 `###`。

## Reply
