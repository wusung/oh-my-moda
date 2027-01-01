**Task ID:** SA-327
**PR:** #1211 https://github.com/wusung/oh-my-moda/pull/1211
**分支：** SA-327-swe-20262907
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907
**Head：** b26bd7f2485fa22b69f55c0b2db3ac92e1f54a57
**標題：** 讀取工具移到阻塞執行緒、中斷紀錄逐一呼叫
**開立：** task_pr.py 2027-01-01 18:45:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-327
**分支:** SA-327-swe-20262907
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-swe-20262951.md
**正本:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-pr1-lead.md

**git log --oneline main..HEAD**
b26bd7f248 SA-327: 解決 PR #1211 與 main 的合併衝突（glob.rs、tests/it/main.rs）
ccad479e58 SA-327: 修正 escape_stops_a_search PTY 測試，使用 auto 權限與 stub 請求同步
04455cbf23 SA-327: 修正 long_read 測試為輸出上限存檔摘錄情境，補 escape_stops_a_search PTY 測試
0541140793 SA-327: 修正 long_read_is_still_saved 斷言（PR 1）
cfc1e25706 SA-327: 修正 fence 測試：圍外路徑確實在圍欄外（PR 1）
06f8da719e SA-327: 中斷紀錄改為逐一呼叫（PR 1 commit 2）
310c92675b SA-327: 讀取工具移到阻塞執行緒（PR 1 commit 1）

**本次修正與原因：** PR #1211 與 main 合併衝突（推進器退回，分類：實作缺陷）。於 worktree 內執行 `git merge main`（不 rebase），解決 `oh-my-moda/crates/oh-my-moda-agent/src/tool/glob.rs` 與 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 兩處衝突。glob.rs 保留 SA-327 的 blocking::run 搬移（同步讀檔移到阻塞執行緒），並併入 main 的 sort/limit 參數驗證（與 Claude Code 對齊，FR-250-05-02/03）；tests/it/main.rs 保留 `mod escape_stops_a_search;`，並併入 main 的 `// d421..//d443` 模組註釋。筆記寫入 `docs/notes/swe/SA-327.md`（同一 commit）。

**驗收條件（設計 §7）：** 四項測試皆在 GitHub runner QUICK PASS：
- fence_applies_in_the_blocking_thread：1 passed, 0 failed
- long_read_is_still_saved：1 passed, 0 failed
- interrupted_batch_keeps_finished_results：1 passed, 0 failed
- escape_stops_a_search：2 passed, 0 failed

本 PR 不啟用並行，工具執行順序與畫面不變；SA-050 第 2 批（PR #1184）尚未合入，`read_fence` 附近若衝突由後合入者解。
