**Task ID:** D-403
**PR:** #1239 https://github.com/wusung/oh-my-moda/pull/1239
**分支：** D-403-swe-20263080
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-403-swe-20263080
**Head：** 4a8e9cc9fad7326ca1ae23ebb343f6963677f20b
**標題：** MCP stdio 單行輸出加上大小上限（stdout 16 MiB，stderr 每行 4 KiB）
**開立：** task_pr.py 2027-01-02 14:36:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-403
分支：D-403-swe-20263080（工作目錄 /home/ubuntu/Workspace/oh-my-moda-wt/D-403-swe-20263080/oh-my-moda）
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-403-swe-20263080
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-403-lead.md

git log --oneline main..HEAD：
4a8e9cc9fa D-403: 還原 handoff/D-403-lead.md，移除 task PR 對交接單的異動（swe-20263087）
29a5bdeff5 D-403: 鎖定 stdout 測試驗證核心安全屬性（錯誤不含伺服器內容，連線不自動重啟）
b4694d6c65 D-403: 放寬 stdout 中止錯誤斷言（接受 exited/process exited/aborted）
d5c6ee21a6 D-403: 修正 GitHub 測試失敗（stderr 尾巴截斷，改用完成 initialize 握手的 fixture）
72cf30b100 D-403: 寫回交接單 Reply 與 commit hash（3078ce58f8），等待 lead 審查
3078ce58f8 D-403: MCP stdio 單行輸出加上大小上限（stdout 16 MiB，stderr 每行 4 KiB）

改了哪些檔與原因：
- handoff/D-403-lead.md：以 `git checkout <merge-base> -- handoff/D-403-lead.md` 還原，移除之前寫入 task PR 的 Reply 與 commit hash。merge-guard 禁止 task PR 改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）；交接單保持由主 tree 維護，不併入 PR。
- docs/notes/swe/D-403.md：補寫 `## 2027-01-02 swe-20263087` 筆記（退回項目、根因、教訓，僅寫事實）。
- reader.rs、stderr_tail.rs、connection.rs、tests/it/d403_stdio_line_limit.rs、tests/fixtures/d403_stdout_long.py、tests/fixtures/d403_stderr_long.py：與原 PR #1239 相同（MCP stdio 單行輸出大小上限），不在此重複。

本次修正原因：PR #1239 merge-guard FAIL，單一原因是 task PR 改動了 handoff/D-403-lead.md；已還原後重推同一張 PR，程式碼與測試不變。

驗收條件：
- stdout 單行上限 16 MiB：超過就中止該伺服器的連線並回報原因；錯誤訊息不含伺服器送來的內容；不開設定、不自動重啟。
- stderr 每行只留前 4 KiB，其餘丟棄，繼續讀到換行，不可停止排水。
- 讀取時就限制長度，不可先整行讀進記憶體再檢查長度。
- 關閉 stdin 後子行程不結束時，收尾流程（grace 後 kill）終止它。

本機驗證：QUICK PASS（GitHub quick_test oh-my-moda-mcp d403，4 passed / 0 failed，https://github.com/wusung/oh-my-moda/actions/runs/53260786951）。

Co-Authored-By: Claude Code <noreply@anthropic.com>

**已合入：** PR #1239 e95945fb1bdce4c5d958acfc062842dc4cbb7ef7（pr_merge.py）
