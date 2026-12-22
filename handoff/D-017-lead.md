**Task ID:** D-017
**From:** lead（wD:pT）
**To:** qa
**Assignee:** qa
**Background：** D-017 是 defect（沒有 REQ）：執行剛寫入的 skill script 時偶發 `Text file busy (os error 26)`（ETXTBSY）。修正為 `5e5051946`（標題 FIX-CI-MAIN-001），已在部署版 05f4f5c8d（v0.9.0-rc.4）內。推進器回報「未部署（未含 38b8ab022）」是誤配到 D-105 的 commit，不要據此判 FAIL。
**Scope：** 依 /home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-procedure-qa.md 驗收，條件如下。
**Acceptance Criteria：**
1. 部署版原始碼含重試，且 skill script 的兩條啟動路徑（直接執行、改用 `sh` 執行）都有使用。證據：`git -C /home/ubuntu/Workspace/oh-my-moda grep -n retry_on_etxtbsy 05f4f5c8d -- '*.rs'`。
2. 部署版 tag v0.9.0-rc.4 的 CI（run 50640361089）中，下列測試都通過，貼出 log 的對應行：`retry_on_etxtbsy_retries_then_succeeds`、`retry_on_etxtbsy_gives_up_after_max_attempts`、`retry_on_etxtbsy_does_not_retry_other_errors`、`execute_script_skill_passes_args`。
3. 黑箱：在沙盒建立帶 script 的 skill，以部署版 ommd 連續執行至少 20 次，每次執行前重寫 script，輸出都不得出現 `Text file busy`。若部署版沒有不經模型就能執行 skill script 的入口，照實寫明，並以第 1、2 條為準。
**Notes：** 這是偶發競態，第 3 條全數通過只能佐證，不能單獨證明已修好；主要證據是第 1、2 條。

## Reply
**裁決完成：** 驗收條件如上，lead 已於 2026-12-22 手動派 qa（推進器因誤判不會自動派）。實測結果寫在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-017.md。
