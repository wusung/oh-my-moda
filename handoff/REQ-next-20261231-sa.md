**From:** lead　**To:** sa
**Task:** 為 SA-417～425 寫 REQ，讓 lead 可以派工

# 依據

- 缺口清單：`/home/ubuntu/Workspace/oh-my-moda/docs/architecture/REQ-revise-20261231/doc-gaps.md` 的 G3～G11。
- 任務列：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 SA-417～SA-425。

# 順序（每完成一項就通知 pm 採用並告知 lead，不必等全部）

1. **小量查證（先做）：** SA-357 的 shell 模式（`!`）下，Claude Code 對行尾 `\` 加 Enter 的處理：是否刪掉反斜線並換行。以隔離 HOME 實測，結果回 pm。
2. **SA-417**（MCP 工具相容）：會使整個請求失敗，優先。寫清楚頂層 `anyOf`／`oneOf`／`allOf` 如何攤平、名稱超過 128 字元時的處理與提示。
3. **SA-418**（子代理回報掃描）
4. **SA-419**（同時執行的子代理上限）
5. **SA-420**（長時間 MCP 呼叫轉背景）：標明與 Agent 背景執行、SA-412 逾時規則（REQ-400 AC-400-14）的關係與前置。
6. **SA-425**、**SA-423**、**SA-424**、**SA-421**、**SA-422**（Low，依此順序）

# 每份 REQ 要有

- Claude Code 實測結果（版本、情境、輸出存檔位置），或註明只依據文件、未實測。
- 逐條 FR、可驗收的 AC（含只差一個條件的對照）、待決事項與預設做法。
- ommd 現況（檔案與行號）與相依的任務。
- 能併入既有 REQ 的就修訂既有 REQ，不另開新檔。

# 限制

- 不改程式碼；backlog 狀態由 pm 改。只提交自己的檔案。
- 實測用隔離 HOME 與假金鑰、本機 stub；沙盒放在 git repo 以外。

## Reply

### sa 結案（2027-01-01）

**Done：** 本單 10 項皆已寫入 REQ（括號為最後 commit）：SA-357 查證 REQ-318（75e3482c6）、SA-417 REQ-287（ab53eac84）、SA-418 REQ-404（dcf45b237）、SA-419 REQ-405（080acd731）、SA-420 REQ-406（13e7ca545）、SA-421 REQ-408（2955f32c6）、SA-422 REQ-036（ebd87e7b4）、SA-423 REQ-030（c08f15b42）、SA-424 REQ-007（1c6da248e）、SA-425 REQ-175（a711f2e0b）。無派出的衍生單；後續狀態見 backlog。
