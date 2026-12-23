**Task ID:** SA-344（規格：`ommd purge` 納入背景工作階段的紀錄與輸出檔）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**Priority:** Medium。排在 REQ-289 FR-289-05 f 的修訂之後。
**Background:** swe 在 SA-089（PR #699）發現，`~/.moda/background-sessions/` 留有專案資料，REQ-069 沒有涵蓋。#699 只在輸出說明，不刪除。

**PM 已查證（main 讀碼，`crates/oh-my-moda-cli/src/commands/background/store.rs`）：** 每個背景工作階段有 `<id>.json`（含 `cwd`、`argv` 啟動參數、對話 ID）與 `<id>.log`（終端輸出）。目錄可由 `OMMD_BACKGROUND_SESSIONS_DIR` 改變。`argv` 含使用者的 prompt，log 含對話內容。

**PM 裁決：納入 purge。** 理由：CC 的 `claude purge` 說明列出 transcripts、task lists、debug logs、file-edit history、prompt history 與專案條目（https://code.claude.com/docs/en/cli-reference ）；使用者執行 purge 後，不應仍留有該專案的 prompt 與輸出。

**Scope：** 在 REQ-069 新增條文與 AC：
1. 刪除屬於該專案的 `<id>.json` 與 `<id>.log`；歸屬、無法判定、`--all`、`-i`、`--dry-run` 依 FR-069-12 的規則，並支援 `OMMD_BACKGROUND_SESSIONS_DIR`。紀錄中的 `log_path` 若指到該目錄以外，不得刪除。
2. **執行中的背景工作階段：** 先以本機 CC 實測 `claude purge` 如何處理執行中的 `--bg` 工作。沒有明確的 CC 行為可依時，採 PM 預設：保留並列出，提示先執行 `ommd stop <id>`；刪掉紀錄會使 `ommd stop`、`logs`、`attach` 找不到仍在執行的行程。
3. 順便核對：上列 CC 刪除的資料中，ommd 有沒有對應的檔案（例如 debug log、prompt 歷史）仍未納入。有就一併寫進條文。

**Constraints:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；指令用 Bash tool 實際執行並貼真實輸出；改 repo 檔用 Edit／Write；purge 只能在隔離 HOME 執行，不得碰真實 HOME；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
**Done when:** 條文與 AC 已 commit，Reply 寫明實測結果與 commit，並通知 pm。

## Reply
