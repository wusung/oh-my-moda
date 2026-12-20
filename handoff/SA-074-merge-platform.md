**Task ID:** SA-074
**PR:** #519 https://github.com/wusung/oh-my-moda/pull/519
**分支：** SA-074-swe-20262019
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20262019
**Head：** 928d14ebce467fbb35fc73fb71512e08db8123cf
**標題：** Redo --run 初始 prompt 送模型＋提示列 Ctrl+C 第二次結束 rc 0
**開立：** task_pr.py 2026-12-20 18:40:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074（Redo；PR #519 CI FAIL 第三次修正輪）
**分支：** SA-074-swe-20262019
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20262019
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20262038.md
**REQ：** oh-my-moda/docs/requirements/sa/REQ-016-run.md

## 本次修正與原因（PR #519 CI FAIL run 50612143164，job=scripts-e2e）
- scripts-e2e `test_swe_facts_multi_wt.MultiWorktree.test_bash_swe_wt`：main 已由 PR #518（11f5c6b90）修正；本輪 `git merge main`（68396f1c5，main 60c6d2653）帶入，本機以 CI 同指令跑 `test_swe_facts_multi_wt` → OK。
- build-test 18 項「no model configured」（d057 4、d060 cli 3／model 2、sa104 1、sa133 5、sa202 2、sa202_interactive 1）：main 849e4a9cd 的 CI run 50613362905 build-test 同清單 FAIL；main 修正 PR #513（MAIN-CI-fail-b3edeebdc874）仍 OPEN，D-076 只 backport 到 release/v0.9.0（70759a22c 不在 main）。**本 PR build-test 轉綠依賴 PR #513 合入 main**，不在本分支修。
- 不改程式碼；補 swe 筆記（928d14ebc）。

## main..HEAD
```
928d14ebc SA-074: merge main 帶入 PR #518（scripts-e2e test_bash_swe_wt 修正）；補 swe 筆記（build-test 18 項待 main PR #513）
68396f1c5 Merge branch 'main' into SA-074-swe-20262019
4cf791d77 SA-074: merge main；補 swe 筆記（PR #519 CI FAIL run 50609815401 與 main run 50609939812 失敗清單相同，屬 main 既有紅燈）
848a75597 Merge branch 'main' into SA-074-swe-20262019
611f3df47 SA-074: merge main 帶入 main CI 修正；補 swe 筆記（PR #519 CI FAIL 屬 main 既有不穩定／紅燈，非本任務 diff）
12316ab8b Merge branch 'main' into SA-074-swe-20262019
cd946e05b Merge branch 'main' into SA-074-swe-20262019
393a29823 SA-074: Redo --run 初始 prompt 送模型＋提示列 Ctrl+C 第二次正常結束 rc 0
```

## 原 Redo 內容（393a29823，不變）
1. AC-016-01：`interactive.rs` `read_stdin_units` 移除 `args_run` 時只回顯不送出的分支，初始 prompt 一律送模型。
2. FR-016-03：新增 `crates/oh-my-moda-cli/src/prompt_sigint.rs`，TTY 提示列讀取期間接管 SIGINT：第一次提示 `Press Ctrl-C again to exit`，第二次 stdin 換 /dev/null 走正常結束 rc 0。

## 未做（依 PM 裁決／範圍規則）
- `-r` 短旗標：屬 `--resume`（對標 CC），`--run` 維持 long-only。
- NFR-016-01／02：未列 AC，不在本輪範圍。
- build-test 18 項（D-064 語意衝突）：屬 PR #513／D-076，不在本分支修。

## 測試（merge main 後本機）
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：124 組 ok、8 組 FAILED；`sa074_run_loop`（ac016_01、fr016_03）ok、`prompt_sigint::tests` 2 項 ok。其中 7 組 18 項與 main CI run 50613362905 清單相同；另 1 項 `commands::plugin::install::tests::install_command_exit_one_sets_command_failed` 為不穩定（本分支未碰 commands/plugin；單獨重跑 3 次＋整個 bin 重跑 273 passed）。
- `python3 -I -m unittest discover -s scripts/tests -p test_swe_facts_multi_wt.py`：OK

## 驗收條件
- AC-016-01：`ommd --run --print "test"` 進互動、顯示提示符，初始 prompt 送模型並得回應，輸入 exit 後 rc 0。
- AC-016-02：無 `--run` 的 `--print` 路徑未改動。
- FR-016-03：`--run` 提示列 Ctrl+C 兩次 → rc 0。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #519 ae35984771e1925d8c1cd2f3c56cf107cef258bd（pr_merge.py）
