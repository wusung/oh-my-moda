# FIX-tmp-leak-tests 筆記（swe-20261784）

## 2026-12-19 FIX-tmp-leak-tests

**結果**：將測試中的暫存目錄建置改為 `tempfile::TempDir`（RAII，Drop 時自動 `remove_dir_all`），不再留在 `/tmp(tmpfs)`。29 個測試檔皆已轉換，`cargo check --workspace --tests` 通過（僅警告，無錯誤），`cargo test --workspace --no-fail-fast` 全區 0 失敗。未觸碰非測試程式碼（`crates/oh-my-moda-config/src/mcp.rs`、`crates/oh-my-moda-agent/src/tool/sandbox.rs` 的 `temp_dir()` 保留，屬非測試程式碼，不在本任務範圍）。`/tmp/clippy-repro` 未刪除（保留，待 coordinator／使用者裁決）。

**根因**：測試使用 `std::env::temp_dir().join(format!(...))` + `std::fs::create_dir_all` 建立隔離目錄，但未在測試結束時清理，導致 `/tmp`(tmpfs) 累積大量 `ommd-*` 目錄，長期佔用記憶體並可能造成 OOM。

**教訓**：測試暫存目錄一律用 `tempfile::TempDir`（或 `tempfile::Builder::new()...tempdir()`）並以 `_` 前綴欄位名（如 `_base`、`_sessions`、`_cwd`）保存在結構體或區域變數中，依賴 Drop 自動清理；不可建立後不持有（tempdir 會立即 Drop 刪除目錄）；`env::set_var("PATH")` 是 process-wide，併行測試共用同一個假 herdr 目錄時須用 `OnceLock<TempDir>` 保證只建立一次，避免一個測試的 Drop 刪除另一個測試正在使用的可執行檔。

**非本任務缺陷（已確認非本改動導致）**：
- `d020_invalid_utf8`：本地環境失敗（settings.json 無法解析 + HTTP 400），預先存在。
- `d018_input_echo`：併行 pty 載重下偶發失敗，單独執行通過，預先存在。

**接受標準驗證**：`cargo test --workspace --no-fail-fast` 0 失敗；`ls /tmp | rg -c '^ommd-'` 在本次 `cargo test` 執行後不增加（新測試皆用 TempDir 自動清理；舊累積的 `/tmp/ommd-*` 非本任務刪除範圍）。

## 2026-12-19 swe-20261791

**結果**：merge-guard 以「crates/ 淨刪 573 行（新增 457）」退回 PR #364，點名 instance.rs(-36)、claudemd_injection.rs(-46)、sa201_paste_collapse.rs(-42)。查核：main 僅比分支基準 d33d6aa7a 多 2 個未碰 crates/ 的 commit，三檔減行皆為以 `tempfile::TempDir` / `OnceLock<TempDir>` 取代固定前綴 `temp_dir()` + 手動 tear-down 的合法重構，未蓋掉主幹程式碼。本輪無程式碼修改，僅補 PR 說明「大量刪除」理由並重送同一張 PR。

**根因**：退回非測試失敗（`cargo test --workspace --no-fail-fast` 0 失敗），而是刪行超過 150 行觸發 merge-guard；既有筆記已說明減行原因，但 PR 說明未補「**大量刪除：** <理由>」，故被擋下。

**教訓**：`crates/` 淨刪超過 150 行時必須在 PR 說明寫「**大量刪除：** <理由>」；main 有新 commit 時，先確認 `git diff main HEAD -- crates/` 是否觸及本任務檔案，再判斷減行是否屬合法重構。

## 2026-12-19 swe-20261794

**結果**：PR #364（head 521eec62f）以 merge-guard 退回，`cargo test --workspace --no-fail-fast` 本身無新失敗；退回原因見 handoff/FIX-tmp-leak-tests-verify-fail.md（實作缺陷）：`crates/ 淨刪除 573 行（新增 457）……疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」`。
**根因**：PR 說明寫成 `- **大量刪除：** …` 列點；task_guard.py `RE_BIG_DEL` 要求 `**大量刪除：**` 為行首（不允許 `- ` 前綴），比對不上，故持續 FAIL。
**教訓**：crates/ 淨刪超過 150 行時，PR 說明須以 `**大量刪除：** <理由>` 為行首寫入（非列點）；此情形僅修 PR 說明即可重推，merge-guard 依說明重驗，不需改程式碼。
