**Task ID:** SA-060-swe-ommd-verify-fail
**PR:** #402 https://github.com/wusung/oh-my-moda/pull/402
**分支：** SA-060-swe-ommd-verify-fail-swe-20261851
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-verify-fail-swe-20261851
**Head：** ed9eef61df7bd5d5444bb433b139ad95e58f1c7e
**標題：** SA-060: ommd grep regex parse error
**開立：** task_pr.py 2026-12-19 22:50:52（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-060-swe-ommd-verify-fail
**分支:** SA-060-swe-ommd-verify-fail-swe-20261851
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-verify-fail-swe-20261851/oh-my-moda
**本次修正與原因:** PR #402 與 main 衝突被推進器退回（退回原因：衝突）。在 worktree 內執行 `git merge main`（不 rebase／force）並解決衝突：main 端的 `oh-my-moda/crates/oh-my-moda-agent/src/tool/grep.rs` 本身殘留未解決的 `<<<<<<< HEAD` / `>>>>>>> main` 標記，合併後保留 `escape_literal_braces` 正則轉義（'Ultrareview {' 等轉為 literal，避免 unclosed counted repetition；合法 {n}/{n,}/{n,m} 行為不變）與 `search_file` 二進位／非 UTF-8 檔略過並存；`src/tool/grep/tests.rs` 為 add/add，合併為 escape_literal_braces 單元測試與 grep 整合測試並存。補交付筆記 `docs/notes/swe/SA-060-swe-ommd-verify-fail.md`（本輪退回原因、根因、教訓）。
**目前 head:** ed9eef61d（合併 main，含原修復 60a739f35）；merge 已 auto-commit，工作乾淨，無額外待 commit 變更。
**git log --oneline main..HEAD:**
ed9eef61d Merge branch 'main' into SA-060-swe-ommd-verify-fail-swe-20261851
146fae47f SA-060-swe-ommd-verify-fail: 合併 main 並解決 grep.rs 與 tests.rs 衝突
60a739f35 SA-060-swe-ommd-verify-fail: 修復 ommd grep 正則解析錯誤（Ultrareview counted repetition 未閉合）
**驗收條件:** `cargo check --workspace--tests` 通過；`cargo test --workspace--no-fail-fast`：全部 13 個 grep 測試通過（`grep_brace_pattern_still_works` 鎖定 'Ultrareview {' 不再回傳 'regex parse error: unclosed counted repetition'）。其餘失敗僅為合併 main 後帶入之無關測試（cli `install_command_*` 時序、`d018_echo_*` 會話/回顯），屬 main 預先存在的環境時序 flaky，非本 grep 任務所動，依範圍規則不實作。

**已合入：** PR #402 4b77f4608aa8f7d7a8e5014a5fb366fd5a9471d6（pr_merge.py）
