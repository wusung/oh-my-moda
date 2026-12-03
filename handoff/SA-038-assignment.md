*** Begin File ***
**Task ID:** SA-038
**From:** lead (wD:pT)
**To:** SA
**Assignee:** sa (wD:p18)
**Background:** 定義 "Fork session" 功能。需在 `moda` CLI 中实現分裂遊戲工作（fork session），使用現有槽組對應安裝及界面。
**Scope:**
- 在 `crates/oh-my-omda-cli/src/main.rs` 中新增 `fork-session` 子命令，多線許待 `moda fork <args>`
- 定義 CLI 參數 `--fork-id` 以記錄 fork session ID，建立一套 “fork context”（名稱，狀態）
- 定義 config/setting 讓 CLI 能使用 “forked” 定義的 用戶設定，並在 `moda` 登入時將列出可能的 fork session，以驗證試驗性。
- 將此功能包含在 REQ-038-fork-session.md，包含 出版片、數據型，用於 CI 測試、評估別證。
**Acceptance Criteria:**
- REQ 文件 `REQ-038-fork-session.md` 完整、格式正確，其中許待評估合法、支援執行測試。
- `moda fork --help` 顯示 fork-session 參數、新子命令。
- CI 測試 並確認 `moda fork` 在 現有庫中成功執行。
**Artifact Location:** handoff/SA-038-assignment.md
*** End File ***