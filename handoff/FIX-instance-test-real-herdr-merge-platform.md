**Task ID:** FIX-instance-test-real-herdr
**PR:** #367 https://github.com/wusung/oh-my-moda/pull/367
**分支：** FIX-instance-test-real-herdr-swe-20261790
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790
**Head：** e7862ace2bcfd6d0ce430c49e430a6adc6bf5028
**標題：** FIX-instance-test-real-herdr: 測試不得呼叫真 herdr，注入 herdr 執行檔路徑
**開立：** task_pr.py 2026-12-19 11:50:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## Task ID
FIX-instance-test-real-herdr

## 分支 / worktree
- 分支：FIX-instance-test-real-herdr-swe-20261790
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/FIX-instance-test-real-herdr-swe-20261790/oh-my-moda（HEAD e7862ace2）

## 本次修正與原因
PR #367 CI FAIL（run 50433236959）與 review agent FAIL（head 9f0e365a3）均已修正並重推，同一張 PR 更新、重新 review：

1. CI NEWFAIL `ommd::commands::autocompact::tests::set_percent_writes_settings`：測試來自 main（SA-113），本分支並無 autocompact 程式碼，僅於 PR 與 main 合併後 CI 併入驗證。已將 main 併入本分支，本機以合併後樹驗證綠。
2. review agent FAIL：`herdr_cmd()` 在 `OMMD_HERDR_CMD` 未設定或為空時進入 `_ => herdr_cmd()` 無限遞迴、無終止條件，生產路徑 stack overflow，所有 instance 指令崩潰。已修正為回退 `Command::new("herdr")`（crates/oh-my-moda-cli/src/instance.rs：12）。

與 main 合併衝突已以 `git merge main` 解決（不 rebase）：`crates/oh-my-moda-cli/tests/instance.rs` 衝突取本分支版本（透過 `OMMD_HERDR_CMD` 指定假 herdr），與 instance.rs 機制一致，不採 main 端 PATH 注入版本，避免測試呼叫 PATH 上的真 herdr。

本機驗證（worktree 內 oh-my-moda/）：
- `cargo check --workspace --tests`：通過
- `cargo test -p oh-my-moda-cli --test instance`：9/9，0 failed
- `cargo test -p oh-my-moda-cli --lib instance::`：5/5（lib instance 子模組含在 57/57）
- `cargo test --workspace --no-fail-fast`：全綠，0 failed

## commits (main..HEAD)
e7862ace2 FIX-instance-test-real-herdr: 修復 instance.rs herdr_cmd 遞迴，完成 merge
9f0e365a3 FIX-instance-test-real-herdr: 補交 autocompact CI 失敗分析筆記（代碼修正已於 7ffde8a44 完成）
7ffde8a44 FIX-instance-test-real-herdr: 測試不得呼叫真 herdr，注入 herdr 執行檔路徑

## 驗收條件
- `cargo check --workspace --tests`：通過
- `cargo test -p oh-my-moda-cli instance`：頂層 9/9、lib 57/57，0 failed
- `cargo test --workspace --no-fail-fast`：本任務相關測試綠；全工作區無失敗

修正與筆記已同一個 commit（docs/notes/swe/FIX-instance-test-real-herdr.md 續寫 `## 2026-12-19 swe-20261800` 結果／根因／教訓）。不合併、不移除 worktree；推進器之後會關本 tab。

**已合入：** PR #367 408b7df52996559b8ab32753eb73411e63f05c0b（pr_merge.py）
