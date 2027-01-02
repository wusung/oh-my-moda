**Task ID:** D-410
**PR:** #1226 https://github.com/wusung/oh-my-moda/pull/1226
**分支：** D-410-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-410-swe-20262788
**Head：** 151be3e593a9d5dd4872d74eae4a0afa099dd1ce
**標題：** 設定檔解析失敗時不再當成空檔覆寫
**開立：** task_pr.py 2027-01-02 15:59:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-410
**分支:** D-410-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-410-swe-20262788
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-410-swe-20263100.md

本次修正：PR #1226 與 main 衝突退回（退回原因：衝突）。在 worktree 內 `git merge main` 並解決衝突後重推同一張 PR。

衝突點：oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs（d408 模組宣告：HEAD 側 `// d408` placeholder，main 側 `mod d408_subagent_send;`）。解決方式：保留 main 上已實作的 `mod d408_subagent_send;`，並保留 D-410 自身的 `mod d410_no_overwrite;`。

本次 commit（git log --oneline main..HEAD）：
151be3e593 D-410: 寫 2027-01-02 swe-20263100 筆記（merge main 衝突結果、根因、教訓）
89c347671e D-410: 合併 main 並解決 tests/it/main.rs 衝突
b70f2e9bc5 Merge branch 'main' into D-410-swe-20262788
b4ca45fd33 D-410: 筆記補結束碼
971b6895fa D-410: 併入 D-375 最新版（mcp add 測試改用 local 範圍）
783c6f409a D-410: -p /output-style 寫入失敗時結束碼非零
f6d180973e D-410: 斷掉的連結新建檔案用 0600，accept-program 清單改原地寫入
aa8f92fbc8 D-410: 併入 D-375，寫入端改原地寫入，import 不拒絕符號連結
66f3f2c295 D-410: 解析失敗的設定檔不再當成空檔覆寫
5b03de0e73 D-410: 加入壞檔不得覆寫的測試（修正前應失敗）

改了哪些檔與原因：
- tests/it/main.rs：解決與 main 的 merge 衝突，納入 main 的 d408_subagent_send 測試模組；保留 D-410 自身的 d410_no_overwrite。
- docs/notes/swe/D-410.md：補 2027-01-02 swe-20263100 筆記（結果、根因、教訓）。
- 其餘變更為 `git merge main` 帶入 main 上的變更。

驗收條件：設定檔是壞 JSON、讀取失敗或頂層不是物件時，ommd 一律回報錯誤、結束碼非零、不寫入，不再當成空物件覆寫；參數錯誤（例：`/output-style nosuch`）的結束碼不變。oh-my-moda-cli d410_：QUICK PASS（7 passed；run 53269070382）。
