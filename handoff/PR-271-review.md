**Task ID:** PR-271-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-180 的 PR #271（swe 分支 `SA-180-swe-20261441`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 599d52802eeebc318af0c7bdab95ea283fa6d5bc
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-271/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-180 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-271/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-271/PR.part-01.diff | 684／513 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-271/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-271/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `599d52802eeebc318af0c7bdab95ea283fa6d5bc`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-271-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 599d52802eeebc318af0c7bdab95ea283fa6d5bc
**Review：** FAIL

- SA-180｜實作缺陷｜docs/bootstrap/ommd-watch.md 新增 8 筆 SA-123-swe-ommd 監看日誌（2026-12-17 17:06–17:15），非本任務實作亦非本任務筆記（docs/notes/swe/SA-180.md），違反驗收條件「git diff main 僅含本任務允許檔＋本任務筆記，未動非本任務 handoff/ 與 docs」；允許清單為 8 個 crates/ 實作檔＋scripts/module-baseline.json＋docs/notes/swe/SA-180.md，ommd-watch.md 不在列，且與 commit 訊息「SA-123 運行日誌不進 PR diff」相違。classifier/tests.rs 刪除 classify_error 與 summarize_args_multibyte_does_not_panic 測試，loop_/tests.rs 刪除 safeguard_cryptanalysis_switches_to_alternative（AC-245-01/02），本 PR 修正的 FR-180-06 多位元組截斷缺失無回歸測試；Settings::classifier_model() 僅讀 shell 變數，未實作 settings env 區塊與 shell＞settings 優先序（FR-180-03／AC-180-03），debug_log 移除毫秒時間戳（FR-180-07 稽核紀錄時間戳來源不明）；以上兩項已於 SA-180.md 歸檔為待 lead／PM 裁決，合併前須釐清。AgenticLoop 移除 parent_tool_use_id 欄位，刪除了 REQ-071 轉發子代理事件標記的既有結構，與本任務範圍無關。

審查已全部讀完 PR.part-00.diff／PR.part-01.diff（11 檔，684＋／513－）、checks.md 與 files.txt，並對照 REQ-180-auto-mode-classifier-model.md；分類器 fail-closed 邏輯與 summarize_args 截斷修正本身無明顯誤碼，但上述缺陷使 PR 不符合「僅含本任務允許檔＋筆記」驗收。請改正：以 git checkout main -- docs/bootstrap/ommd-watch.md 還原、補回 summarize_args 多位元組截斷與 classify_error 分類的回歸測試、釐清 settings env 區塊解析與 debug 時間戳，完成後重推並重新送 review；build/test/lint 由 merge-guard 與 CI 另判。
