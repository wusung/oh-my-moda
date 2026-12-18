**Task ID:** SA-074
**PR:** #327 https://github.com/wusung/oh-my-moda/pull/327
**分支：** SA-074-swe-20261711
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261711
**Head：** 56fb6b6c75f724e4e535d19bdafe4615bb45cc8c
**標題：** Redo --run 旗標進入持續互動模式（REQ-016）
**開立：** task_pr.py 2026-12-18 19:31:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074
**分支:** SA-074-swe-20261711
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20261711
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20261720.md

**main..HEAD:**
```
56fb6b6c7 SA-074: merge main，以 main 版本解決 docs/bootstrap/ommd-watch.md 衝突
d883d7084 SA-074: 僅保留 docs/notes/swe/SA-074.md 筆記，其餘夾雜檔回退 main 版本
120d25c73 SA-074: 同步 main 上非本任務 handoff 檔案版本，避免 PR diff 夾雜
098423a5b SA-074: 同步 main 上三個檔案版本，避免 PR diff 退版
920ad63c6 Merge branch 'main' into SA-074-swe-20261711
fc713446f Merge branch 'main' into SA-074-swe-20261711
869a02068 SA-074: 補寫 swe-20261716 筆記，記錄 PR #325 兩項退回原因與根因
3790293c0 Merge branch 'main' into SA-074-swe-20261711
```

**本次修正與原因：**
PR #327 review agent FAIL：退回檔 `handoff/SA-074-verify-fail.md` 原文「diff 新增／改寫 5 個與 SA-074 無關的檔案...不符合「純文件:是」且僅改 SA-074 筆記的宣稱範圍」。本次將 docs/bootstrap/ommd-watch.md 與 7 個 handoff/\* 非本任務檔回退到 main 版本，僅保留 docs/notes/swe/SA-074.md 筆記變更（新增 `## 2026-12-18 swe-20261720` 節，記錄本次退回結果、根因、教訓，引用 handoff/SA-074-verify-fail.md 原文），並以 `git merge main` 併入 main 解決分支衝突（不 rebase／force），使 PR diff 僅剩 docs/notes/swe/SA-074.md。不改任何 crates/ 程式碼。--run 旗標程式碼已於 c5fd89d77 併入主線（本分支祖先），AC-016-01／AC-016-02 需環境重建二進位後才能實測判定。

本機驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全工作區僅 d018_input_echo 的 2 個 e2e case 失敗（model endpoint 127.0.0.1 回 HTTP 400 No connected db，環境未提供 moda endpoint，與本次文件修正無關，CI 為最終判定）。

**驗收條件：**
- AC-016-01：`ommd --run --print "test"` 進入互動模式，輸入 `exit` 後回傳 `test`、exit 0（--run 已於主線實作）。
- AC-016-02：未加 `--run` 時 `ommd --print "test"` 直接執行並退出，exit 0（維持 ✅）。

**純文件：** 是

**已合入：** PR #327 b114e60067299f4dd31fd91fb512930c8cb681c5（pr_merge.py）
