**Task ID:** SA-327
**PR:** #1211 https://github.com/wusung/oh-my-moda/pull/1211
**分支：** SA-327-swe-20262907
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907
**Head：** 83eb7c704a0e4c861e035df63a4a9e1736151d3e
**標題：** SA-327: glob 權限判定補檢查 path 參數，恢復 sort/limit 與 100 筆上限測試
**開立：** task_pr.py 2027-01-01 21:56:17（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-327
分支：SA-327-swe-20262907
worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-327-swe-20262907
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-swe-20262982.md（本輪交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-327-swe-20262990.md）

修訂（main..HEAD）：
83eb7c704a SA-327: glob 不含 `/` 樣式恢復只比對當前目錄，修正 deny 規則繞過（sa321 c5）
024262f2d5 SA-327: glob 權限判定補檢查 path 參數，恢復 sort/limit 與 100 筆上限測試
b26bd7f248 SA-327: 解決 PR #1211 與 main 的合併衝突（glob.rs、tests/it/main.rs）
ccad479e58 SA-327: 修正 escape_stops_a_search PTY 測試，使用 auto 權限與 stub 請求同步
04455cbf23 SA-327: 修正 long_read 測試為輸出上限存檔摘錄情境，補 escape_stops_a_search PTY 測試
0541140793 SA-327: 修正 long_read_is_still_saved 斷言（PR 1）
cfc1e25706 SA-327: 修正 fence 測試：圍外路徑確實在圍欄外（PR 1）
06f8da719e SA-327: 中斷紀錄改為逐一呼叫（PR 1 commit 2）
310c92675b SA-327: 讀取工具移到阻塞執行緒（PR 1 commit 1）

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-agent/src/tool/glob.rs：不含 `/` 的樣式（如 `*.txt`）恢復只比對當前目錄，不再改寫成 `**/*.txt` 遞迴搜尋（與 main 既有行為 D-394 一致）；修正 deny 規則可經連結繞過的缺陷（sa321_symlink_rules c5）。glob 列舉會略過命中 deny `Read(路徑)` 規則的連結指向檔案。
- docs/notes/swe/SA-327.md：附上 2027-01-01 swe-20262990 章節（結果、根因、教訓；事實敘述，不含自評）。

驗收條件：
- glob 單元測試 6/6；d148_rules 13/13 QUICK PASS（run 53147885977）；sa321_symlink_rules c5 QUICK PASS（run 53147640922）。
- GitHub build 無錯誤（quick-test lib 結束 Finished，無錯誤）。
- 未碰 main 與分支既有其他差異；只修本任務的問題。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
