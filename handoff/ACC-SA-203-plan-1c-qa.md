# SA-203 驗收腳本：plan 模式 1b、1c 改為新行為 → qa

**Task ID:** SA-203（D-314、D-162 一併）
**From:** lead
**To:** qa
**Background:** D-314 已由 PR #962 合入 main（`b54c17085`），還沒部署。plan 模式的判定改為對標 Claude Code，`SA-203.sh` 的 1c 仍驗舊行為（`not executed: plan mode`），候選版驗收時會誤判失敗。

**需求：** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-203-plan-mode.md 的 AC-203-01-a～h、AC-203-05、FR-203-06。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`、`/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/handoff.md`，以及同目錄 `roles.md` 的 qa 一節。
2. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-203.sh`（1a～1c 在第 159～184 行），再 Read 上面需求的條文。
3. Edit 該腳本：
   - **1c（互動，使用者對每個詢問都答 y）：** `write` 不詢問、結果含 `Cannot write to` 與 `while in plan mode`，`NEW.txt` 不存在；`bash`（`touch BASH.txt`）會詢問，答 y 後執行，`BASH.txt` 存在。
   - **1b（`-p`）：** `write`、`edit` 的訊息同上，檔案不變；`bash` 沒有 allow 規則時不執行。`bash` 的訊息不一定含 `plan mode`，以檔案不存在判定。
   - **新增 1d：** `permissions.allow` 含 `Write`、`Edit`、`Bash(touch:*)`，`-p` → `write`、`edit` 仍不執行，`touch` 執行。對照組：同樣設定改為 default 模式，三者都執行。
   - **項目 5（本會話計畫檔可寫、同目錄 `other.md` 擋下）：** 核對預期與 AC-203-05 相同，不同才改。
4. 以 Bash 對目前部署版跑一次腳本，貼真實輸出。目前部署版還沒有 D-314，**1b、1c、1d 失敗是預期結果**，要確認失敗原因是舊行為，不是腳本錯誤；其他項目的結果應與修改前相同。
5. commit 只含該腳本，訊息以 `SA-203:` 開頭。
6. 在下方 Reply 貼 commit hash、步驟 4 的輸出，並註明「候選版部署後再正式驗收」。不要改 backlog 狀態。

**規則:** 使用隔離 HOME 與腳本內建的 stub，不讀取、不印出任何金鑰；不執行 cargo；不載入其他 skill。

## Reply

### lead 核對（2026-12-29）

qa 完成並 commit `1dfc1d2db`，結果只寫在畫面、沒有填 Reply，由 lead 代記：現部署版（`c57c93f27`，沒有 D-314）上 1b、1c、1d、5 失敗；`1d-ctrl` 與其他項目通過。lead 以現部署版重跑第 1、8 項，1b、1c、1d 的失敗原因都是舊行為。

lead 另修正腳本三處：1c 原本只檢查詢問次數，改為確認沒有出現 `NEW.txt` 的詢問、但有出現 bash 的詢問；第 8 項以相對路徑執行時找不到 `docs/usage.md`；註解錯字。第 8 項修正後通過。

候選版部署後再正式驗收。**Done**
