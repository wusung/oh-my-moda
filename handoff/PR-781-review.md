**Task ID:** PR-781-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-267 的 PR #781（swe 分支 `D-267-swe-20262385`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9bb93c6da8b9a01480f500fd76036184ccce2339
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-781/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-267 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-267-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-781/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-781/PR.part-01.diff | 1335／219 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-781/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-781/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9bb93c6da8b9a01480f500fd76036184ccce2339`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-781-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9bb93c6da8b9a01480f500fd76036184ccce2339
**Review：** PASS

摘要：讀完兩份 diff，對照 REQ-063 的 FR-063-06、FR-063-08、AC-063-04、AC-063-15～19 與 backlog 的 D-266、D-267 列，沒有發現須退回的缺陷。以下為讀碼結論，本審查沒有執行測試。

D-267：名稱與既有檔案的檢查都在寫入之前，判斷「已存在」不跟隨連結；兩個檔案先寫成暫存檔再更名，沒有 `--force` 時不覆寫檢查之後才出現的檔案。作者經 `repo_git::command` 讀 git 設定，沒有名稱就省略。新增的欄位檢查只有 `validate` 使用，安裝與載入路徑維持寬容。

D-266：外掛欄位共用 `printable` 跳脫，安裝紀錄保存原值；`--version` 優先於清單的版本；`update` 列出失敗的 install 命令，不還原，結束碼不變。改動的三處既有斷言都有條文或任務範圍為依據。

不擋合併、供 lead 參考：`init` 的名稱規則比 FR-063-08 嚴格，`外掛`、`.hidden`、超過 64 字元的名稱也會 exit 1。理由是 ommd 的技能名稱規則不接受這些名稱，產物會通不過 `validate`，而 FR-063-08 要求產物必須通過；usage.md 已寫明。建議 sa 把這項差異補進 FR-063-08。

不擋合併、極端情況：`--force` 時若第一個檔案更名成功、第二個更名失敗，只有 `plugin.json` 會是新內容；每個檔案本身仍完整，不會寫到一半。
