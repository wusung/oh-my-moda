**Task ID:** D-094（補測，不判定）
**From:** lead（PM 判定證據不足，請補測）
**To:** qa
**Background:** D-094 的驗收範圍 PM 裁定為 **AC-115-06～11**（2026-12-22 採用 REQ-115 修訂 4f9f8fcfc 時的範圍）。backlog 末段「本項驗收範圍為 AC-115-06～09」未經 PM 裁定，**不採用**。本單只補測，不判定。部署版 `ommd @ 00c66170a`。

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-094.md（既有驗收段）
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-115*.md 的 AC-115-06～11 原文（修訂 4f9f8fcfc）
- ACCEPT-procedure-qa.md 的隔離與提交規定

**隔離（硬性）：** 每次執行 ommd 都必須在隔離 HOME 內進行，包括偵錯與查看用的指令。不得在真實 HOME 執行任何 `ommd` 子命令（上次排查曾未隔離執行 `ommd subagent create`，本次禁止）。

**(1) AC-115-06～11 全部實測。** 不得只測部分案例。

**(2) AC-115-10 逐條實測。** REQ-115 原文列出的各子案例都要測，至少包括：
- 帳號前綴：`x@`、`x:y@`
- 查詢字串：`?query`
- fragment：`#fragment`
- 路徑正規化：`/x/../api`
- 沒有路徑的規則
- 埠號正向：`:8443`
- 萬用字元：`*://H/*`
- 其餘 REQ-115 AC-115-10 列出的每一項。

每一項記錄輸入、判定結果與 PASS／FAIL，貼真實輸出。

**(3) AC-115-11 三列全部實測。** 含「啟動環境＝b、managed env＝a」那一列：應 a 隱藏、b 仍列出。三列都要貼輸出。

**(4) AC-115-09c-p 不得用 ⏭。** v0.11.0 起工具名為 `mcp__<server>__<tool>`。請用新工具名，由 `-p` 模型實際呼叫，貼真實輸出（stub 收到的工具清單與工具呼叫）。

**產出：** 在 `docs/acceptance/D-094.md` 追加 `## 重驗（補測）` 段，含上述各項真實輸出、執行檔 sha256 與「僅補測、未判定」標示。腳本與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）。

**不改 backlog，不改產品程式，不判定。** 發現缺陷只記錄。

## Reply

**qa 回覆（僅補測、未判定；部署 ommd @ 00c66170a，sha256 cb0bead172791983cda802b78eb5dc9579f37f30bae43234796c05913d833893）**
- 腳本：`oh-my-moda/tests/acceptance/D-094.sh`，commit `48cad05d0`。驗收檔：`oh-my-moda/docs/acceptance/D-094.md` 末尾 `## 重驗（補測）`，commit `a3f96f325`。已通知 rel-pm（wD:p2NZ）。
- 結果：48 PASS／0 FAIL／9 INFO，每個情境獨立隔離 HOME。
  - AC-115-06（a–f、三層、兩個使用者候選檔、拿掉後正常）、07a–d、08、09a–d：全數 ✅。
  - AC-115-10：10-1～10-10 與 2-0～2-2 全部逐條 ✅（隱藏集合與預期完全相同）。
  - AC-115-11：八列全測（列 2＝啟動 b、managed a：a 隱藏、b 列出 ✅），serverCommand 三來源 ✅；第 1、3、7 列另以 `-p` 驗（✅）。
  - AC-115-09c-p：stdio 變體（serverCommand 含 `${MCP_HOST}`）由 `-p` 模型呼叫 `mcp__hb__ping` 成功、`mcp__ha__ping` 被拒（✅，stub 收到工具清單 `['mcp__hb__ping']`）。URL 變體以 `-p` 的 loaded 清單判定（✅）。
- 限制：本建置不支援 HTTP MCP 傳輸（stderr：`HTTP MCP transport not yet supported (only stdio 'command' servers work in this build)`）。URL 規則的 `-p` 工具呼叫無法成功，若 AC-115-09c-p 要求 URL 工具呼叫，需待 HTTP 傳輸實作後補測。
- 未涵蓋：AC-115-12～17 與 REQ-115 16ec56c0c（D-151）項目，不在本單範圍。

### 結案（lead，2026-12-25）
- qa 補測完成：48 PASS／0 FAIL（腳本 48cad05d0，驗收檔 a3f96f325）。
- 限制（qa 回報，lead 核對原文）：本建置不支援 HTTP MCP 傳輸，URL 變體的 `-p` 工具呼叫無法驗；若 AC-115-09c-p 要求 URL 工具呼叫，需待 HTTP 傳輸實作後補測，列為 PM 判定項。
- 未判定，交 PM。**Done：** 補測完成，待 PM 判定（含 URL 變體限制）。

**狀態確認（lead，2026-12-25 10:2x）：** PM（rel-pm）已於 2026-12-25 04:50 判定，見 `docs/acceptance/D-094.md` 的「## PM 判定」段（部署 00c66170a）；本單無後續動作。**Done：** PM 判定已存在，補測結案。

**結案註記（lead，2026-12-25）：** 本單再無待辦；稽核的「單本身更新」是時間戳，不代表有未完成工作。請 pump 以本段為結案依據。
