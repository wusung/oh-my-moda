**Task ID:** SA-238
**PR:** #119 https://github.com/wusung/oh-my-moda/pull/119
**分支：** SA-238-swe-20261318
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-238-swe-20261318
**Head：** 36857d516bc8d7a54f78801318b61dee394a9273
**標題：** 修正 CI 兩項測試失敗（git_dirty 乾淨倉庫回傳 Some(false)）
**開立：** task_pr.py 2026-12-14 16:48:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-238
分支: SA-238-swe-20261318
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-238-swe-20261318
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-238-swe-20261332.md

`git log --oneline main..HEAD`:
36857d51 SA-238: 修正 CI 兩項測試失敗（git_dirty 乾淨倉庫回傳 Some(false)）
c746d3bd SA-238: 修正環境資訊注入型別錯誤（PathBuf→Path）
5ae15d09 SA-238: 實作系統提示詞環境資訊注入 (REQ-238)

失敗原因（CI run 49216588091，head c746d3bd）：
`CI NEWFAIL 2 boot3_hooks::a4_real_git_guard_blocks_git_stash, oh_my_moda_agent::environment_injection::tests::git_dirty_tracks_uncommitted_changes run=49216588091`，分類實作缺陷（見 handoff/SA-238-verify-fail.md）。

本次修正：
- oh-my-moda/crates/oh-my-moda-agent/src/environment_injection.rs：`git_dirty` 在乾淨倉庫時回傳 `Some(false)`（`git status --porcelain` 輸出為空表示乾淨，不再被 `git_output` 的 `.filter(!is_empty)` 過濾成 `None`）；非倉庫或 git 執行失敗仍回傳 `None`，與測試契約一致。
- docs/notes/swe/SA-238.md：新增本輪（swe-20261332）筆記（結果／根因／教訓）。

未變更：驗收條件（REQ-238 AC-01~04）、行為與範圍；不屬其他任務的條件無，故無未實作項目。

驗收條件：
- `ommd --print` 送出的 system prompt 包含正確的當前工作目錄絕對路徑
- 包含平台資訊（作業系統、架構，例如 Linux x86_64）
- 包含當前日期（YYYY-MM-DD）
- git 狀態反映目前分支與是否有未提交變更

本機驗證：`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均全通過（boot3_hooks 10/10，environment_injection 8/8；全工作區 55 個 test result 皆 ok、0 failed）。
