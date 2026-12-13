**Task ID:** SA-201
**PR:** #111 https://github.com/wusung/oh-my-moda/pull/111
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Head：** 0edb5101c30aab8ac58c78555dabd5d3ef343522
**標題：** SA-201: 修正貼上輸入被拆分為多次提交（合併 main 解合入衝突、補 swe-20261312 筆記）
**開立：** task_pr.py 2026-12-14 05:21:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-201
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261312.md
**Head：** 0edb5101

## 本次修正與原因
- 合併 main 至任務分支（`git merge main`，不 rebase），解消 PR #97 與 main 的合入衝突（merge-guard）；main 新增僅為文件與 handoff，未碰 Rust 原始碼。
- 代碼層面的審查缺陷（FR-201-02、AC-201-03、AC-201-05）已於既往 commit（727b695a、3c8a54ed）修正並已在分支上：interactive.rs 將 bracketed paste 的 before／折疊佔位符／after 合併為單一 `inputs` 單元，一次貼上不拆分 `agent.run`；非 bracketed 模式下同一 stdin 資料塊內 ≥2 個換行經 `drain_available_stdin` 併入同一 raw，由 `fold_paste` 折疊後僅提交一次、內含全部內容；paste cache 寫入／權限錯誤改為 `eprintln!` 通知，不再 `let _ =` 靜默忽略。
- 補 AC-201-10 pty 整合測試 `crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs`，覆蓋 AC-201-01（bracketed paste 10 行→完整內容送出、僅一次提交）、AC-201-05（非 bracketed 5 行→僅提交一次、內含全部 5 行）、AC-201-06（paste-cache 遺失時移除佔位符並通知；`/` 指令情境取消提交）。
- CI `cargo build` 失敗：本機 cargo 被閘門擋 build／check／test，未能自行重現，此次重推產生新 head（0edb5101），俟 GitHub Actions 重判。

## `git log --oneline main..HEAD`
0edb5101 SA-201: 修正 PR #97 退回項目並合併 main 解合入衝突
3c8a54ed SA-201: 補 pty 整合測試並重推 PR #97（AC-201-10）
5fc57537 Merge branch 'main' into SA-201-swe-20261286
e8214941 SA-201: 修正 paste 模組編譯錯誤與模組化 lint 違規
727b695a SA-201: 修正貼上輸入被拆分為多次提交
84f4e5de Merge branch 'main' into SA-201-swe-20261286
936a5a06 SA-201: 合併 main 解 PR #97 衝突（--paste-cache-dir 與 main 端 --max-turns 並存），重推同一張 PR
1cda0506 SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊＋paste cache＋零寬字元移除）

## 驗收條件
- PR #97 與 main 可合併（merge-guard 通過）。
- crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs 覆蓋 AC-201-01/05/06，由 cargo test --workspace（GitHub Actions CI）判定全綠。
- commit 訊息含 Task ID SA-201。
- 以 task_pr.py open SA-201 重推（更新同一張 PR #97），PR 紀錄寫 handoff/SA-201-merge-platform.md。

**純文件：** 否
