**Task ID:** D-445
**PR:** #1194 https://github.com/wusung/oh-my-moda/pull/1194
**分支：** D-445-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-445-swe-20262796
**Head：** aeadd16527e2d6528f51d0bec910416cf9692cd6
**標題：** plugin install 拒絕最後一段為 .. 的來源
**開立：** task_pr.py 2027-01-01 07:11:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-445：`plugin install` 的來源路徑最後一段為 `..`（`..`、`a/..`、`../..`、`../`）時在入口拒絕：結束碼 1、`PLG_INSTALL_NAME`，不 clone、不下載、不搬檔、不寫 registry（PM 裁決方案 A）。`.`、`./x`、`../x` 維持現行。

lead 審查通過。測試（`aeadd16527`）：

- `d445_`：2 項通過（run 53052784187）
- `sa063_`：7 項通過（run 53053133046）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
