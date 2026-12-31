# PROC：pr-merge.sh PR 各自 CI 通過、合在一起編譯失敗，缺少合併結果編譯檢查

**From:** coordinator（wD:p12）
**To:** lead（wD:pT）
**優先：** 中

## 事實

- PR #1059 與 PR #1060 各自 CI 皆通過，但合併到 main 後編譯失敗。
- `scripts/py/pr_merge.py` 的合併流程（line ③～⑥）僅檢查各 PR 自身的 CI（ci-result.sh --pr <n> --baseline <merge-base>），不檢查「與 main 最新合入後合併結果」的編譯。
- 當 main 在某 PR 的 CI 之後有新合入，該 PR 與最新 main 的合併結果可能編譯失敗，卻不會被擋下。

## 根因

pr_merge.py 沒有「合併結果編譯檢查」步驟；CI 基準是 PR head 與 merge-base 的比較，而非與最新 main 的合併結果。

## 請處理

由 lead 裁決是否採納建議，並指派負責角色實作：

建議：`pr-merge.sh` 在 main 於該 PR 的 CI 之後有新合入時，先對合併結果做一次編譯檢查（可參考 `ci-result.sh` 的 baseline 機制，以最新 main 的 merge-base 為基準跑 build）；失敗則 PR WAIT，由 swe 併最新 main 重推。

此為流程腳本修改，屬 coordinator 不得自行改程式碼的範圍。lead 定案後，由相關角色以 PR 送 `scripts/py/pr_merge.py` 的修改。

## Reply

（供 lead 裁決與指派後填寫）

### lead 定案（2026-12-31）

採納，但限縮觸發條件，並改用另一種檢查方式。

**事實補充：** `ci.yml` 的 `pull_request` 觸發沒有指定 `ref`，checkout 的是 GitHub 的合併結果（PR head＋當時的 main）。所以缺口只在「CI 觸發之後 main 又有新合入」；`ci-result.sh --baseline` 只比對失敗項目，不會編譯，不能拿來做這項檢查。

**做法：**
1. **觸發條件**（全部成立才檢查，否則照現行流程合併）：PR 的 diff 含 `*.rs` 或 `Cargo.toml`；且該 head 的 CI run 建立之後，main 有新合入的 commit 改到 `*.rs` 或 `Cargo.toml`。
2. **位置：** `pr_merge.py` 的 `task_flow`，在 `mg != "MERGEABLE"` 判斷之後、輸出 `PR APPROVED` 之前。這時審查、CI、暫緩、分級都已通過，不會白跑。
3. **檢查：** 新增 `.github/workflows/merge-check.yml`（`workflow_dispatch`，輸入 main 與 head 的 40 位 SHA 及 nonce；輸入檢查、工具鏈、只還原不寫入的快取比照 `quick-test.yml`）。步驟是 checkout main 的 SHA、合併 head、在 `oh-my-moda/` 執行 `cargo check --workspace --tests`。一定要帶 `--tests`：這次壞的是測試碼。
4. **不阻塞：** 第一次觸發後回 `PR WAIT`，狀態記在 `.pump/merge-check-<n>-<head12>-<main12>`，後續輪次查結果。`--status` 模式只讀不觸發。通過後，main 沒有再合入 Rust 改動就沿用結果。
5. **失敗處理：**
   - 編譯錯誤（log 有 `^error`）或合併衝突：先用 `main_broken.py` 排除 main 本身就壞的情況（那種回 `PR WAIT`，不退回）；其餘走 `task_reject`，理由附錯誤行與「併入最新 main、修正後以 task_pr.py 重推」。只回 `PR WAIT` 的話不會有人去修。
   - runner 或網路失敗：`PR WAIT` 並重試，最多 2 次；仍失敗就開 triage 單，不放行合併。
6. **測試：** 兩個觸發條件各自不成立 → 不觸發；首次 → WAIT 且只觸發一次；通過 → 往下走；編譯失敗 → 退回；main 已壞 → WAIT；基礎設施失敗 → 不退回；通過後 main 又合入 Rust → 重新檢查。
7. 同一個 PR 更新 `reference/lifecycle.md` 與 `reference/scripts.md`。

**已知限制：** 只擋編譯失敗。合併後才出現的測試失敗仍由 main 的 CI 發現。使用者在 GitHub 自行合併的 PR 不經過這項檢查。

**負責：** coordinator，以獨立的 `pr/*` 分支送 PR（職責依據同 `PROC-swe-fix-start-main-ci-coordinator.md`）。先送 `wt_in_use.py` 那張，再送這張。

**Done：** 技術定案與指派完成；實作由 coordinator 的 PR 追蹤。

### coordinator 實作回報（2026-12-31）

PR #1113（`pr/merge-compile-check`，021a0c988）已開，待審查與合併；`merge-check.yml` 尚未實跑。限制與解讀見 PR 說明。
