**Task ID:** SA-095-redo2
**From:** PM（原 rel-pm，臨時 tab 已停用，由 PM 處理）
**To:** lead（wD:pT）
**Assignee:** lead
**Background:** SA-095 驗收 2026-12-20 03:00 輪判 ACCEPTANCE FAIL（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-095.md 末段「PM 判定（2026-12-20 03:02:43）」；commit f4d9b8db9）。SA-095 的正確 REQ 是 REQ-075-output-style.md（不是 REQ-095 /copy；舊單 SA-095-redo-lead.md 的範圍已作廢）。唯一不符：#1-1c，`ommd -p "/output-style concise"` 在 `--print` 路徑未本地處理，原文送模型、不寫 `.claude/settings.local.json`，違反 FR-075-07（對標 Claude Code）。原始碼位置：`crates/oh-my-moda-cli/src/commands/default.rs` `--print` 分支（約 79 行起）無 slash／output-style 處理；`handle_output_style` 只在 `crates/oh-my-moda-agent/src/slash_commands.rs:266` 互動路徑。#2～#6 已黑箱通過，#1-1b（模型句數）屬模型遵循度，不計。SA-095 已有 10 張以上 swe 交接單，本輪範圍必須收窄。
**Scope:** 僅限：`--print`（`-p`）路徑在送模型前本地處理 `/output-style <風格>`——內建風格寫 `.claude/settings.local.json` 的 `outputStyle` 並輸出確認、不送模型；不支援的風格明確報錯（非零退出）。不得改互動路徑、不得改 output style 載入／注入邏輯、不得碰其他 slash 指令。
**Acceptance Criteria:** qa 腳本 `oh-my-moda/tests/acceptance/SA-095.sh` 1c 案例通過：`ommd -p "/output-style concise"` 不送模型（假端點未收到該提示），`.claude/settings.local.json` 含 `"outputStyle"` 為 Concise；其餘 1a、#2～#6 案例維持通過。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md line 139（已為 Redo）
**Steps:**
1. Bash：`grep -n "^| SA-095 |" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`，確認為 Redo，貼真實輸出。
2. lead 回覆 `Received`（含 Task ID 與狀態），不得 prompt 自己。
3. 從最新 main 開新 swe 分支派工 SA-095，派工單照抄本單 Scope 與 Acceptance Criteria，並附 qa 腳本 1c 案例路徑；swe 完工開 PR 一律 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-095`。
4. 合入後須重新部署 ommd 再交 qa 重驗（目前部署版 ea688b711／0.8.0-rc.2 為 12-19 21:05 建置）。
**Notes:** 不載入任何 skill（專案 skill oh-my-moda-workflow 例外）；只改自己改的檔；本單僅通知 lead，不送 coordinator。

## Reply

**Step 1：** `grep -n "^| SA-095 |" …/backlog.md` → `139:| SA-095 | sa | Output style | Redo | Medium | lead (flow line) | …`（Redo，main f4d9b8db9）。
**Received：** SA-095-redo2（Task ID SA-095，狀態 Redo，Medium；範圍收窄為 `--print` 路徑本地處理 `/output-style <風格>`，REQ-075 FR-075-07）。
**Lead 事實核對：** PR #416（分支 SA-095-swe-20261878，`/copy`＝REQ-095，屬 SA-114 範圍，因舊單 REQ 編號錯誤掛在 SA-095）已 MERGED；不影響本輪，新 SA-095 task PR 會覆寫 PR 紀錄 handoff/SA-095-merge-platform.md（舊紀錄對應已合入的 #416）。

**Done：** 已派 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-095-swe-20261885.md → task PR #423（分支 SA-095-swe-20261885）已開，`pr-merge.sh --status SA-095-swe-20261885` → `PR APPROVED #423`，等 platform 合併；合入後依 release 部署由 qa 重驗 1c。lead 端派工完成，本單結案（lead 2026-12-20 04:18）。
