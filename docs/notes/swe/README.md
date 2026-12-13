# swe 筆記

使用者 2026-12-13：「學生自己寫，在看結果的時候寫筆記」。

- **誰寫**：swe 自己。看到自己任務的結果時寫：PR 檢查沒過（`handoff/<TaskID>-verify-fail.md`，swe-fix-start.sh 派的修正單步驟 2b）、QA／驗收退回（swe-redo-start.sh 派的 Redo 單步驟 2b）。
- **寫在哪**：`docs/notes/swe/<TaskID>.md`，一個任務一個檔（並行 PR 不撞檔）；和修正放在同一個 commit，隨 task PR 合入 main。
- **格式**：每輪在檔尾加一節 `## <日期> <swe label>[ Redo]`，下面三項各 1～3 行、只寫事實：
  - **結果**：退回項目，引用退回檔原文一兩行。
  - **根因**：前一輪為什麼會錯。
  - **教訓**：下一輪或其他任務該怎麼做。
- **誰讀**：接手同一任務的 swe（修正單、Redo 單步驟 2b 先讀再寫）；lead 派新單時交接單第一步要 swe 讀該任務的筆記（lib-roles.sh lead_msg）。
