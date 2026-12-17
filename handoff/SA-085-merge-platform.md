**Task ID:** SA-085
**PR:** #261 https://github.com/wusung/oh-my-moda/pull/261
**分支：** SA-085-swe-20261577
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-20261577
**Head：** 30c9549228c01f225aaabba539bbe25097c8e19f
**標題：** Redo doctor 子命令：程式碼已齊全、本機驗收 4/4，待部署後重驗
**開立：** task_pr.py 2026-12-17 10:11:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-085
分支：SA-085-swe-20261577
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-20261577
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-085-swe-20261577.md
git log --oneline main..HEAD：
30c95492 SA-085: Redo doctor 驗收 FAIL，補筆記並請求部署重驗

改了哪些檔與原因：
- docs/notes/swe/SA-085.md：補 2026-12-17 swe-20261577 Redo 節（驗收退回項目引用原文、根因、教訓；實測結果：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast doctor 單元 5/5、整合 4/4 全通過；tests/acceptance/SA-085.sh AC-065-01~04 4/4 PASS、exit 0）。
- 無 crates/ 程式碼變動。

退回原因（驗收檔 docs/acceptance/SA-085.md）與本輪處置：
- AC-065-01~04 全部 FAIL（部署 binary ommd @ 78bf1e5c 不含 `doctor` 子命令，`ommd doctor` 落入互動模式，HTTP 400，未輸出版本/提交 hash/平台/安裝路徑，未列出 Search/Auto-updates/API connectivity/Remote control/Organization policy/Subscription verification，CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 仍落入互動模式，無標題與分隔線）。
- 根因：doctor 程式碼（commands/doctor.rs、args.rs Commands::Doctor、app.rs 分派、commands/mod.rs 宣告、unit/整合測試）已於本分支與 main 齊全（SA-065 cb18350a、PR #258 c4dfc2907f26），與 REQ-065 一致，**無程式缺陷**。失敗歸部署版本滯後（78bf1e5c 先於 doctor 併入 main），屬「等部署後補驗」，不在本任務程式碼修正範圍，故不額外改程式碼；退回檔未標註屬其他任務的條件，亦無此類條件。

本機驗收（target/debug/ommd，tests/acceptance/SA-085.sh）：AC-065-01~04 4/4 PASS，ACCEPTANCE_EXIT=0；輸出含 `ommd doctor` 標題、`===========`、Version/Commit/Platform/Install path/Install method/Settings、Search/Auto-updates/API connectivity/Remote control/Organization policy/Subscription verification；env=1 顯示 `Auto-updates: disabled`，API connectivity 標記 skipped。

**純文件：** 是

請 platform 合併後排程部署，qa 重驗，PM 判定。

**已合入：** PR #261 d68246ec9dfb741076b6458dcfc2a9bb0238fc99（pr_merge.py）
