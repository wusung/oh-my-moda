**Task ID:** D-267
**來源：** 驗收實測 D-267（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-267.md`）；判定與根因見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-267-details-triage.md`
**失敗項目**：`ommd plugin details <名稱>` 對本機路徑安裝的外掛顯示 `Path: default` 與 `✗ Plugin path 'default' does not exist`（外掛名 demo、up-root 皆然）

**原因（triage 程式碼讀取，視為資料）**：`crates/oh-my-moda-cli/src/commands/plugin/details.rs` 依名稱查註冊表時取 `p.source`（安裝來源標籤，本機安裝為 `default`），未讀 `p.path`（`plugin/state.rs:22`，安裝目錄，D-092）。

**修正要求：**
- 註冊表條目有 `path` 時，以 `path` 作為讀取路徑與 `Path:` 顯示值。
- 無 `path` 時（例如 `managed-redirect:*`，`path: None`）不把標籤當路徑顯示，改輸出說明。
- 路徑不存在時退出碼維持 1。
- 不改 `install` 寫入 `path`、不改 `list` 的 `source=` 顯示。

**疑點（待重現）：** QA 記錄 exit 0；程式碼路徑為 exit 1。以直接執行（不經管線）判定 `$?` 並寫入 Reply。

**驗證（必做，貼實跑輸出）：**
1. 測試：本機目錄安裝後 `details` 列出元件、`Path:` 為絕對安裝路徑、退出碼 0；`managed-redirect:*` 條目不把標籤當路徑。
2. 直接執行的 `$?`。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
4. 交 qa 重跑 `details`（demo、up-root）；AC-063-04、15～19 不退步。

**分類：** 實作缺陷
