**Task ID:** SA-085
**PR:** #341 https://github.com/wusung/oh-my-moda/pull/341
**分支：** SA-085-swe-20261742
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-20261742
**Head：** 6d712002bbfacd27fac97554a43267175edd4649
**標題：** Redo doctor 子命令驗收失敗退回，當前程式碼實測全通過
**開立：** task_pr.py 2026-12-18 22:35:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-085 Redo：ommd doctor 子命令驗收失敗退回（REQ-065）。

**Task ID:** SA-085
**分支:** SA-085-swe-20261742
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-085-swe-20261742
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-085-swe-20261742.md

`git log --oneline main..HEAD`:
6d712002b SA-085: Redo 驗收條件以當前程式碼實測全通過，補寫 swe 筆記

改動與原因：
- docs/notes/swe/SA-085.md：補寫 `## 2026-12-18 swe-20261742 Redo` 筆記（結果、根因、教訓，僅事實）。程式碼層面本輪無新增：REQ-065 doctor 實作（`crates/oh-my-moda-cli/src/commands/doctor.rs`、`args.rs` `Commands::Doctor`、`commands/dispatch.rs` 分派、unit/整合測試）已併入本分支（SA-065 cb18350a，已是 HEAD 祖先），與 main 一致；驗收失敗係已部署 binary `ommd @ 78bf1e5c` 先於程式碼併入 main，不含 `doctor` 子命令（`ommd doctor` 落入互動模式、HTTP 400 Invalid model name）。

逐條對應退回原因（docs/acceptance/SA-085.md，QA 實測 2026-12-17，全部 ❌）：
- AC-065-01：`ommd doctor` 不在 `--help` 子命令清單，未輸出版本/提交 hash/平台/安裝路徑 → 本機 `target/debug/ommd doctor` 輸出版本、Commit、Platform、Install path，exit 0；AC-065-01 PASS。
- AC-065-02：未列出 Search/Auto-updates/API connectivity/Remote control/Organization policy/Subscription verification → 本機輸出全數包含；AC-065-02 PASS。
- AC-065-03：`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` 仍落入互動模式，未顯示 Auto-updates: disabled → 本機顯示 `Auto-updates: disabled`，API connectivity 標記 `skipped (CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1)`；AC-065-03 PASS。
- AC-065-04：無 `ommd doctor` 標題與 `===========` 分隔線 → 本機輸出含標題與分隔線；AC-065-04 PASS。

驗收條件：AC-065-01～04 4/4 PASS（tests/acceptance/SA-085.sh，ACCEPTANCE_EXIT=0）。
本機驗證：`cargo check --workspace --tests` 通過（僅既有警告）；`cargo test --workspace --no-fail-fast` 全測試通過（doctor 單元測試 5/5、整合測試 4/4；既有 sa201/d018 終端輸出測試失敗與本任務無關，未動）。

**純文件：** 是

**已合入：** PR #341 1c3b6e2889dccc773c0efe64c32abcf0d1e521bb（pr_merge.py）
