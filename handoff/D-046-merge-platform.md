**Task ID:** D-046
**PR:** #1061 https://github.com/wusung/oh-my-moda/pull/1061
**分支：** D-046-swe-20262724
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-046-swe-20262724
**Head：** c81bbfea318993f4ce21808fa9680596c70da6c3
**標題：** 被拒絕的 --session-id 不再標記為最近使用
**開立：** task_pr.py 2026-12-31 11:38:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-046
**分支：** D-046-swe-20262724

## 結果

`--session-id`、`--continue`、`--resume` 指定的會話若屬於別的工作目錄，會被拒絕（結束碼 2），而且不再被記成「最近使用」。以前雖然拒絕，`runs` 與 `last_used_unix` 仍會更新。

## 改動

- `oh-my-moda-cli/src/app.rs`：先唯讀載入會話、檢查 task，通過後才更新使用紀錄並寫檔。
- `oh-my-moda-agent/src/cli_session_store/tests.rs`：唯讀載入不改檔、一般載入會標記使用過。
- `oh-my-moda-cli/tests/it/d046_session_id_task_mismatch.rs`：不同 task 時檔案不變、相同 task 時累計、第一次使用時會建立會話目錄。
- 筆記：`docs/notes/swe/D-046.md`

## 上次 CI 失敗的原因

- 第一版改寫時漏掉「寫入前先建立會話目錄」，第一次使用就失敗，約 150 項測試因此不過。已在 `118461544` 補回並加測試。
- 之後 main 有一段時間編譯不過（與本任務無關），已由 PR #1063 修好，本次併入 main。

## 測試（GitHub Actions，`118461544`，oh-my-moda-cli）

`d046_` 3 項（run 52881693840）、`d124_` 16 項（52881957406）、`d235_` 28 項（52882239470）、`d243_` 19 項（52882448897）、`d251_` 13 項（52882694688）、`d311_` 6 項（52882961784）、`d316_` 10 項（52883281769）、`sa040_` 7 項（52883528293）、`sa335_` 10 項（52883823905）、`sa347_` 71 項（52884066306）全部通過。

併入 main 後，本分支的新測試補了 main 新增的 `agent_provider` 欄位（一行），重跑 oh-my-moda-agent 的 `cli_session_store` 單元測試：2 項通過（run 52890492865）。全套測試由本 PR 的 CI 執行。


再次併入 main 後（commit `c81bbfea3`）重跑：

- oh-my-moda-cli `d046_`：3 項通過（run 52894499960）
- oh-my-moda-cli `d047_`：4 項通過（run 52894778507）
- oh-my-moda-cli `d124_`：16 項通過（run 52895034881）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1061 95a4356f9a6b7b69c5d6cf643733a2a03d2e3125（pr_merge.py）
