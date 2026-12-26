# D-167 試用：`ommd -p` 收到非 UTF-8 內容時錯誤處理不當 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-26  
**Task:** D-167（defect，Pending，Low，lead）：`ommd -p` 收到非 UTF-8 內容時錯誤處理不當：由參數傳入會崩潰（結束碼 101），由 stdin 傳入則誤報沒有提供 prompt。  
**性質：試用。** 只跑已部署的執行檔（cef2049df），不改 backlog／changelog，不寫合併單、不開 PR、不 push、不通知 platform。成果不進系統。  
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-167-swe-ommd`（分支 `D-167-swe-ommd`，基準 main @ 8f6b2ff76，已建好）。  
**試跑規則：** 做到哪算哪；只改本 worktree；`cargo check` 驗證；commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 欲修正的內容（依 backlog D-167 條目）

- 位置：`crates/oh-my-moda-cli/src/main.rs`（`std::env::args().collect()` 遇到非 UTF-8 參數會崩潰）、`crates/oh-my-moda-cli/src/commands/default.rs`（忽略 `read_to_string` 的錯誤）
- 做法：兩種來源都印出說明編碼錯誤的訊息，結束碼非零，不崩潰、不送請求；合法 UTF-8 與沒有 prompt 的行為不變。
- 驗收：兩種來源各測一次（非 UTF-8 參數、非 UTF-8 stdin），另測合法 UTF-8 與空輸入。無前置。

## 步驟

1. 確認執行檔版本：`timeout 20 ommd --version </dev/null | head -1`，應為 `0.0.0-main.gcef2049df (oh my jet)`。
2. 以 Read 工具閱讀 `main.rs` 的參數解析與 `commands/default.rs` 的 stdin 讀取，理解目前非 UTF-8 處理。
3. 修改為非 UTF-8 時印出說明編碼錯誤的訊息，結束碼非零，不崩潰、不送請求。
4. `cargo check`（只檢查編譯，不跑 cargo test）。
5. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-167-swe-ommd status --short` 確認只改了本 worktree 內的檔案，commit 到 `D-167-swe-ommd` 分支。
6. 在本交接單 Reply 區填寫：版本輸出、改了哪些檔、cargo check 結果、commit hash、結論（非 UTF-8 參數及 stdin 是否不再崩潰/誤報）。
7. 「未跑 cargo test、未改 backlog／changelog、不寫合併單、不 push、成果不進系統」。

## Reply

版本原始輸出：
（待填）

改了哪些檔：
（待填）

cargo check 結果：
（待填）

commit hash：
（待填）

結論：
（待填）

未跑 cargo test、未改 backlog／changelog、不寫合併單、不 push、成果不進系統。
