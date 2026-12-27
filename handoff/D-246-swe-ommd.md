# D-246 試用：`ommd keybindings` 與 `ommd vim` 讓人誤以為設定已生效 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-26  
**Task:** D-246（defect，Pending，Medium，lead）：`ommd keybindings` 與 `ommd vim` 讓人誤以為設定已生效：前者顯示 167 個有效綁定與 `changes apply without restart`，實際上兩者都不影響任何按鍵。  
**性質：試用。** 只跑已部署的執行檔（8d99cf529），不改 backlog／changelog，不寫合併單、不開 PR、不 push、不通知 platform。成果不進系統。  
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd`（分支 `D-246-swe-ommd`，基準 main @ 79e80f7bc，已建好）。  
**試跑規則：** 做到哪算哪；只改本 worktree；`cargo check` 驗證；commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 欲修正的內容（依 backlog D-246 條目）

- 位置：`ommd keybindings`、 `ommd vim --enable` 兩個命令，以及互動模式的 `/keybindings`（若已存在）。
- 做法：改為說明設定可驗證、但尚未對輸入生效；保留設定檔檢查與錯誤回報。`ommd vim --enable` 不再顯示「已啟用（本會話）」並聲稱命令結束後會改變會話。
- 驗收：`ommd keybindings` 與 `ommd vim --enable` 輸出改為說明設定方式而非暗示已生效；保留設定檔檢查與錯誤回報。條文見 REQ-078「分批建議」末段。
- SA-098 第 1 批、SA-097 合入時各自移除說明。

## 步驟

1. 確認執行檔版本：`timeout 20 ommd --version </dev/null | head -1`，應為 `0.0.0-main.g8d99cf529 (oh my jet)`。
2. 以 Read 工具閱讀 `ommd keybindings`、`ommd vim` 相關程式碼與互動模式的 `/keybindings`（若存在），理解目前誤導輸出。
3. 修改兩個命令輸出為說明設定可驗證、但尚未對輸入生效；保留設定檔檢查與錯誤回報。
4. `cargo check`（只檢查編譯，不跑 cargo test）。
5. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-246-swe-ommd status --short` 確認只改了本 worktree 內的檔案，commit 到 `D-246-swe-ommd` 分支。
6. 在本交接單 Reply 區填寫：版本輸出、改了哪些檔、cargo check 結果、commit hash、結論（輸出是否已改為說明而非暗示生效）。
7. 「未跑 cargo test、未改 backlog／changelog、不寫合併單、不 push、成果不進系統」。

## Reply

版本原始輸出：
`0.0.0-main.g7c65ed0fd (oh my jet)`（交接單預期 `g8d99cf529`，實際部署執行檔為 `g7c65ed0fd`）

改了哪些檔：
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/vim.rs`
- `oh-my-moda/crates/oh-my-moda-config/src/settings/keybindings/file.rs`

cargo check 結果：
`cargo check -p oh-my-moda-cli -p oh-my-moda-config` 通過（Finished dev profile，無錯誤，僅預先存在的警告）。未跑 cargo test。

commit hash：
`0853d7483`（分支 `D-246-swe-ommd`）

結論：
`ommd keybindings` 與互動 `/keybindings` 已移除 `changes apply without restart`，改為說明綁定僅可在設定檔中驗證、尚未對輸入生效；保留設定檔檢查與錯誤回報（No problems found / Warnings）。`ommd vim --enable`／`--disable` 不再宣稱「本會話」已啟用／停用，改為說明請在 settings.json 設定 `vim.editor_mode`，本命令僅顯示設定、不改變目前會話。

未跑 cargo test、未改 backlog／changelog、不寫合併單、不 push、成果不進系統。
