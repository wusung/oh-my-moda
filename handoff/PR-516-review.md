**Task ID:** PR-516-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-073 的 PR #516（swe 分支 `SA-073-swe-20262015`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 696dd483714a333c09f856f3a2b8c339edc60d75
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-516/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-073 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-073-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-516/PR.diff | 62／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-516/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-516/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `696dd483714a333c09f856f3a2b8c339edc60d75`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-516-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 696dd483714a333c09f856f3a2b8c339edc60d75
**Review：** PASS

SA-073 只在 args.rs 的 `max_tokens` 加上 `allow_negative_numbers = true`，讓空白分隔的 `-5` 當成值傳進去，不再被 clap 當成未知旗標以 exit 2 擋下。值傳進去後由既有的 `max_tokens::apply_max_tokens` 檢查：`parse::<u32>` 失敗或小於 1 時印出 `Error: invalid max-tokens value` 並 exit 1，符合 REQ-015-max-tokens 的 FR-015-03 與 AC-015-02。main.rs:118 的檢查在模型與網路初始化之前，所以新測試不受 D-064 未設模型報錯的影響。這個設定只放行負「數字」，沒有用 allow_hyphen_values，`--max-tokens --print` 這類旗標不會被當成值吃掉，原有行為沒有退化。新增的整合測試涵蓋 -5（空白分隔）、=-5、0、abc、1.5、-1.5。docs/notes/swe/SA-073.md 是任務紀錄，跟本任務相關。沒有改 scripts／hooks、沒有備份檔或憑證，也沒有無關改動。AC-015-01 這輪沒動。
