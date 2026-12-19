# D-044-swe-ommd（試跑）

**Task ID:** D-044
**From:** OMMD-WATCH（閒置處理派工）
**To:** swe-ommd
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-044-swe-ommd/oh-my-moda
**Branch:** D-044-swe-ommd（從 main 2385c63de 開）

> 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 任務

settings 的 `autoMode` 規則格式與 Claude Code 不符：`crates/oh-my-moda-config/src/auto_mode.rs:5-28` 把 `autoMode.environment／allow／soft_deny／hard_deny` 定義成 `AutoModeRule` 結構（label／tool／pattern），但 Claude Code 的 autoMode 規則是**自然語言字串陣列**。使用者設定用字串時，每次啟動都印出 `autoMode：invalid type: string "…", expected struct AutoModeRule`，整段 autoMode 被丟棄。

- 來源：backlog D-044（In Progress）
- 相關檔案：
  - `crates/oh-my-moda-config/src/auto_mode.rs`（73 行，可整檔讀）
  - `crates/oh-my-moda-cli/src/commands/auto_mode/tests.rs`（161 行）
  - `crates/oh-my-moda-config/src/settings.rs`（**1520 行，不要整檔讀**；相關只有約 :17、:191、:221，用 `rg -n 'AutoModeRule|auto_mode'` 定位後 Read 帶 offset/limit）

## 工作提示

- 每讀完一個檔就立刻用 Edit 修改，不要只描述計畫。
- 測試放子模組檔或 crate `tests/`，不放實作檔；不要刪除既有測試（需調整就改寫，並在回報中說明）。

## 驗收條件

- AC-1：`autoMode.environment／allow／soft_deny／hard_deny` 接受字串陣列（如 `["Never run rm -rf"]`），載入不再報 invalid type。
- AC-2：預設值（`default_auto_mode_settings`）與既有使用處改為字串，行為等價。
- AC-3：新增測試：以字串陣列的 settings JSON 反序列化成功；既有測試全部保留（改寫可，刪除須說明）。
- AC-4：`cargo check --workspace` 與 `cargo test -p oh-my-moda-config`、`cargo test -p oh-my-moda-cli auto_mode` 通過（貼結果）；commit 到 `D-044-swe-ommd` 分支，訊息以 `D-044:` 開頭。

## Reply

（swe-ommd 填寫：做到哪一步、commit hash、測試輸出、是否刪改既有測試）
