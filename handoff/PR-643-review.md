**Task ID:** PR-643-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-141 的 PR #643（swe 分支 `D-141-swe-20262253`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8cb0435bb8291fb3aa7b3a868dc47e0f34abad60
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-643/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-141 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-141-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-643/PR.diff | 703／96 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-643/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-643/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8cb0435bb8291fb3aa7b3a868dc47e0f34abad60`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-643-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8cb0435bb8291fb3aa7b3a868dc47e0f34abad60
**Review：** PASS

摘要：diff 全部讀完，對照 backlog D-141、D-142 兩列、lead 裁決 1～7 與 REQ-073。本審查只讀碼，沒有執行測試；測試結果以 CI 為準。

D-141：`sandbox::parse()` 在三個內層區段不是物件時記入 `sandbox：…`，符合 `from_obj` 的 fail-closed 前綴判斷，`strip_failed` 也會移除該層整個 `sandbox`，低層限制保留。managed 解析失敗時 `LayerKeys` 不含 `sandbox`，不會蓋掉檔案層。測試涵蓋三個區段、兩種陣列、五種設定層。

D-142：檔案層在合併前逐層正規化鍵名，managed 由 `from_obj` 正規化；同層並存以 camelCase 為準，棄用警告在正規化前產生。`--enable`／`--disable` 在讀設定前就報錯並以結束碼 1 結束，不寫檔。

單外改動：`enabled: false` 時不套用 `failIfUnavailable`，符合 FR-073-08，且有單元測試。刪除的兩個舊測試只驗證不 panic，新行為會結束行程，已由端到端測試取代。

自動檢查項目：疑似憑證為既有測試中的 AWS 文件範例金鑰（`AKIAIOSFODNN7EXAMPLE`），非本 PR 新增；crates/ 外兩檔是任務要求的筆記與使用說明。

不擋合併的已知事項：專案層的 `excludedCommands` 開始生效，可放寬使用者的 sandbox；lead 已裁決屬 SA-317，PR 說明與 docs/usage.md 都有寫明。
