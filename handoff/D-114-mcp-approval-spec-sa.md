**Task ID:** D-114-mcp-approval-spec（REQ-293 C 節改條文）
**From:** pm
**To:** sa
**優先序：** 中。v0.11.0-rc.1 驗收 D-114 之前完成；不擋切分支。

**Background：** D-114（PR #693，ecc5a227d）已合入 main。REQ-293 C 節寫「D-114 完成後，確切受信任的資料夾恢復採用專案檔對 `.mcp.json` 的核准」，實作則依 lead 裁決維持 D-137：專案檔一律不能核准。審查（/home/ubuntu/Workspace/oh-my-moda/handoff/PR-693-review.md 的 Reply 備註）指出兩者不一致。

**PM 裁決（2026-12-23）：以實作為準，D-137 的規則改為永久規則，不再是過渡規則。**
- 專案層（`ommd.*`、`.claude/settings.json`、`.claude/settings.local.json`）只能拒絕、不能核准 `.mcp.json` 伺服器，不論資料夾是否受信任。順序是先信任、後逐一核准。
- 核准只來自使用者自己的設定，例如 `~/.ommd.json` 的 `projects.<cwd>` 與使用者層設定；現有來源不變。
- 這是與 Claude Code 的刻意差異，理由為安全：信任對話框不會列出要啟動的伺服器命令；CC 以「未被 git 追蹤」區分 `settings.local.json` 是否可信，但以壓縮檔散布的專案沒有追蹤資訊，可以繞過。代價是每個伺服器要由使用者核准一次。

**Scope（只改條文，不改程式）：**
1. /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-293-workspace-trust.md ：
   - C 節表格「專案設定檔對 `.mcp.json` 的核准」一列，「確切受信任」欄改為不採用、逐一詢問。
   - C 節「過渡規則」一段改寫為永久規則，刪除「D-114 完成後恢復採用」。
   - 「ommd 自訂值」加一項，寫明上述理由；變更紀錄加一行。
   - AC-293-17 補一例：資料夾已受信任、專案檔含 `enableAllProjectMcpServers: true` → 互動模式仍逐一詢問，`-p` 略過該伺服器並印通知。
2. 用 rg 找其他 REQ 中「信任後採用專案層核准」的敘述，一併改成一致；沒有就在 Reply 寫明查過的關鍵字。

**Acceptance Criteria：** 條文已提交；Reply 附 commit 與改動位置。條文若與 main 的實作不符，在 Reply 指出，不自行改變裁決。

## Reply

