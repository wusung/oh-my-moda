**Task ID:** SA-173
**PR:** #660 https://github.com/wusung/oh-my-moda/pull/660
**分支：** SA-173-swe-20262274
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20262274
**Head：** aa7f1ec85df4d8558605a2a4a7d6e4dcc0db5c61
**標題：** Redo 閘門警告涵蓋 prompts=auto 與 CLI 旗標，source 印絕對路徑
**開立：** task_pr.py 2026-12-23 06:13:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-173（Redo）
**分支:** SA-173-swe-20262274
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20262274
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-173-swe-20262274.md

```
aa7f1ec85 SA-173: Redo 閘門警告涵蓋 prompts=auto 與 CLI 旗標，source 印絕對路徑
```

只改警告，不改閘門判斷。

## 退回原因與修正
| 退回項目 | 修正 |
|---|---|
| 1d（FR-173-09）：`source` 為相對路徑 | `eval_gate` 以 `std::path::absolute` 轉成絕對路徑；`/permissions` 顯示的來源同步變成絕對路徑 |
| 13b、13d（AC-173-13）：`prompts=auto`（設定檔、旗標）被擋下但沒有警告 | 警告集中到 `permission_gate::gate_warnings`，依套用閘門前的要求值產生；這種情況印 `requested=prompts:auto` |
| PM 計入：`--permission-mode auto`／`bypassPermissions` 被改為 Manual 時沒有警告 | 新增 `setup/gate_notice.rs`，在旗標套用閘門前補警告 |
| 每個閘門每次啟動至多一行 | 以行程為單位、依閘門鍵去重（互動模式會重複載入 settings）；同一閘門有多個要求被擋時，只印第一個 |

## 驗證（本機）
- `cargo check --workspace --tests` 通過；module lint OK。
- `cargo test` 分兩組跑：workspace 扣除 CLI 為 1306 passed／0 failed；CLI 為 1032 passed／1 failed。失敗的是本 PR 新測試 `prompts_auto_warns_once_from_flag_and_settings`：測試把 `prompts: auto` 寫在專案層，被 D-117 移除。改寫到使用者層後，該測試檔重跑 3 passed／0 failed；之後沒有再改實作碼，CLI 整組未重跑。
- 驗收腳本 `tests/acceptance/SA-173.sh` 的暫存副本（專案層設定改寫到使用者層），新版與本機部署版對照：11k、11l、13b、13d 舊版 FAIL、新版 PASS。相對路徑轉絕對路徑由 `tests/sa173_gate_warning.rs` 以專案層設定驗證。

## 驗收時請注意
- **repo 內的 `SA-173.sh` 在 main 上會大量 FAIL**（本次原腳本 PASS 14 條）：它把 `mode`／`prompts` 寫在專案層，main 的 D-117 會忽略這些值，連未設閘門的對照組也失敗。腳本需由 qa 改用使用者層，本 PR 未改。
- 改用使用者層後仍有 11h、11i、11j FAIL（`/plan` → ExitPlanMode 選 3），部署版同樣 FAIL，不是本 PR 造成；未查原因。10a 只在副本 FAIL（斷言寫死專案層路徑），原腳本 PASS。

## 未做（超出「只改警告」範圍，讀碼發現、未實測）
- 多個非 managed 設定檔並存時，`source` 是優先序最高的檔，不一定是實際設閘門的檔；高層設 `false` 也會蓋掉低層的 `disable`（閘門在合併後才評估）。
- `--safe-mode` 不讀任何設定，managed 層的閘門也不生效，與 FR-173-02 不符。
- `/permission-mode auto` 被擋時仍顯示切換成功：依 PM 判定由 D-161 處理。

## 驗收條件
AC-173-01、AC-173-11、AC-173-13，以及 FR-173-09（單行、絕對路徑、`-p` 與互動皆輸出、每閘門至多一行、只在 stderr）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #660 33f299926bf5eb37e5102f1d7e0a3652d938718d（pr_merge.py）
