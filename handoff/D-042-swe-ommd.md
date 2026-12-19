# D-042-swe-ommd（試跑）

**Task ID:** D-042
**From:** OMMD-WATCH（閒置處理派工；D-033 未修期間改派小範圍任務，依 triage 04:36 裁決）
**To:** swe-ommd
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-042-swe-ommd/oh-my-moda
**Branch:** D-042-swe-ommd（從 main c3d0a0ce3 開）

> 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。

## 任務

`ommd context all` 網格模式中，含中文的行右邊框沒對齊：寬度以字元數計，沒以顯示寬度計（中日韓全形字應算 2 欄）。長建議行也會超出邊框。

- 檔案：`crates/oh-my-moda-agent/src/context_command.rs`（429 行）；`render_grid` 在約 :217，寬度計算約 :375。
- 測試子模組：`crates/oh-my-moda-agent/src/context_command/tests.rs`。
- `unicode-width` 0.2 已在 Cargo.lock 相依樹中，可在 `oh-my-moda-agent/Cargo.toml` 直接加。
- 來源：backlog D-042（Pending／Low）。PM 修法：網格的寬度計算與截斷改用顯示寬度，超出框寬的長建議換行或截斷；補含中文的回歸測試。

## 工作提示（D-033 未修：單次生成超過 30 秒會中斷）

- 用 `rg -n` 定位，Read 帶 offset/limit 只讀 :200-:429 一帶，不要整檔重複讀。
- 每步做小：先改寬度函式 → cargo check → 再加測試。

## 驗收條件

- AC-1：網格每行（含中文）的顯示寬度都等於框線寬度（以 `UnicodeWidthStr::width` 計）。
- AC-2：超出框寬的長行被截斷或換行，不超出邊框。
- AC-3：`context_command/tests.rs` 新增含中文的回歸測試，斷言每行顯示寬度一致。
- AC-4：`cargo check -p oh-my-moda-agent` 與 `cargo test -p oh-my-moda-agent context_command` 通過（貼結果）；commit 到 `D-042-swe-ommd` 分支，訊息以 `D-042:` 開頭。

## Reply

（swe-ommd 填寫：做到哪一步、commit hash、測試輸出）
