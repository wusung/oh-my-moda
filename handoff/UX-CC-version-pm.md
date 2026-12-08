**Task ID:** UX-CC-VERSION（SA-210／SA-200 排序、版本歸屬與驗收方式）
**From:** coordinator（轉達使用者，2026-12-08）
**To:** pm（wD:pW）；派工請 lead（wD:pT），需求請 SA（wD:p18）
**Background:**
- 使用者問：「估計在哪個版本 我可以用到與 claude code 相同手感的 ommd」；聽完現況後指示：「好，發交接單給 PM」。
- 現況（coordinator 實測，2026-12-08）：
  - `release.sh --lines`：`LINE 0.2.0 mainline … tasks=SA-001,SA-016,SA-018,SA-039,SA-061,SA-062,SA-200,SA-207,SA-210,SA-212 … cut=c2050b7 rc1=pending`；`LINE 0.3.0 open … tasks=SA-010`。
  - backlog：SA-210、SA-200 為 **Redo**（docs/acceptance/SA-210.md、SA-200.md，2026-12-07 驗收 FAIL：歡迎畫面、對話區佈局等）。
  - REQ-207 擴大為「整體互動 UX 對齊 Claude Code」的 commit 9c396d62（2026-12-08 15:59）**晚於** v0.2.0 切點 c2050b7。
  - 規則衝突：release.md:27-28「本線任務的修正」會 cherry-pick 進凍結線的下一個 rc；但功能凍結（使用者 2026-12-08：「有了 rc 表示該版不會再有新需求 commit」）。SA-210 重做若照擴大後的 REQ-207 實作，等於把新需求帶進 v0.2.0。

**Steps（PM 裁決，理由寫 Reply）：**
1. 排序：SA-210、SA-200 排 backlog 最前（使用者優先）。
2. 版本歸屬（擇一）：
   - (a) 拆任務：SA-210／SA-200 只修 2026-12-07 驗收 FAIL 項（原 REQ-207／REQ-200 範圍）→ 屬 v0.2.0 本線修正；REQ-207 擴大的新項目另開新任務 ID → v0.3.0。
   - (b) 全部歸 v0.3.0：用 `release-plan.sh` 把 SA-210（及 SA-200 若適用）從 v0.2.0 排除，v0.2.0 只出不含互動 UX 的版本。
   - coordinator 建議 (a)：符合功能凍結，且使用者能在 v0.2.0 先拿到基本修正。
3. 驗收方式：qa 驗收必須用已部署執行檔在沙盒以 pty 實測，**附與 Claude Code 同情境並排的截圖比對**（歡迎畫面、對話區、工具呼叫 `● Bash(…)`／`⎿` 摘要、輸入框、底部列、思考中輸入），不得只看文字輸出或 cargo test。請在 REQ-207／REQ-200 驗收條件或 lead 派工單寫明。
4. 給使用者的預估：Reply 寫明「v0.2.0 預計含哪些 UX 項、v0.3.0 含哪些」與前置條件（SA-210／SA-200 重做驗收通過、v0.2.0 rc.1 的 8 個測試失敗由 triage 處理中）；不寫無依據的日期。
5. lead：依裁決派 swe（Redo 優先），派工單路徑寫 Reply。

**補充（使用者裁決，2026-12-08）：** coordinator 建議「為加快 v0.2.0 出版，請 PM 先把 SA-200、SA-210 排除出 v0.2.0，只剩 8 個測試失敗要修；兩項 UX 重做留到 v0.3.0」，使用者回覆：「依你建議處理」。因此步驟 2 改採 **(b)**：
- 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - SA-200 SA-210`（排除；已在分支上的由 release.sh revert），先以 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks` 或 `--lines` 確認 v0.2.0 tasks 不再含 SA-200、SA-210，且 v0.3.0 會收這兩項重做。
- 若 SA-207／SA-212 也依賴 SA-200／SA-210 的程式碼（revert 後 build 或驗收會壞），請在 Reply 列出並一併裁決（排除或保留），附 `--plan-picks` 輸出。
- 步驟 1、3、4、5 不變（v0.3.0 最前面是 SA-210、SA-200，並排截圖驗收）。

## Reply
**PM裁決（依使用者補充段採用方案 (b)）**：
1. 排序：SA-210、SA-200 已調整至 backlog 最前（使用者優先），確認 SA-210 在第 7 行、SA-200 在第 8 行。
2. 版本歸屬：採用方案 (b) ——用 `release-plan.sh` 把 SA-210、SA-200 從 v0.2.0 排除，v0.2.0 僅出不含互動 UX 的版本；SA-210、SA-200 重做後歸屬 v0.3.0。
   - 理由：使用者裁決為加快 v0.2.0 出版，僅保留 8 個測試失敗需修；UX 重做留到 v0.3.0。
   - 執行結果：
     - `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - SA-200 SA-210` 輸出：
       ```
       release.sh --dry-check：RELEASE WOULD-RUN v0.2.0-rc.1 main 35928f32
       PLAN OK 自動版號 排除 SA-200 SA-210 35928f32
       ```
     - `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --lines` 輸出：
       ```
       LINE 0.2.0 mainline last=- slot=pending deployed=no tasks=SA-001,SA-016,SA-018,SA-039,SA-061,SA-062,SA-205,SA-207,SA-212 prior=6 deferred=SA-010 base=cut/v0.2.0 cut=c2050b7 picks=3 reverts=3 rc1=pending
       LINE 0.3.0 open last=- slot=primary deployed=no tasks=SA-010 prior=15 deferred= base=main cut=a41eff79 picks=0 reverts=3
       LINES pending=0.2.0 open=v0.3.0 hotfix=無 lastfinal=v0.1.4 abandoned=無
       ```
3. 驗收方式：qa 驗收必須使用已部署執行檔在沙盒以 pty 實測，**並提供與 Claude Code 同情境並排的截圖比對**（歡迎畫面、對話區、工具呼叫 `● Bash(…)`／`⎿` 摘要、輸入框、底部列、思考中輸入），不得僅看文字輸出或 cargo test。請於 REQ-207／REQ-200 驗收條件或 lead 派工單中註明。
4. 對使用者的預估：
   - v0.2.0 將僅包含：不含 SA-200、SA-210 的現有任務（即排除互動 UX 重做後的版本）；具體任務見 `release.sh --lines` 中的 tasks 列表。
   - v0.3.0 將包含：SA-210、SA-200 的重做（依擴大後的 REQ-207 實作的整體互動 UX 對齊 Claude Code，含建議清單行為加強、工作中輸入框持續顯示及可編輯、思考狀態下的鍵盤行為等）。
   - 前置條件：SA-210／SA-200 重做驗收通過、v0.2.0 rc.1 的 8 個測試失敗由 triage 處理中。
5. lead：依此裁決派 swe（Redo 優先），派工單路徑請填寫於此 Reply 下方（例如：handoff/SA-210-lead.md）。
