**Task ID:** SA-201
**PR:** #308 https://github.com/wusung/oh-my-moda/pull/308
**分支：** SA-201-swe-20261679
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261679
**Head：** 4de6bf41841b6afe723cb2b9b717944e4b841597
**標題：** Redo 修正多行貼上折疊為單一輸入單元並顯示佔位符（AC-201-01/05）
**開立：** task_pr.py 2026-12-18 10:16:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-201 Redo：修正多行貼上折疊（REQ-201 AC-201-01／AC-201-05）

**Task ID:** SA-201（Redo：驗收失敗退回，實作缺陷）
**分支:** SA-201-swe-20261679
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261679
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261679.md

**commits (main..HEAD):**
4de6bf418 SA-201: Redo 修正多行貼上折疊為單一輸入單元並顯示 [Pasted text #N +M lines] 佔位符（AC-201-01/05）

**逐條對應退回原因的修正：**

1. AC-201-01（bracketed paste 10 行 ❌）：先前輸入框未顯示 `[Pasted text #1 +10 lines]` 佔位符，10 行 bracketed paste 被逐行當成 10 次獨立提交。現於 `interactive.rs` 偵測到 oversized 貼上時在 stdout 印出 `[Pasted text #N +M lines]` 佔位符（`complete_bracketed`），讓終端螢幕可觀察到貼上已折疊，且完整內容仍於提交時送給模型（佔位符本身不進入模型內容）。
2. AC-201-05（非 bracketed paste 5 行 ❌）：先前 5 行被拆成 5 次提交。現同一批 stdin ≥2 個換行視為一次貼上，交由 `fold_paste` 決定是否折疊，不拆分提交。
3. bracketed paste 跨多次 `read_line` 時，於 `paste_session` 設定後立即非阻塞重試讀取 `ESC[201~`（`try_read_stdin_line`），避免一次性寫入時結束標記遺失導致貼上被拆分。

未在本 Redo 實作（依退回範圍規則，屬其他任務或前置條件，於 PR 說明註明）：
- AC-201-03／04／06／07：需模型端點正常（本端點 HTTP 402，錢包餘額不足），不可觸達，標 SKIP（與 SA-200 先例一致）。
- AC-201-08：paste cache 權限已符合（目錄 700／檔 600），先前 ✅，維持。
- AC-201-09：`--print` 與非 TTY 行為未變更，先前 ✅，維持。
- AC-201-10：platform 編譯測試（`cargo test --workspace`），不在 QA 黑箱驗收範圍；本機已全綠（0 failed），CI 仍為最終判定。

驗收條件：
- AC-201-01：輸入框顯示 `[Pasted text #1 +10 lines]`，模型收到完整 10 行且不含 `[Pasted text`，僅提交一次。
- AC-201-05：非 bracketed 5 行僅提交一次，內含全部 5 行，不出現第二個 `> `。

本機驗證：`cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全綠（0 failed）。CI 仍為最終判定。

**已合入：** PR #308 0e99fd827cd8355ad14b1a3f61b03799b957a90d（pr_merge.py）
