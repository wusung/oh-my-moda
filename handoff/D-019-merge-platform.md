**Task ID:** D-019
**PR:** #93 https://github.com/wusung/oh-my-moda/pull/93
**分支：** D-019-swe-20261281
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-019-swe-20261281
**Head：** 8d80e5befe0de9f5f93a83b885f04aadecccb9c0
**標題：** D-019 sa012_error_max_turns CI 修正（-p 預設無上限，測試改以 --max-turns 觸發上限）
**開立：** task_pr.py 2026-12-13 12:12:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-019 CI `sa012_error_max_turns` 修正（重推 PR #93，同一張 PR 更新後重新 review）

## 派工單
handoff/D-019-swe-20261287.md；worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-019-swe-20261281；分支 D-019-swe-20261281。

## 本次修正與原因
重驗 CI run 49062284064 新失敗 `sa012_output_format::sa012_error_max_turns`（run 49039382950 lint 已於 06e0263d 修正）。

原因：D-019 依 REQ-196 將 `-p` 預設上限 10→無上限（`--max-turns` 或 `OMMD_MAX_ITERATIONS` 才設上限；互動模式用防呆上限 1000）。原測試以 `ommd -p ... --output-format json` 不帶 `--max-turns` 執行，仍斷言第 11 回合碰上限（code 1、`subtype: "error_max_turns"`）；實際上第 11 次請求拿到模擬端文字回答，迴圈正常結束，exit 0，測試失敗。

修正（僅本任務問題）：
- `oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs`：`sa012_error_max_turns` 增加 `--max-turns 10`，依 REQ-196 OQ-3 同步更新測試。十組不同參數的 tool_use 不會觸 D-005 無進度中止；模擬端回應耗盡後，第 11 次請求觸達 `--max-turns` 上限，進 graceful wrap-up 以 `error_max_turns` 結束（code 1、is_error、subtype 與 result 契約不變）。

## `git log --oneline main..HEAD`
8d80e5be D-019: sa012_error_max_turns 改以 --max-turns 10 觸達 -p 迴圈上限（-p 預設現為無上限，REQ-196 OQ-3）
06e0263d D-019: 修正 CI lint（--max-turns 抽出 args.rs::apply_max_turns）
67e6ca07 D-019: 互動模式 Agentic loop 上限 10→1000，加入 --max-turns 旗標與 graceful wrap-up

## 驗收條件
- 程式碼已修改並 commit（訊息含 Task ID D-019）：`sa012_error_max_turns` 改以 `--max-turns 10` 觸發上限，預期 code 1、`is_error: true`、`subtype: "error_max_turns"`。
- `module_lint.py` 無違規（MODULE-LINT OK 118）；build／test 以 GitHub Actions 判定。
- 不合併、不寫測試報告／QA、不移除 worktree、不直接執行 gh。

**已合入：** PR #93 8a5eec4cabd58fd08cfa6995c4717b779b6c0cf4（pr_merge.py）
