**Task ID:** USAGE-D-164-D-165
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 高（第 1～3 項是安全與資料遺失提醒）
**Background:** 三線 changelog 已補上新的安全提醒與已知限制（main 5f2d071f0）。使用說明仍把 `ommd purge`、scratchpad、背景工作階段等寫成可正常使用。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md ，在下列小節開頭加上附上的文字。行號為目前 main，僅供定位。不要寫觸發方式或繞過方式。

1. 「ommd purge 子命令」（約 969）：

> **警告：不要執行 `ommd purge`。** 它會清掉 `~/.claude.json` 內 Claude Code 的其他設定（包括 MCP 伺服器）；`ommd purge <路徑>` 還會刪掉專案目錄下你自己的 `tasks/`、`transcripts/`、`file-history/`。已執行過的話，請先檢查備份 `~/.claude.json.purge.bak`，不要再執行一次，否則備份會被蓋掉。所有已出版的候選版都受影響，預計 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 修正（D-165）。
>
> 另外，`ommd purge` 不會刪除 `~/.moda/sessions/` 內的對話紀錄，提示內容仍會留在本機（SA-089）。

2. 「session scratchpad 目錄」（約 1005）；「會話暫存目錄」（約 1029）加一句指向這裡：

> **安全提醒：啟動 ommd 前，請設定環境變數 `OMMD_TMPDIR=/dev/null`。** 預設權限下，部分命令與寫檔可能不經詢問就執行，包括寫到工作目錄以外。設定後會停用會話暫存目錄，並恢復正常詢問。所有已出版的候選版都受影響，預計 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 修正（D-164）。

3. 「blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄」（約 987）；同段「防止存取工作目錄外的資源」請改成「降低存取工作目錄外資源的風險」：

> **安全提醒：這兩個設定不能完全阻擋工作目錄外的存取。** 經符號連結或 `fs` 工具仍可能讀寫外部檔案。需要隔離時請用容器或虛擬機。v0.8.0-rc.18 實測，v0.9.0、v0.10.0 尚未實測；預計 v0.11.0 修正（SA-172）。

4. 背景工作階段（約 872～880）：

> **警告：v0.8.0 候選版不要使用背景工作階段（`--bg`／`--background`）。** `ommd stop` 會顯示已停止，但行程仍在執行並繼續呼叫模型；之後執行 `ommd rm` 就無法再用 ommd 管理它，只能自行結束該行程。`logs`、`attach` 也沒有作用。v0.9.0 起可用（SA-082、SA-104）。

5. 「ommd auth 子命令」（約 661）：

> v0.8.0 候選版的 `ommd auth login` 會顯示登入成功，但之後的請求不會使用該憑證，也沒有 `/login`、`/logout`；請改用環境變數 `OMMD_API_KEY` 設定金鑰。v0.9.0 起可用（SA-221）。

6. 「ommd import 子命令」（約 615）：已知限制：還沒有 `~/.ommd` 目錄時會寫入失敗；請先執行 `mkdir -p ~/.ommd`（SA-088）。
7. `ommd plugin install` 說明（約 204）：已知限制：`ommd plugin install <名稱>@<marketplace>` 會顯示已安裝，實際沒有取得外掛；請改由本機路徑安裝（SA-083）。
8. `ommd agent-prompt` 說明（約 1058）：已知限制：指定自訂代理時，會改用預設代理執行（SA-217）。
9. 「--forward-subagent-text 旗標」（約 1110）：v0.8.0 候選版不會轉發子代理內文；v0.9.0 起可用（SA-091）。
10. 子代理模型（約 427）：已知限制：指定子代理使用其他模型時沒有作用，仍使用主會話的模型（D-166）。
11. auto mode 自訂規則：若 usage.md 有字串格式規則的說明，加註 v0.8.0 候選版會忽略且不警告，v0.9.0 起可用（SA-087）；沒有就略過並在 Reply 寫明。

**Acceptance Criteria:** `rg -n 'D-164|D-165|D-166' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 三個 ID 都有；第 1～10 項都已寫入對應小節；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。測試時不要在真實 HOME 執行 `ommd purge`。修正版驗收通過後由 rel-pm 另外通知改寫。

## Reply

第 1～11 項都已寫入對應小節（commit 11965e83c）。`rg -n 'D-164|D-165|D-166'` 輸出：

    432:- 已知限制：指定子代理使用其他模型時沒有作用，仍使用主會話的模型；Agent 工具的 `model` 參數（如 sonnet、opus）目前只做格式檢查（D-166）。
    982:> **警告：不要執行 `ommd purge`。** 它會清掉 `~/.claude.json` 內 Claude Code 的其他設定（包括 MCP 伺服器）；`ommd purge <路徑>` 還會刪掉專案目錄下你自己的 `tasks/`、`transcripts/`、`file-history/`。已執行過的話，請先檢查備份 `~/.claude.json.purge.bak`，不要再執行一次，否則備份會被蓋掉。所有已出版的候選版都受影響，預計 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 修正（D-165）。
    1024:> **安全提醒：啟動 ommd 前，請設定環境變數 `OMMD_TMPDIR=/dev/null`。** 預設權限下，部分命令與寫檔可能不經詢問就執行，包括寫到工作目錄以外。設定後會停用會話暫存目錄，並恢復正常詢問。所有已出版的候選版都受影響，預計 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.4 修正（D-164）。
    1050:> **安全提醒：目前請先停用會話暫存目錄**，做法見「session scratchpad 目錄（對應 SA-197）」的安全提醒（D-164）。

說明：
- 第 4 項：完整警告放在 SA-082 一節，SA-104 一節放一句並指向該處。
- 第 10 項：與 D-037 一節原有的「Agent 工具的 model 參數尚未套用」合併成一點。
- 第 11 項：usage.md 有字串格式規則的說明（D-044 一節），已加註；v0.8.0-rc.18 原始碼沒有 D-044 的改動，v0.9.0-rc.8 有。
- 其餘內容依派工單文字，我沒有另外實測，也沒有執行 `ommd purge`。

**Done：** 2026-12-23 03:36
