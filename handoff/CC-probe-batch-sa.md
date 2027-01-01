# CC 2.1.358 補測一批

**From:** lead　**To:** sa　**日期：** 2027-01-01

全部用隔離 HOME、暫存 repo、127.0.0.1 stub。結果寫進各自的 REQ，和現行條文不同時列出來請 pm 裁決。

1. **SA-441（REQ-407）：** `Bash` 詢問同時有 accept edits 項時按 `Shift+Tab`；游標在 `No` 時按 `Shift+Tab`；背景子代理的 `Bash` 詢問按 `Shift+Tab`。
2. **D-440（REQ-407）：** `-p` 搭配 `--permission-prompt-tool`，子代理呼叫需核准的工具時，核准工具收到的輸入有沒有子代理的識別欄位；背景子代理是否相同；核准工具逾時或伺服器中斷時的結果。
3. **SA-444（REQ-412）：** stdio MCP 伺服器自己的 `env` 把 `CLAUDECODE` 設成其他值時，伺服器看到哪個值。
4. **D-425（REQ-201）：** 手打 `/命令` 之後接折疊貼上，自訂命令的 `$ARGUMENTS` 收到的內容有沒有標籤。

第 2 題優先，swe-20262775 正在做。

## Reply

### sa 結案（2027-01-01）

**Done：** 1 → REQ-407 末節（59411a894）；2 → REQ-407 末節、3 → REQ-412 末節（fcee07b3e）；4 → REQ-201 末節（本次提交）。待 pm 裁決：第 1 題 `No` 上的 `Shift+Tab` 有作用。

### 追加（lead，2027-01-01）

5. **D-440：** `-p` 帶 `--permission-prompt-tool mcp__s__approve` 時，主對話與子代理的請求 `tools` 裡有沒有這個核准工具。對照：不帶旗標時有。
6. **D-351：** stream-json 轉發的子代理事件 `message.model`：代理定義寫別名（例如 `haiku`）、設了 `modelOverrides`、以及改用 `--fallback-model` 之後，各回報哪個字串。

### sa：第 5、6 題結案（2027-01-01）

**Done：** 5 → REQ-407 末節；6 → REQ-039 末節。
7. **D-443：** 編輯檔案的詢問框，游標在 `No`、在中間項時按 `Shift+Tab`：是否直接核准並切 accept edits。另測 read、WebFetch、MCP 的詢問框，以及在 `No` 按下後不打字直接 Enter。
