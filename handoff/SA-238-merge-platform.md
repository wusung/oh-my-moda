**Task ID:** SA-238
**PR:** #119 https://github.com/wusung/oh-my-moda/pull/119
**分支：** SA-238-swe-20261318
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-238-swe-20261318
**Head：** c746d3bd806ef2e1dc850d0764977cda236bb527
**標題：** SA-238 系統提示詞環境資訊注入 (REQ-238)
**開立：** task_pr.py 2026-12-14 13:03:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-238
分支: SA-238-swe-20261318
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-238-swe-20261318
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-238-swe-20261325.md

`git log --oneline main..HEAD`:
c746d3bd SA-238: 修正環境資訊注入型別錯誤（PathBuf→Path）
5ae15d09 SA-238: 實作系統提示詞環境資訊注入 (REQ-238)

失敗原因（CI run 49172225333：build-test / lint / windows_build 皆失敗）：
`environment_injection.rs:70-71` `error[E0631]: type mismatch in function arguments`。
`cwd` 來自 `std::env::current_dir()`，型別 `Option<PathBuf>`；`cwd.as_ref().and_then(git_branch)` 的函數項不套用 `&PathBuf → &Path` 的 deref 轉換，`git_dirty` 同樣。三個 job 因此全數編譯失敗，PR #119 合入 main 前擋下。

本次修正：
- oh-my-moda/crates/oh-my-moda-agent/src/environment_injection.rs：將 `and_then(git_branch)` / `and_then(git_dirty)` 改為 `and_then(|cwd| git_branch(cwd))` / `and_then(|cwd| git_dirty(cwd))`，在呼叫點套用 deref 轉換，消除 E0631。
- docs/notes/swe/SA-238.md：新增本輪（swe-20261325）筆記（結果／根因／教訓）。

未變更：驗收條件（REQ-238 AC-01~04）、行為與範圍。
驗收條件：
- `ommd --print` 送出的 system prompt 包含正確的當前工作目錄絕對路徑
- 包含平台資訊（作業系統、架構，例如 Linux x86_64）
- 包含當前日期（YYYY-MM-DD）
- git 狀態反映目前分支與是否有未提交變更
