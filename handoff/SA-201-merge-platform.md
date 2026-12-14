**Task ID:** SA-201
**PR:** #111 https://github.com/wusung/oh-my-moda/pull/111
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Head：** e8ab2730c4689a8c0572cf24609afd99ffa8fdbc
**標題：** SA-201: 修正貼上輸入被拆分為多次提交（合併 main 解合入衝突、補 swe-20261312 筆記）
**開立：** task_pr.py 2026-12-14 06:08:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-201
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286

## 本次修正與原因
- 修正 `oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs` `process_stdin_line`：`if let Some((before, buf)) = paste_session` 將非 Copy 的 `paste_session` 移動，隨後同一函數再執行 `*paste_session = None;`，Rust E0382「use of moved value」，導致 CI `cargo build --workspace` 失敗（run 49165548308 @ 0edb5101，亦擋下 49079174342 @ 727b695a）。改為 `paste_session.as_mut()` 借用，`*paste_session = None;` 於借用結束後執行，不再發生 move-after-use；`cargo build --workspace` 編譯錯誤預期排除（本機不編譯，以 GitHub Actions 判定）。
- 與 `docs/notes/swe/SA-201.md` 同一個 commit 補本輪筆記（## 2026-12-14 swe-20261317：結果／根因／教訓）。
- 其餘退回項目（與 main 衝突、review agent FR-201-02／AC-201-03／AC-201-05）已於既往 commit（0edb5101、727b695a、3c8a54ed）修正並已在分支上；依範圍規則本輪不重複實作，也不實作 verify-fail 註明屬於其他任務／阻塞的條件。

## `git log --oneline main..HEAD`
e8ab2730 SA-201: 修正 paste_session 移動後再使用導致 cargo build 失敗
0edb5101 SA-201: 修正 PR #97 退回項目並合併 main 解合入衝突
3c8a54ed SA-201: 補 pty 整合測試並重推 PR #97（AC-201-10）
5fc57537 Merge branch 'main' into SA-201-swe-20261286
e8214941 SA-201: 修正 paste 模組編譯錯誤與模組化 lint 違規
727b695a SA-201: 修正貼上輸入被拆分為多次提交
84f4e5de Merge branch 'main' into SA-201-swe-20261286
936a5a06 SA-201: 合併 main 解 PR #97 衝突（--paste-cache-dir 與 main 端 --max-turns 並存），重推同一張 PR
1cda0506 SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊＋paste cache＋零寬字元移除）

## 驗收條件
- PR #97 與 main 可合併（merge-guard 通過；HEAD 已 `git merge main` 解消合入衝突）。
- crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs 覆蓋 AC-201-01/05/06，由 GitHub Actions `cargo test --workspace` 判定全綠。
- commit 訊息含 Task ID SA-201。
- 以 task_pr.py open SA-201 重推，更新同一張 PR #97，PR 紀錄寫 handoff/SA-201-merge-platform.md。

本輪結束：不跑 cargo test、不合併、不移除 worktree、不直接執行 gh、不 prompt platform。
