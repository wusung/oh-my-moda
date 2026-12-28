**Task ID:** SA-348
**PR:** #937 https://github.com/wusung/oh-my-moda/pull/937
**分支：** SA-348-swe-20262564
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-348-swe-20262564
**Head：** 2e926f6537bdb9f723630c1f37490e689e233787
**標題：** SA-348 第 1 段：plugin validate 檢查外掛 hook（REQ-311 批次 3）
**開立：** task_pr.py 2026-12-29 04:24:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**第 1 段，SA-348 尚未完成。** 本 PR 只含 REQ-311 批次 3（`plugin validate` 檢查外掛 hook）。批次 1（執行 hook）與批次 4（腳本遺失例外）未做，SA-348 不得因此標完成。

- **Task ID：** SA-348
- **分支：** `SA-348-swe-20262564`
- **Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-348-swe-20262564`
- **交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-348-swe-20262564.md`
- **規格：** REQ-311 FR-311-24、FR-311-26、AC-311-03、AC-311-20，以及「來源與合併」「失敗」兩張表

## 本次修正（swe-20262567，重推）

**前次 review FAIL 的理由不成立**（依 lead 裁決，`handoff/SA-348-verify-fail.md`）：

- 退回指稱 `plugin/hooks/check/tests.rs:50-53` 與 `tests/it/sa348_validate_hooks.rs:124-126` 的輸入 `{"hooks": {"Stop": []}}` 不會產生 `hooks.hooks` 錯誤。
- 依據 1：兩處輸入都經 `inline()`／`manifest()` 包進清單的 `hooks` 鍵，實際清單內容是 `{"hooks":{"hooks":{"Stop":[]}}}`，事件名為 `hooks`，因此回報 `hooks.hooks 不是 Claude Code 的事件名稱`。兩處都已加註解寫出完整內容。
- 依據 2：同一 head `f972737b7` 的 CI（run 52367229071，job 161974116791）中 `wrapper_inside_inline_table_is_unknown_event` 與 `sa348_event_and_wrapper_rules` 都是 PASS。
- `check.rs` 未修改，兩處斷言的意思未修改。

**刪除的測試：** `sa348_plugin_dir_still_warns_d201`（`sa348_validate_hooks.rs`）。原因：它以 `ommd -p` 啟動、模型位址為 `http://127.0.0.1:1`，會重試到 `timeout` 結束，CI 花 60.027 秒。同一件事已由 `d201_hook_events.rs::plugin_hooks_warn_once_and_do_not_run`（`--plugin-dir`，0.126 秒）檢查，因此未補新測試。

## 本機與 QUICK 結果（GitHub 執行）

| 組 | 結果 | run |
|---|---|---|
| `oh-my-moda-cli sa348_` | QUICK PASS，11（原 12，刪 1） | https://github.com/wusung/oh-my-moda/actions/runs/52377855931 |
| `oh-my-moda-agent --lib hooks::check` | QUICK PASS，22 | https://github.com/wusung/oh-my-moda/actions/runs/52378208051 |

全套測試由 CI 跑。

## 改動

- `oh-my-moda-agent/src/plugin/hooks/check.rs`（新）：hook 檢查，`check_dir`、`check_manifest`、`has_hook_file`。訊息不含 command、url、args、headers。
- `oh-my-moda-config`：開放 `hook_events` 的 `is_known`、`is_supported`、`similar`、`display_name`；`hook_types` 的 `is_known`、`is_supported`；`hook_on_failure::hook_errors` 由 `drop_invalid` 與檢查模組共用（`drop_invalid` 行為與訊息不變）。
- `oh-my-moda-cli/src/commands/plugin/validate/hooks.rs`（新）並接到 `validate.rs`：只有 hook 的外掛可通過；有 `hooks/hooks.json` 時不因沒有技能而報錯。
- 測試：`plugin/hooks/check/tests.rs`（單元）；`tests/it/sa348_validate_hooks.rs`（`sa348_` 端對端測試，已登記於 `main.rs`）。
- 文件：`docs/usage.md`（plugin validate 的 hook 項目，標明目前只檢查、不執行）；`docs/notes/swe/SA-348.md`（共用模組入口、批次 1 的沿用方式、2026-12-29 筆記）。

## Commit

`git log --oneline main..HEAD`：

```
2e926f653 SA-348: 刪除 d201 端對端測試（CI 60 秒）；標註清單輸入的完整內容；補筆記
```

加上前一輪的 9 個 commit（`41feaaccc`…`a1953f1c8`）與 `f972737b7` merge。

## 驗收條件

見上方規格（REQ-311 FR-311-24、FR-311-26、AC-311-03、AC-311-20）。第 1 段只驗證 hook 檢查，不驗證執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #937 0cb9e1180f5b9601a50123b9ac420cf189130ae4（pr_merge.py）
