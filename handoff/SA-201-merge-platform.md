**Task ID:** SA-201
**PR:** #97 https://github.com/wusung/oh-my-moda/pull/97
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Head：** 727b695aae4f3f810c6a67816c6049333f9dcefa
**標題：** 修正貼上輸入被拆分為多次提交（SA-201 review 修正）
**開立：** task_pr.py 2026-12-13 14:56:11（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-201
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261292.md

本次修正：PR #97 review agent FAIL（實作缺陷）修正，並將任務分支同步至最新 main；重推同一張 PR，重新 review。

原因：review agent 指出（1）無 bracketed paste 的終端（或停用該模式的 pty）未實作 FR-201-02 的「≥2 個換行視為一次貼上」啟示法（OQ-3），多行貼上被逐行 read_line 並分別提交，違反 AC-201-05（應僅提交一次、含全部 5 行）；（2）bracketed paste 結束後，同一 stdin 資料塊內的 before、折疊佔位符、after 各自成為獨立 inputs 單元並分別 agent.run，一次貼上＋後續文字變成多次提交，違反 FR-201-02 與 AC-201-03；（次要）paste cache 寫入／權限操作以 let _ = 靜默忽略錯誤。

修正內容：
- oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs：新增 drain_available_stdin（僅在互動 TTY 下併入同一批立即可用的 stdin 行，不阻塞；非 TTY 不併入，REQ-012／AC-201-09 行為不變）；process_stdin_line 將 before、折疊佔位符、after 合併為單一輸入單元，一次貼上＋後續文字僅提交一次；非 bracketed 同批資料塊若含 >=2 個換行，視為一次貼上交由 fold_paste 決定是否折疊。
- oh-my-moda/crates/oh-my-moda-cli/src/paste.rs：paste cache 目錄／檔案建立與權限設定失敗改為 eprintln 通知，不再以 let _ = 靜默忽略；非 Unix 平台的 stdin 併入以 no-op 存根維持跨平台編譯。

Commits (main..HEAD):
727b695a SA-201: 修正貼上輸入被拆分為多次提交
84f4e5de Merge branch 'main' into SA-201-swe-20261286
936a5a06 SA-201: 合併 main 解 PR #97 衝突（--paste-cache-dir 與 main 端 --max-turns 並存），重推同一張 PR
1cda0506 SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊＋paste cache＋零寬字元移除）

驗收條件（REQ-201）：AC-201-01～AC-201-09 維持；AC-201-05 非 bracketed 貼上 5 行僅提交一次且內容含全部 5 行；AC-201-03 佔位符後加文字僅提交一次、模型收到「完整貼上內容＋該文字」；AC-201-10 cargo test --workspace 全綠（由 GitHub Actions 判定；本機 cargo 閘門擋本機編譯，未執行）。

與 main 衝突：已在 worktree 內執行 `git merge main` 解決（不 rebase、不 force）；args.rs 端 --paste-cache-dir 與 main 端 --max-turns 並存保留；paste.rs/interactive.rs/main.rs 與 main 端自動合併，未改行為。

不屬本任務的退回檔條件（屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗）：無。
