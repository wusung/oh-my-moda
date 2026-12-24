**Task ID:** PR-792-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #792（分支 `pr/swe-ommd-reload-v2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** deff448384be0e549acff2d5af6ad51d5b6a418b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-792/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-792/PR.diff | 467／21 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-792/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-792/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-792/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `deff448384be0e549acff2d5af6ad51d5b6a418b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-792-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** deff448384be0e549acff2d5af6ad51d5b6a418b
**Review：** PASS

審查範圍為 PR #792 的 7 個檔案（467 增／21 刪），依序讀完 PR.diff，對照兩個 commit 宣稱的目的（667a9ef64、deff44838）。未發現實作缺陷：quiesce 進入即 blocked 時不送按鍵；工作中只送一次 Ctrl+C，閒置後才送 /exit；輸入列有草稿先 ctrl+u 清除；任務以 .swe-ommd-session 的 task= 優先，找不到交接單時不沿用他單階段；ommd_screen.py draft 呼叫的輔助函式（width、mode_line、_is_full_divider、_is_top_divider、_last_nonblank）皆已定義；測試所需的 fixture 與 lib 檔皆存在；reference（automation.md、scripts.md）已同步。無憑證、無備份檔、無衝突標記、無無關改動、未觸及防護設定。未執行測試（本單唯讀，無法執行 python 或 bash），判定依讀碼。PR 前提「ommd 的 Ctrl-C 第一次只中斷回合」在 diff 內無實測擷取；若不成立，失敗路徑是記一次失敗、連續 3 次後停用，不遺失資料。
