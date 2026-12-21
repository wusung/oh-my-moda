**Task ID:** PR-573-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 REBRAND-oh-my-jet-1 的 PR #573（swe 分支 `REBRAND-oh-my-jet-1-swe-20262146`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b66f0c7f3e790c98f1db42ea9f060e5f6e01b57f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-573/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| REBRAND-oh-my-jet-1 | /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-573/PR.diff | 20／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-573/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-573/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b66f0c7f3e790c98f1db42ea9f060e5f6e01b57f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-573-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** b66f0c7f3e790c98f1db42ea9f060e5f6e01b57f
**Review：** PASS

REBRAND-oh-my-jet-1（PR #573，唯一任務）：`--version` 印 `<版號> (oh my jet)` 並 exit 0（REQ-059 的 FR-059-01～04、AC-059-01～04 均維持：-v/-V 有效，--version 與其他選項合併時優先處理並只印一行）；`--help` 顯示 about 段「oh my jet — an AI coding assistant」（AC #4）；docs/usage.md 檔頂補 `# oh my jet 使用指南` 與產品名說明（AC #6）；執行檔 ommd、crate 名、設定檔皆不動（AC #7、#8）；docs/changelog.md 未碰。diff 僅含 docs/notes/swe/REBRAND-oh-my-jet-1.md 筆記、docs/usage.md、crates/oh-my-moda-cli/src/args.rs、src/main.rs 與 tests/version.rs 5 個檔（+20/-3），無 scripts/hooks/.claude/.github/AGENTS.md 變動、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證。無明顯正確性缺陷、無刪除既有行為、無與任務無關的改動，符合 PM 裁決 (a) 產品端驗收條件 #1～#8。判定 PASS，可合入 main。
