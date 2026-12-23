**Task ID:** PR-691-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #691（分支 `pr/unskip-sa089`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 83244a0e3195e88187f868dafcc6563286a77d71
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-691/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-691/PR.diff | 4／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-691/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-691/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-691/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `83244a0e3195e88187f868dafcc6563286a77d71`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-691-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 83244a0e3195e88187f868dafcc6563286a77d71
**Review：** PASS

摘要：diff 兩檔（4／4 行）已全部讀完，與 commit 宣稱及 REGRESS-unskip-SA089-coordinator.md 的 patch 一致，沒有無關改動。

解除略過的前提成立（讀主 tree 現況的檔案，未執行腳本）：SA-089.sh 第 10～12 行比對 getent passwd 的真實家目錄、把 HOME 指到沙盒並 unset CLAUDE_CONFIG_DIR；ommd() 每次執行前再檢查 HOME，不符即 exit 2；qa_lib.py 的 Case 每個情境使用自己的假 HOME。另外 regress-acceptance.sh 經 regress_home_guard.py 以空的假 HOME 執行，SA-089 不在 .regress-realhome 例外清單，防護沒有被繞過。

測試：cmd_skip 對未列入的 ID 回 exit 1 且不輸出，對 SA-305 回 exit 0，新斷言與實作相符。我沒有執行測試；23 項全過是 coordinator 的回報。reference 只描述略過清單的機制，沒有寫 SA-089 目前在清單中，不需同步。checks.md 的疑似憑證（測試檔第 195 行）是既有的假 HOME 測試路徑，不在本 diff，也不含憑證值。

解除後的影響：SA-089 的 2c 目前仍 FAIL（已登錄的 Redo），之後每輪回歸會多一項失敗；docs/acceptance/SA-089.md 只有 ACCEPTANCE FAIL、沒有 PASS，依 regress-acceptance.sh 第 101 行的規則應列為不擋正式版。合入時機依 coordinator 的要求，等回歸鎖釋放。
