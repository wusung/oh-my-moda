**Task ID:** SA-395
**PR:** #1005 https://github.com/wusung/oh-my-moda/pull/1005
**分支：** SA-395-swe-20262655
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-395-swe-20262655
**Head：** 2978f5b8bf9d886737c7bab3b8b6f3c564d550c1
**標題：** 遠端控制同一條連線的訊息屬於同一段對話
**開立：** task_pr.py 2026-12-30 04:05:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-395 第 1 批，REQ-395 FR-395-01）

遠端控制（`--remote-control`）同一條連線的訊息現在屬於同一段對話。之前每則訊息都是新的對話，第二則訊息看不到第一則。

- 每條連線有自己的對話，只存在伺服器的記憶體，不寫入會話紀錄；斷線後消失。不同連線互相看不到。
- 長度預算與自動壓縮和本機互動模式相同。
- `/clear`、`/new`、`/reset` 開始新的對話。
- 一則訊息失敗之後，先前的對話仍在。

## 行為變更（需列入 v0.12.0 changelog）

- 同一條連線的後續訊息會帶上先前的對話，因此輸入 token 會隨對話增加；要重新開始請用 `/clear`。

## 不在本 PR

- 網路中斷後重連接回原對話（FR-395-02）：後續批次。
- 遠端會話提供工具，由本機使用者核准（FR-047-05～11）：後續批次。遠端仍沒有任何工具，斜線指令的允許清單不變。

## 測試（GitHub Actions）

- cli：`sa395_`（3 次）、`sa047_`、`d114_remote`、`d229_`、`remote_control`、`d316_`
- agent：`--lib history`
- 新測試檢查送給模型的請求，不看模型的回答。`sa047_` 的模型 stub 配合調整：失敗的訊息會留在對話中。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1005 ad635b992aeb9bb0ef24fd5b35b03a8acfe207c6（pr_merge.py）
