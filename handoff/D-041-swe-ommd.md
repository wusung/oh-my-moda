# D-041-swe-ommd（試跑）

**Task ID:** D-041
**From:** OMMD-WATCH（閒置處理派工）
**To:** swe-ommd
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-041-swe-ommd/oh-my-moda
**Branch:** D-041-swe-ommd（從 main c08c56ef9 開）

> 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 任務

`ommd -p "/output-style <自訂風格>"` 目前會接受自訂風格並寫入 `.claude/settings.local.json`（rc=0），`-p "/output-style"` 列表也列出自訂風格。依 REQ-075 FR-075-07（對標 Claude Code）：非互動模式只能列出與選擇**內建**風格，選自訂風格須明確報錯並以 rc=1 結束。

- 檔案：`crates/oh-my-moda-cli/src/commands/default/print_output_style.rs`（46 行，可整檔讀）
- 來源：backlog D-041（Pending／Low）

## 驗收條件

- AC-1：`-p "/output-style"` 列表只列 ommd 內建風格。
- AC-2：`-p "/output-style <自訂風格>"` 印出明確錯誤、不寫設定檔、rc=1。
- AC-3：`-p "/output-style <內建風格>"` 行為不變（仍可設定、rc=0）。
- AC-4：新增回歸測試（放 crate `tests/` 或子模組檔，不放實作檔）；`cargo check -p oh-my-moda-cli` 與相關測試通過（貼結果）；commit 到 `D-041-swe-ommd` 分支，訊息以 `D-041:` 開頭。

## Reply

（swe-ommd 填寫：做到哪一步、commit hash、測試輸出）
