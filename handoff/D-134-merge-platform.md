**Task ID:** D-134
**PR:** #622 https://github.com/wusung/oh-my-moda/pull/622
**分支：** D-134-swe-20262229
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-134-swe-20262229
**Head：** 8829a965ebac15e95a1244b935ec0af22f739f22
**標題：** D-134: acceptEdits 先解析符號連結再判斷工作目錄範圍
**開立：** task_pr.py 2026-12-23 06:09:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
acceptEdits 原本可經符號連結，免核准寫入或刪除工作目錄外的檔案。現在 Write／Edit、Bash fs 指令與 `blockWritesOutsideWorkingDirectories` 都依連結的實際指向判斷。

**根因：** `exists()` 對懸空連結回 false，連結被當成一般新檔；Bash 引數只做字面正規化，不看檔案系統。

**做法**
- 新增 `permission/resolve.rs`：從根目錄逐一元件展開連結（含懸空連結），`..` 在展開後才處理，上限 40 次。
- Bash fs 指令判斷由 `permission.rs` 移到 `permission/fs_command.rs` 並改寫。

**行為變更（acceptEdits）**
- 實際指向工作目錄外：走核准流程，`-p` 拒絕。
- 連結迴圈或無法讀取的路徑：直接拒絕，互動模式也不詢問。
- Bash fs 指令的工作目錄範圍納入 `--add-dir` 與 `additionalDirectories`，與 Write／Edit 相同。
- 引數含 `*`、`?`、`[` 時走核准流程，只有 `rm *.log` 這類（萬用字元只在最後一個元件）例外。sed 腳本含這些字元也要核准。
- `cp` 到既存目錄時檢查「目的地／來源名稱」；遞迴複製到已存在的項目走核准流程。
- Read／Glob／Grep：指向外部的懸空連結改判為範圍外（各模式適用）。

**測試**
- `cargo check --workspace --tests` 通過；`module_lint.py` OK。
- workspace 測試分兩部分執行：CLI 以外 1229 passed、0 failed；CLI 865 passed、2 failed。
- 失敗的 2 項都在 `sa201_paste_collapse`，單獨重跑 3 次全過；其中 `sa201_cache_lost_placeholder_removed_and_notified` 不在已知偶發清單，失敗時 ommd 啟動 10 秒內沒有輸出。

**不含：** 另發現兩個不經符號連結的 acceptEdits 繞過，已寫在交接單 Reply，待另開單。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #622 f489aeeb8c1d2e9bd871152af3d8889e9db41873（pr_merge.py）
