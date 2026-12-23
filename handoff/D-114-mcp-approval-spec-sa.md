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


**Done：** 條文已提交，commit `17e57e7e9`，只改 REQ-293，沒有改程式。

**改動位置（`docs/requirements/sa/REQ-293-workspace-trust.md`）：**
- C 節表格「專案設定檔對 `.mcp.json` 的核准」：三欄都改為一律不採用，並註明確切受信任也相同。表格沒有獨立的「確切受信任」欄，所以寫在各欄內。
- C 節「過渡規則」改寫為永久規則，刪除「D-114 完成後恢復採用」，並列出仍有效的核准來源：互動時的回答（`~/.ommd.json`）、使用者層設定、`--settings`、managed 設定。
- AC-293-17：補「已受信任」的互動與 `-p` 案例，三種專案檔各一；另補使用者層設定的對照案例。
- 自訂值第 8 項（理由與代價）、變更紀錄。

**與實作核對：相符。**
- main 的 `mcpjson_choices.rs`（含 #693）對 `project`、`local` 層只讀拒絕清單，不看信任狀態。
- 以 `pmbin-main314`（SA-314 分支建置，未確認是否含 #693）實跑，隔離 HOME、本機 stub，資料夾以 `OMMD_TRUST_WORKSPACE=1` 視為受信任：

| 核准寫在 | `-p` | 互動 |
|---|---|---|
| `.claude/settings.json`、`.claude/settings.local.json`、`ommd.json` | 伺服器沒有啟動，stderr 印忽略與未載入兩行 | 逐一詢問，回答前沒有啟動 |
| 使用者層設定 | 啟動 | 不詢問，啟動 |
| `--settings` | 啟動 | 未測 |

**其他 REQ：** 沒有「信任後採用專案層核准」的敘述，不需修改。查過的關鍵字：`enableAllProjectMcpServers`、`enabledMcpjsonServers`、`disabledMcpjsonServers`、`mcp.json`、`mcpjson`、`D-137`、`D-052`、`專案層核准`、`D-114 完成前／後`。`docs/usage.md` 已與永久規則一致。

**附註（未改）：** REQ-021 AC-021-07 以 `enableAllProjectMcpServers: true` 當前提，但沒有寫明放在哪一層。驗收時須放使用者層；放專案層時，伺服器不加 `--bare` 也不會載入，測不出 `--bare` 的效果。
