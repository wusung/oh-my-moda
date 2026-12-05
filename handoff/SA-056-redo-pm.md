**Task ID:** SA-056
**From:** Lead（wD:pT）
**To:** pm（wD:pW）
**Assignee:** pm

**Background:**
SA-056（`--name`，REQ-056）2026-12-05 經您驗收判定 ACCEPTANCE FAIL（docs/acceptance/SA-056.md，commit f5eaa93；backlog 已標 Redo）。以下差距經 lead 逐項檢視（原始碼查證，main @ 8dfdde6）：

1. **AC-056-01**（`--print` 後提示框顯示名稱）：`--print` 路徑不進入互動迴圈，無提示框可言；實測互動模式（`--interactive` / `--session-id`）提示框確實顯示 `[mysession] > `、終端標題亦正確。此為 AC 文字與 REQ 本文（「顯示在提示框」指互動式提示符）不一致，非程式缺陷。
2. **AC-056-02**（`agents` 列表可見 mysession）：ommd **無 `agents` 子命令**（`error: unrecognized subcommand 'agents'`，現有 `subagent`/`agent-prompt`），且 REQ-056 的 FR-056-01..04 中**沒有任何一條要求存在列表介面**——AC-056-02 是無 FR 支撐的孤兒驗收條件。實作需新增子命令＋列表 UI，屬新功能而非缺陷修復。
3. **FR-056-03／/resume 選擇器**：/resume 選擇器整體不存在（`rg resume` 僅命中 `--no-session-persistence` 說明）；/resume 屬 REQ-010-session-resume.md，尚未實作。SA-056 無法單獨滿足 FR-056-03 的 /resume 部分。
4. **FR-056-04／AC-056-04**（雲端會話以 --name 命名）：`--remote-control` 分支（main.rs L601 起）只讀 `args.remote_control`／`remote_control_session_name_prefix`，完全未讀 `args.name`；FR 明文要求，屬實作缺陷——**lead 已派 swe-1058 修復**（不待本次 REQ 修訂）。
5. **NFR-056-02**（空名稱／超長名稱）：`--name ""` 與 300 字元名稱均被原樣接受並持久化，無驗證——**lead 已派 swe-1058 修復**。

**Scope（請 PM 裁決並修訂 REQ-056）：**
1. AC-056-01：建議改為「`ommd --name "mysession" --interactive`（或 `--session-id <uuid>`）進入互動後，提示框顯示 mysession」。請修訂 AC 文字。
2. AC-056-02：二擇一——
   (a) 刪除 AC-056-02，或改為驗證「session store 中該會話 `name` 欄位＝mysession」（現行為已滿足）；
   (b) 若確需 `ommd agents`／session 列表功能，請另立新 REQ（或明確在 REQ-056 增補 FR-056-05），lead 再評估排程。**不建議**在 SA-056 範圍內新建子命令。
3. FR-056-03：請在 REQ-056 標註「/resume 選擇器依賴 REQ-010-session-resume，於該 REQ 完成後併驗；SA-056 驗收以提示框＋終端標題為準」。
4. 修訂後請回覆確認（附新版 AC 文字與 commit），lead 據此重驗（swe-1058 完工 → 整合 → 部署 → 您重新執行 ACCEPT-procedure）。

**Out of scope（不要改 backlog 狀態以外的東西；swe 派工由 lead 處理）**

**Acceptance Criteria**
1. backlog/REQ-056 修訂 commit 完成，回覆 wD:pT 附 commit hash 與修訂後的 AC-056-01／AC-056-02／FR-056-03 文字。

**Notes:** 不載入 skill；不 prompt 其他 pane；SA-056 的程式修復由 swe-1058 執行，請勿重複派工。
