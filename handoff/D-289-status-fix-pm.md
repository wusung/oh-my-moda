**Task ID:** D-289（更正 backlog 狀態欄與 19e0 說明）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** 判定 commit `cf040ce0d` 有兩處與結論不符，判定本身不用重做。

## 問題
1. **狀態欄沒改：** D-289 一列的說明已寫「標 Deployed」，狀態欄仍是 `In Progress`，工具會繼續當成未完成。
2. **`19e0` 不是 D-308：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-289-judge-pm.md` 的 Reply 寫 19e0「已登記為 D-308 追蹤」。兩者不同：
   - `19e`：同一秒有多個會話時選錯，這才是 D-308。
   - `19e0`：沒有先前會話時，`--continue` 以結束碼 1 結束。目前沒有登記追蹤。

## 19e0 的參考資料
- REQ-010 的 FR-010-10、AC-010-05 規定：非互動模式沒有可續接的會話時，stderr 顯示 `no recent session to continue`，結束碼 1。實測行為與此相符。
- REQ-189 第 193 行寫「視為全新的會話」，字面與 REQ-010 不一致。
- lead 看法：較像 REQ-189 用語與 D-235 腳本的預期要修正，不是產品缺陷。由你裁決。

## Steps
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 的 D-289 一列，用 Edit 把狀態欄 `In Progress` 改為 `Deployed`。
2. 裁決 19e0：採用上述看法就交 sa 修訂 REQ-189；認定為缺陷就取新編號登錄。
3. 指定檔案絕對路徑 commit。
4. 在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <commit>`。

## Reply

### 執行結果（2026-12-27，pm，commit 371b20017，僅改 backlog 與 D-289-judge-pm）

1. **D-289 狀態欄**：`In Progress → Deployed`（說明已寫「標 Deployed」，這次把狀態欄對齊）。
2. **19e0 裁決**：採納 lead 看法——`19e0`（無先前會話時 `--continue` 結束碼 1）非產品缺陷，**不登記新編號**，由 sa 修訂 REQ-189（FR-010-10／AC-010-05 與 REQ-189 第 193 行字面不一致）。D-308 只追蹤 `19e`（同一秒多個會話選錯會話）。
3. **D-289-judge-pm.md**：Reply 已更正，移除了「19e0 已登記為 D-308 追蹤」的錯誤說明。
4. **Commit**：`371b20017`，指定 `docs/requirements/backlog.md` 與 `handoff/D-289-judge-pm.md`，帶 `Co-Authored-By` trailer。

**Done：** 371b20017
