**Task ID:** D-182
**PR:** #690 https://github.com/wusung/oh-my-moda/pull/690
**分支：** D-182-swe-20262297
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-182-swe-20262297
**Head：** 90ceeb688e4a4ab09f75807d3a184537c5802b01
**標題：** D-182: 移除 fs 工具
**開立：** task_pr.py 2026-12-23 11:04:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
移除 ommd 專有的 `fs` 工具。它與 Read、Write、Glob 功能重複但名稱不同，只針對 `Write`、`Edit`、`Read` 設定的 hook 擋不住它。

- **Task ID：** D-182
- **分支：** D-182-swe-20262297
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-182-swe-20262297
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-182-swe-20262297.md

```
90ceeb688 Merge branch 'main' into D-182-swe-20262297
fad5f57a5 D-182: 移除 fs 工具
```

## 改動

- 刪除 `FsTool`、agent 與 cli 的所有登記，以及權限、封鎖、worktree 模組中只服務 `fs` 的分支。
- 新增 `oh-my-moda-config/src/removed_tools.rs`：`--tools`、settings `tools`、自訂代理 `tools` 寫 `fs` 時，換成 read、write、glob，每次執行警告一次。這層相容只保留一版。
- allow、deny、ask 規則寫 `fs` 時不報錯，也不換算。`KNOWN_TOOLS`、`fs(路徑)` 的改寫建議與舊會話的顯示分支因此保留。
- 更新兩份 `usage.md`。
- 測試：移除只驗 `fs` 的案例，逐項列在交接單。另讓依賴工作目錄的單元測試共用一把鎖，修正 `output_is_unchanged_without_rules` 偶發失敗。

## 驗收條件（`tests/d182_remove_fs_tool.rs`）

- A1：`-p`、互動、子代理、`--tools default` 的請求都沒有 `fs`。外掛子命令不送模型請求，以型別與登記行已刪除為準。
- A2：模型硬呼叫 `fs` 時回工具不存在，檔案不變、不洩漏內容。
- A3：bypassPermissions 下，hook 與 deny 都不能經由 `fs` 繞過。
- A4：清單寫 `fs` 會得到 Read、Write、Glob，警告一次；子代理不會多出父層沒有的工具，deny `Write` 優先。
- A5：規則寫 `fs` 時沒有錯誤與警告，也不影響其他工具。
- A6：含 `fs` 呼叫的舊會話可以 `--resume` 並繼續對話。

## 測試

- 併入 main 後，`cargo check --workspace --tests` 通過；workspace 測試 2868 passed、0 failed、4 ignored。
- 修正前同一份新測試 12 項失敗、5 項通過。
- agent 單元測試連跑 20 次，有 1 次 `device_code_flow_end_to_end` 失敗。該測試會改全行程的 `HOME`，研判是既有的測試互擾；本 PR 沒有動到它，已回報 lead。

## 已知限制

`--tools` 只加不減，且互動模式不讀 `--tools`，屬 SA-017，不在本 PR 範圍。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #690 a3c578ff89fcc32ff88b30fc98f9abadec92f7a1（pr_merge.py）
