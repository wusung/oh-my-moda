**Task ID:** SA-238
**PR:** #119 https://github.com/wusung/oh-my-moda/pull/119
**分支：** SA-238-swe-20261318
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-238-swe-20261318
**Head：** b3d9eadeefee65c92a614332cbe3e231ff32190a
**標題：** 修正 CI 兩項測試失敗（git_dirty 乾淨倉庫回傳 Some(false)）
**開立：** task_pr.py 2026-12-14 18:37:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-238
分支: SA-238-swe-20261318
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-238-swe-20261318
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-238-swe-20261335.md

`git log --oneline main..HEAD`:
b3d9eade SA-238: 登錄 swe-20261335 筆記（CI lint job=lint；module_lint、check、test 本機均通過）
36857d51 SA-238: 修正 CI 兩項測試失敗（git_dirty 乾淨倉庫回傳 Some(false)）
c746d3bd SA-238: 修正環境資訊注入型別錯誤（PathBuf→Path）
5ae15d09 SA-238: 實作系統提示詞環境資訊注入 (REQ-238)

本次修正與原因：
- PR #119 CI run 49247762999 `job=lint` 於 head 36857d51 失敗（見 handoff/SA-238-verify-fail.md，分類實作缺陷）。前兩輪的 build E0631 與 git_dirty 測試合約缺陷已於 36857d51 修正。
- 本機以 CI 相同 merge-base（bdc15a9a）執行 `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 120`，無新違規；`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過（exit 0）。clippy 因 cargo-gate 僅於 CI 執行，本機無法重現 lint 失敗；`environment_injection.rs` 現狀已符合測試契約（乾淨倉庫 `git_dirty` → `Some(false)`；非倉庫或 git 執行失敗 → `None`）。
- 本輪僅補登 `docs/notes/swe/SA-238.md` 筆記（結果／根因／教訓），不改程式碼；屬本任務範圍內，無未實作條件。

驗收條件（REQ-238 AC-01~04）：
- `ommd --print` 送出的 system prompt 包含正確的當前工作目錄絕對路徑
- 包含平台資訊（作業系統、架構，例如 Linux x86_64）
- 包含當前日期（YYYY-MM-DD）
- git 狀態反映目前分支與是否有未提交變更
