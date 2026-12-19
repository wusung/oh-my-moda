**Task ID:** SA-060-swe-ommd-verify-fail
**PR:** #402 https://github.com/wusung/oh-my-moda/pull/402
**分支：** SA-060-swe-ommd-verify-fail-swe-20261851
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-verify-fail-swe-20261851
**Head：** 146fae47fe3dda532e221b8d4bf9c6bbe5c613b1
**標題：** SA-060: ommd grep regex parse error
**開立：** task_pr.py 2026-12-19 22:43:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-060-swe-ommd-verify-fail
**分支:** SA-060-swe-ommd-verify-fail-swe-20261851
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-verify-fail-swe-20261851/oh-my-moda
**本次修正與原因:** PR #402 與 main 衝突被推進器退回（退回原因：衝突）。在 worktree 內 `git merge main` 解決衝突（不 rebase / 不 force）：main 端的 `oh-my-moda/crates/oh-my-moda-agent/src/tool/grep.rs` 本身殘留未解決的 `<<<<<<< HEAD` / `>>>>>>> main` 標記，合併後保留 `escape_literal_braces` 正則轉義（'Ultrareview {' 等轉為 literal，避免 unclosed counted repetition；合法 {n}/{n,}/{n,m} 行為不變）與 `search_file` 二進位／非 UTF-8 檔略過並存；`src/tool/grep/tests.rs` 為 add/add，合併為 escape_literal_braces 單元測試與 grep 整合測試並存。補交付筆記 `docs/notes/swe/SA-060-swe-ommd-verify-fail.md`（本輪退回原因、根因、教訓）。
**git log --oneline main..HEAD:**
146fae47f SA-060-swe-ommd-verify-fail: 合併 main 並解決 grep.rs 與 tests.rs 衝突
60a739f35 SA-060-swe-ommd-verify-fail: 修復 ommd grep 正則解析錯誤（Ultrareview counted repetition 未閉合）
**驗收條件:** `cargo check --workspace--tests` 通過；`cargo test --workspace--no-fail-fast` 通過（10 個 grep 測試綠燈；`install_command_timed_out_sets_command_failed` 為環境時序 flaky，單獨重跑通過）；ommd grep 對 'Ultrareview {' 不再回傳 'regex parse error: unclosed counted repetition'（`grep_brace_pattern_still_works` 整合測試鎖定）。
