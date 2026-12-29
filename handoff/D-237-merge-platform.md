**Task ID:** D-237
**PR:** #1002 https://github.com/wusung/oh-my-moda/pull/1002
**分支：** D-237-swe-20262648
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-237-swe-20262648
**Head：** 3c116780cc2e371990458f154f58d86c3543ba54
**標題：** 沙箱不開放經過符號連結或無法解析的可寫路徑
**開立：** task_pr.py 2026-12-30 03:22:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（D-237，REQ-073 FR-073-21、AC-073-42、45～47）

沙箱的 `allowWrite` 與附加目錄，途中有符號連結或無法解析時不再開放寫入，其他命令照常執行，與 Claude Code 相同。

- 之前會跟隨連結，連結被換掉後可能寫進預期以外的位置。
- 之前只要有一個路徑讀不到，沙箱內的命令就全部拒絕執行。
- 每個不開放的項目每個工作階段警告一次，說明連結的位置與實際位置。
- 不開放的路徑仍登記途中的連結，D-226 的保護不變。
- 其他命令在已登記的位置放上連結時，只記錄該位置，不再對它建立掛載；後續命令照常執行，不會因重試用盡而失敗。
- 工作目錄、`$TMPDIR`、`denyRead`、`denyWrite` 與受保護設定檔照舊：無法解析時命令不執行。

## 行為變更（需列入 v0.12.0 changelog）

- 設定中經過符號連結的可寫路徑（例如 `/var/run` 下的路徑）不再可寫，請改填實際路徑。
- 沙箱啟用時，不開放的附加目錄對 Write、Edit 也不算工作目錄，寫入需要核准；讀取不變。

## 規格說明

AC-073-42 例 (a) 的連結指向專案內，與 FR-073-21、AC-073-45 矛盾。本 PR 以後兩者為準，條文由 sa 修訂。

## 測試（GitHub Actions）

- config 單元測試：`block::`、`permission`
- agent 單元測試：`sandbox::`
- cli 整合測試：`d237_`、`d226_`、`sa093_`、`sa340_`、`sa353_`、`sa317_`、`sa336_`、`d256_sandbox`、`d235_`、`d015_`、`d196_`、`d229_`

結果：在第一個 commit（`989a6dd26`）全部執行，只有 `d226_` 失敗 1 項，由第二個 commit（`3c116780c`）修正。修正後重跑 `sandbox::`、`d226_`（3 次）、`d237_`、`sa314`、`sa340_`、`sa353_`、`sa317_`、`d256_sandbox`、`d235_`，全部通過；其餘組別由本 PR 的 CI 在最後版本上執行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1002 b47398ad14cdc2cebe8c994324d6470652477476（pr_merge.py）
