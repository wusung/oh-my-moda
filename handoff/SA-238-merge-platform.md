**Task ID:** SA-238
**PR:** #119 https://github.com/wusung/oh-my-moda/pull/119
**分支：** SA-238-swe-20261318
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-238-swe-20261318
**Head：** 1470b0b8e5a708a03f5a4b2eaa23d9bc328bfcd8
**標題：** 修正 CI 兩項測試失敗（git_dirty 乾淨倉庫回傳 Some(false)）
**開立：** task_pr.py 2026-12-14 20:41:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-238
分支: SA-238-swe-20261318
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-238-swe-20261318
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-238-swe-20261340.md

`git log --oneline main..HEAD`:
1470b0b8 SA-238: 修正 CI lint（還原 module-baseline 非本任務下修）與 git_branch 參數
b3d9eade SA-238: 登錄 swe-20261335 筆記（CI lint job=lint；module_lint、check、test 本機均通過）
36857d51 SA-238: 修正 CI 兩項測試失敗（git_dirty 乾淨倉庫回傳 Some(false)）
c746d3bd SA-238: 修正環境資訊注入型別錯誤（PathBuf→Path）
5ae15d09 SA-238: 實作系統提示詞環境資訊注入 (REQ-238)

本次修正與原因：
- CI run 49247762999 `job=lint` 失敗根因：5ae15d09 把 `scripts/module-baseline.json` 的 `agent.rs::run` 基準由 191 下修到 132（本任務沒有縮短該函式）；main 之後（SA-242）在 `run` 加 2 行，PR merge commit 量得 134 > 132 → `VIOLATION fn ...agent.rs::run 134 > 基準 132`。本機以 origin/main＋本分支的 merge 結果跑 `module_lint.py --base origin/main` 重現後修正：基準檔還原為 main 版本（與 main 相同），修正後同一模擬結果為 `MODULE-LINT OK 123`。
- `git_branch` 原傳 `"--abbrev-ref HEAD"` 單一參數，`git rev-parse` 原樣回顯該字串，分支名稱錯誤（AC-04）；改為 `["rev-parse", "--abbrev-ref", "HEAD"]`，測試 `git_branch_in_temp_repo` 改為斷言具體分支名稱。
- 本機：`cargo check --workspace --tests` exit 0；`cargo test --workspace --no-fail-fast` exit 0（55 組 test result 全 ok；首次全量跑時 `d018_input_echo` 兩項 PTY 測試逾時，單獨重跑 4/4 通過、再跑全量通過，與本次改動無關）。bash_lint `BASH-LINT OK 4`、doc-refs `E2E PASS 328`、gitleaks 無發現。clippy 被 cargo-gate 擋在本機，交 CI 判定。
- 無「屬其他任務／阻塞於其他 REQ」的未實作條件。

驗收條件（REQ-238 AC-01~04）：
- `ommd --print` 送出的 system prompt 包含正確的當前工作目錄絕對路徑
- 包含平台資訊（作業系統、架構，例如 Linux x86_64）
- 包含當前日期（YYYY-MM-DD）
- git 狀態反映目前分支與是否有未提交變更

**已合入：** PR #119 a37a49d6a566dfab6072f68f20e3c80d5d4440e0（pr_merge.py）
