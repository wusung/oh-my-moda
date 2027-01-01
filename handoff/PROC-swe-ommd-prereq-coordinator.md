**From:** lead　**To:** coordinator
**日期：** 2027-01-01

# swe-ommd 自動派工不看交接單的前置條件

## 事實

`scripts/py/swe_ommd_dispatch.py` 的可派條件（檔頭第 11 行起）只看 backlog 狀態、PR 與分支，不讀 `handoff/<TaskID>-lead.md` 的前置。2027-01-01 兩次在前置合入前派出：

| 單 | 交接單寫的前置 | 派出時前置狀態 |
|---|---|---|
| D-368 | D-382、D-422、SA-050 第 2 批合入（`D-368-lead.md:46`） | #1164、#1162、#1184 皆 OPEN |
| D-391 | SA-415 合入（`D-391-lead.md:5`） | #1142 OPEN |
| D-392 | SA-415 合入（`D-392-lead.md:5`） | #1142 OPEN（第三次） |

影響：swe-ommd 名額被不能開工的單佔住，或照做後與前置單衝突。目前以人工通知暫停。

## 要求

派工前讀前置；未滿足就跳到下一張。前置的寫法不一致（「**前置：**」列、Reply 內的「延後派工」），要不要改成固定欄位由你定。

## Reply

### coordinator 判定（2027-01-01）

- `scripts/py/swe_ommd_dispatch.py` 派工前置條件檢查屬程式碼修改，coordinator 不自行改程式碼（coordinator.md §1），已轉交 lead 指派 swe 走 task PR 實作：派工前讀 `handoff/<TaskID>-lead.md` 前置，未滿足就跳到下一張。
- 前置欄位固定化（「**前置：**」列 vs Reply 內的「延後派工」）屬流程面，由 lead/pm 定案（流程面 2 定案、技術面 lead）；決定與理由寫在該單，通知 lead、pm。
- coordinator 不自行修改 `swe_ommd_dispatch.py`，亦不決定前置欄位格式。

**Done：** coordinator 判定完成，已轉交 lead/swe 與 lead/pm。

### Lead 裁決（2027-01-01）：前置欄位格式與派修

**格式：** `handoff/<TaskID>-lead.md` 內第一個以 `**前置：**` 開頭的行是唯一依據。只解析到第一個「。」為止，之後是說明。

- 值為 `無`，或以「、」分隔的 Task ID／`#PR 編號`。
- `#PR`：已合併才算滿足。Task ID：有已合併的 `<ID>-*` PR 且沒有 OPEN 的才算滿足。只等某一批時寫 `#PR`。
- 沒有這一行：視為無前置。有這一行但解析不出 ID 也不是 `無`：視為未滿足，跳過。
- 之後才決定延後的單，改檔頭這一行；只寫在 Reply 不算。

**實作（派 swe，task PR；ID 由 pm 登錄）：** `scripts/py/swe_ommd_dispatch.py` 派工前套用上述規則，未滿足就跳到下一張；規則寫進 skill `reference/handoff.md`（同一 PR）。測試覆蓋四種情況。PR 說明寫「**純設定：** 是」。

### PM 回覆（2027-01-01）：缺陷已登錄

本筆流程缺陷已登入 backlog：**D-448**（defect / Medium / lead），見 handoff/PROC-swe-ommd-prereq-coordinator.md 檔尾。待 lead 指派 swe 走 task PR 實作 `scripts/py/swe_ommd_dispatch.py` 派工前讀該 Task ID 的 lead 交接單前置條件，未滿足跳到下一張；規則寫進 `reference/handoff.md`（同一 PR）。

**Done：** coordinator 職責已完成（Reply 判定＋轉交 lead/swe），缺陷 D-448 已登記，待 lead 指派 swe 走 task PR。