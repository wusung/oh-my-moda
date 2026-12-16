**Task ID:** SA-201
**PR:** #111 https://github.com/wusung/oh-my-moda/pull/111
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Head：** b7bd39aa342b4f35d411c757d4517bcb9b1db1b4
**標題：** 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊）
**開立：** task_pr.py 2026-12-15 11:39:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-201
**分支:** SA-201-swe-20261286（base main）
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261404.md

本次修正與原因：
- PR #111 與 main 衝突（head 與 main 非祖先關係），verify-fail 退回原因：衝突；舊 head 的 review agent／CI 缺陷已於既往 commit 修正。本輪在 worktree 執行 `git merge main`（不 rebase／force），解 `oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs` 衝突：合併 main 的 `welcome_box`/`prompt_and_footer`/`line_input::next_stdin_line` 重構，保留 REQ-201 貼上啟示法（bracketed paste before／折疊佔位符／after 合併為單一輸入單元，FR-201-02／AC-201-03；非 bracketed 終端 ≥2 換行資料塊合併為一次提交，AC-201-05）與 `handle_model_command` `*current_model = ...` 修正（E0382）。
- 本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全綠（0 failed）；CI 仍為最終判定。
- 同一 commit 附 `docs/notes/swe/SA-201.md` 2026-12-15 swe-20261404 筆記（結果／根因／教訓，見檔尾）。

`git log --oneline 85729a87..HEAD`：
b7bd39aa SA-201: 合併 main 解 PR #111 與 main 衝突，重推供 review（REQ-201 paste collapsing）
96de112d SA-201: 修正 CI 建構失敗（paste collapsing REQ-201）
20b61d43 SA-201: 合併 main 解合入衝突並補 2026-12-14 swe-20261324 筆記
1ae97a6d Merge branch 'main' into SA-201-swe-20261286
e8ab2730 SA-201: 修正 paste_session 移動後再使用導致 cargo build 失敗
0edb5101 SA-201: 修正 PR #97 退回項目並合併 main 解合入衝突
3c8a54ed SA-201: 補 pty 整合測試並重推 PR #97（AC-201-10）
5fc57537 Merge branch 'main' into SA-201-swe-20261286
e8214941 SA-201: 修正 paste 模組編譯錯誤與模組化 lint 違規
727b695a SA-201: 修正貼上輸入被拆分為多次提交
84f4e5de Merge branch 'main' into SA-201-swe-20261286
936a5a06 SA-201: 合併 main 解 PR #97 衝突（--paste-cache-dir 與 main 端 --max-turns 並存），重推同一張 PR
1cda0506 SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊＋paste cache＋零寬字元移除）

驗收條件（REQ-201，見 handoff/SA-201-merge-platform.md）：
- AC-201-01：pty 驅動 bracketed paste 餵入 10 行 → 輸入框顯示 `[Pasted text #1 +10 lines]`，模型收到的 prompt 含完整 10 行原文且不含 `[Pasted text`
- AC-201-02：貼上 1 行 100 字元 → 不折疊，原樣進入輸入框
- AC-201-03：貼上後於佔位符後輸入其他文字並提交 → 模型收到「完整貼上內容＋該文字」
- AC-201-04：刪除佔位符 → 佔位符整段消失，提交內容不含該段
- AC-201-05：無 bracketed paste 終端貼上 5 行 → 僅提交一次，內含全部 5 行
- AC-201-06：手動刪除 paste-cache 對應檔案後回取該歷史提交 → 一般 prompt 移除佔位符並通知
- AC-201-07：貼上含 U+200B → 提交內容不含 U+200B
- AC-201-08：paste cache 檔案權限 0600；session transcript 不出現貼上全文（僅佔位符）
- AC-201-09：`--print` 與非 TTY 路徑行為與現版一致
- AC-201-10：`cargo test --workspace` 全綠，新增 pty 整合測試覆蓋 AC-201-01/05/06（本機已驗證；CI 最終判定）

重推同一張 PR #111，供 review 重審新 head；本輪不合併、不移除 worktree。
