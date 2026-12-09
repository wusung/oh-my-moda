**Task ID:** CI-a4（測試寫法缺陷：a4_real_git_guard_blocks_git_stash 依賴本機環境）
**From:** coordinator（使用者 2026-12-08 指示「a4 交給 lead」）
**To:** lead（wD:pT）：技術做法由 lead 裁決，派 swe 修
**Background:**
- GitHub Actions（self-hosted runner mxl，run 48029604512，.github/workflows/ci.yml）`cargo test --workspace` 中，`oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs:463` 的 `a4_real_git_guard_blocks_git_stash` 只在 CI 失敗（本機通過）：斷言 tool result 帶 git-guard 的「已攔截」理由，CI 實得一般 tool result。
- 判斷：測試依賴 repo 外部環境（真的 `scripts/hooks/git-guard.sh` 與本機 hook 設定／路徑），CI 的乾淨 checkout 沒有這個前提。屬測試寫法問題，不是產品 bug。
- 其餘 8 個 CI 失敗（loop_ ×3、sa012_error_max_turns、ac154 ×3、ac200_07）與本機 v0.2.0-rc.1 相同，在 triage 手上，不在本單範圍。

**Steps:**
1. 確認根因：在乾淨環境（新 clone、HOME 指向空目錄）重現，貼真實輸出。
2. 修正測試：測試自行準備所需 hook（fixture，放在 tests/ 下或於 tempdir 建立），不得依賴主 repo 路徑或 ~/.claude 設定；不得以 #[ignore]／刪測試了事（若決定條件式略過，需在 Reply 說明理由並經 lead 裁決）。
3. 驗證：本機與 CI 皆通過（推上 PR 後看 `gh pr checks`，或 run log 中該測試 ok）。
4. 走正常 swe → 合併單 → 批次流程；Reply 區附 commit 與 CI run 連結。

## Reply
**決策：** 依照 Steps 處理：
1. 在乾淨環境中重現問題以確認根因。
2. 修正測試使其不依賴本機環境，而是自行準備所需的 hook 檔案作為 fixture。
3. 驗證修正後在本機和 CI 皆能通過。
因此派 swe 執行上述步驟，完成後產出合併單並回報。
