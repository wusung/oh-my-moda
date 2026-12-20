**Task ID:** SA-074
**PR:** #519 https://github.com/wusung/oh-my-moda/pull/519
**分支：** SA-074-swe-20262019
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20262019
**Head：** 611f3df479f8e542b171861c636dff989a94f49d
**標題：** Redo --run 初始 prompt 送模型＋提示列 Ctrl+C 第二次結束 rc 0
**開立：** task_pr.py 2026-12-20 17:51:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074（Redo；PR #519 CI FAIL 修正輪）
**分支：** SA-074-swe-20262019
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20262019
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20262029.md
**REQ：** oh-my-moda/docs/requirements/sa/REQ-016-run.md

## 本次修正與原因（PR #519 CI FAIL run 50606760077，job=scripts-e2e）
- scripts-e2e 唯一失敗 `test_swe_facts_multi_wt.MultiWorktree.test_bash_swe_wt`：本分支未改 scripts/py、scripts/tests、lib-roles.sh；triage f2637db45（MAIN-CI-fail-ea49ffb9f98a）已裁決該測試不穩定，main 後續 run 已綠。
- 同 run build-test 的 `d057_print_permission_mode` 等「no model configured」失敗：main 既有紅燈（D-064 與平行合入測試語意衝突），由 MAIN-CI-fail-b3edeebdc874／PR #513 處理；本分支未改 `--print` 路徑。
- 處置：`git merge main`（12316ab8b）帶入 main 最新狀態；不改程式碼；補 swe 筆記（611f3df47）。

## main..HEAD
```
611f3df47 SA-074: merge main 帶入 main CI 修正；補 swe 筆記（PR #519 CI FAIL 屬 main 既有不穩定／紅燈，非本任務 diff）
12316ab8b Merge branch 'main' into SA-074-swe-20262019
cd946e05b Merge branch 'main' into SA-074-swe-20262019
393a29823 SA-074: Redo --run 初始 prompt 送模型＋提示列 Ctrl+C 第二次正常結束 rc 0
```

## 原 Redo 內容（393a29823，不變）
1. AC-016-01：`interactive.rs` `read_stdin_units` 移除 `args_run` 時只回顯不送出的分支，初始 prompt 一律送模型。
2. FR-016-03：新增 `crates/oh-my-moda-cli/src/prompt_sigint.rs`，TTY 提示列讀取期間接管 SIGINT：第一次提示 `Press Ctrl-C again to exit`，第二次 stdin 換 /dev/null 走正常結束 rc 0。

## 未做（依 PM 裁決）
- `-r` 短旗標：屬 `--resume`（對標 CC），`--run` 維持 long-only。
- NFR-016-01／02：未列 AC，不在本輪範圍。

## 測試（merge main 後本機）
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：124 組 test result ok；`sa074_run_loop` 2 項 ok、`prompt_sigint::tests` 2 項 ok。
- 失敗 18 項全為「no model configured」：d057_print_permission_mode 4、d060 max_tokens 5、sa104 bg_session 1、sa133 5、sa202 3，與 triage 單列出的 main 既有紅燈逐項相同，與本改動無關。

## 驗收條件
- AC-016-01：`ommd --run --print "test"` 進互動、顯示提示符，初始 prompt 送模型並得回應，輸入 exit 後 rc 0。
- AC-016-02：無 `--run` 的 `--print` 路徑未改動。
- FR-016-03：`--run` 提示列 Ctrl+C 兩次 → rc 0。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
