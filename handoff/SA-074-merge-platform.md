**Task ID:** SA-074
**PR:** #519 https://github.com/wusung/oh-my-moda/pull/519
**分支：** SA-074-swe-20262019
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20262019
**Head：** 4cf791d77d59c0f10d91b31782d896e35a2f9eaa
**標題：** Redo --run 初始 prompt 送模型＋提示列 Ctrl+C 第二次結束 rc 0
**開立：** task_pr.py 2026-12-20 18:15:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-074（Redo；PR #519 CI FAIL 第二次修正輪）
**分支：** SA-074-swe-20262019
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-074-swe-20262019
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-074-swe-20262034.md
**REQ：** oh-my-moda/docs/requirements/sa/REQ-016-run.md

## 本次修正與原因（PR #519 CI FAIL run 50609815401，job=scripts-e2e）
- 失敗清單與 main 027416557 的 CI run 50609939812 **逐項相同**：scripts-e2e `test_swe_facts_multi_wt.MultiWorktree.test_bash_swe_wt`＋build-test 18 項「no model configured」（d057_print_permission_mode 4、d060_max_tokens cli 3／model 2、sa104 1、sa133 5、sa202 2、sa202_interactive 1）。
- `test_bash_swe_wt`：本機以 CI 同指令（`python3 -I -m unittest discover -s scripts/tests -p test_swe_facts_multi_wt.py`）在本分支與 `git archive main` 的 scripts 樹各跑，**皆決定性失敗**（非不穩定）。本分支對 scripts/ 只改 `module-baseline.json`，未碰 `swe_facts.py`／`lib-roles.sh`／該測試；屬 main 待修，不在本任務範圍。
- build-test 18 項：D-064 語意衝突，PM 已登錄 D-076（830cb3213）處理，尚未合入 main。
- 處置：`git merge main`（848a75597）帶入 main 最新 03372592c；不改程式碼；補 swe 筆記（4cf791d77）。**本 PR CI 轉綠依賴 main 修好上述兩項**。

## main..HEAD
```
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

## 未做（依 PM 裁決）
- `-r` 短旗標：屬 `--resume`（對標 CC），`--run` 維持 long-only。
- NFR-016-01／02：未列 AC，不在本輪範圍。
- main 紅燈兩項（`test_bash_swe_wt`、D-076）：屬其他任務，不在本分支修。

## 測試（merge main 後本機）
- `cargo check --workspace --tests`：Finished
- `cargo test --workspace --no-fail-fast`：124 組 test result ok、7 組 FAILED；`sa074_run_loop`（ac016_01、fr016_03）ok、`prompt_sigint::tests` 2 項 ok。失敗 18 項與 main CI run 50609939812 清單逐項相同。

## 驗收條件
- AC-016-01：`ommd --run --print "test"` 進互動、顯示提示符，初始 prompt 送模型並得回應，輸入 exit 後 rc 0。
- AC-016-02：無 `--run` 的 `--print` 路徑未改動。
- FR-016-03：`--run` 提示列 Ctrl+C 兩次 → rc 0。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
