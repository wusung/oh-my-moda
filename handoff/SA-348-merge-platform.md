**Task ID:** SA-348
**PR:** #937 https://github.com/wusung/oh-my-moda/pull/937
**分支：** SA-348-swe-20262564
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-348-swe-20262564
**Head：** f972737b79bd4083ffd6724460226dd98db7ae68
**標題：** SA-348 第 1 段：plugin validate 檢查外掛 hook（REQ-311 批次 3）
**開立：** task_pr.py 2026-12-29 03:19:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**第 1 段，SA-348 尚未完成。** 本 PR 只含 REQ-311 批次 3（`plugin validate` 檢查外掛 hook）。批次 1（執行 hook）與批次 4（腳本遺失例外）未做，SA-348 不得因此標完成。

- **Task ID：** SA-348
- **分支：** `SA-348-swe-20262564`
- **Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-348-swe-20262564`
- **交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-348-swe-20262564.md`
- **規格：** REQ-311 FR-311-24、FR-311-26、AC-311-03、AC-311-20，以及「來源與合併」「失敗」兩張表

## 改動

- `oh-my-moda-agent/src/plugin/hooks/check.rs`（新）：hook 檢查，`check_dir`、`check_manifest`、`has_hook_file`。訊息不含 command、url、args、headers。
- `oh-my-moda-config`：開放 `hook_events` 的 `is_known`、`is_supported`、`similar`、`display_name`；`hook_types` 的 `is_known`、`is_supported`；`hook_on_failure::hook_errors` 由 `drop_invalid` 與檢查模組共用（`drop_invalid` 行為與訊息不變）。
- `oh-my-moda-cli/src/commands/plugin/validate/hooks.rs`（新）並接到 `validate.rs`：只有 hook 的外掛可通過；有 `hooks/hooks.json` 時不因沒有技能而報錯。
- 測試：`plugin/hooks/check/tests.rs`（單元）；`tests/it/sa348_validate_hooks.rs`（12 個 `sa348_` 端對端測試，已登記於 `main.rs`）。
- 文件：`docs/usage.md`（plugin validate 的 hook 項目，標明目前只檢查、不執行）；`docs/notes/swe/SA-348.md`（共用模組入口與批次 1 的沿用方式）。

## 本機與 QUICK 結果

| 組 | 結果 | run |
|---|---|---|
| `oh-my-moda-agent --lib plugin` | PASS，50 | https://github.com/wusung/oh-my-moda/actions/runs/52364220359 |
| `oh-my-moda-agent plugin` | PASS，33 | https://github.com/wusung/oh-my-moda/actions/runs/52364514138 |
| `oh-my-moda-config --lib hook` | PASS，52 | https://github.com/wusung/oh-my-moda/actions/runs/52364855687 |
| `oh-my-moda-cli sa348_` | PASS，12 | https://github.com/wusung/oh-my-moda/actions/runs/52365118560 |
| `oh-my-moda-cli d201_` | PASS，9 | https://github.com/wusung/oh-my-moda/actions/runs/52365940148 |
| `oh-my-moda-cli d263_` | FAIL，1 | https://github.com/wusung/oh-my-moda/actions/runs/52365603566 |
| `oh-my-moda-cli plugin` | FAIL，4 | https://github.com/wusung/oh-my-moda/actions/runs/52366310053 |

## 快速測試的 4 個失敗（非本 PR 程式碼）

失敗的是 4 個不同的測試：

- `d263_plugin_placeholders::validate::manifest_from_plugin_init_passes`
- `d267_plugin_validate::root_manifest_is_checked_with_a_location_warning`
- `d267_plugin_validate::root_manifest_is_ignored_when_the_standard_one_exists`
- `d267_plugin_validate::valid_values_pass_silently`

它們都斷言 ommd 的 stderr 完全為空。實際 stderr 第一行是 `ommd: warning: sandbox unavailable … 找不到 socat`。原因是 `quick-test.yml` 沒有安裝 socat，而 `ci.yml`（第 110～126 行）會安裝。本 PR 沒有碰沙箱或 stderr 輸出路徑。

以 task PR 的完整 CI（`ci.yml`）為準。若這 4 個測試在 `ci.yml` 仍失敗，就不是環境問題，需要回頭修。

## 分支狀態

已 `git merge main`（merge commit `1ceb97ffe` 之後的 main 前進部分已合入，無衝突）。PR 差異只含本單的 15 個檔案。

## Commit

`git log --oneline main..HEAD` 在 merge 前為 9 個 commit：`41feaaccc`、`ed49d9f00`、`570f712ce`、`0b62f7c09`、`7efa59f4b`、`08a8ccd5b`、`a037a83e8`、`b82d786e5`、`a1953f1c8`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
