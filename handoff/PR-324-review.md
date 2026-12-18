**Task ID:** PR-324-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-201 的 PR #324（swe 分支 `SA-201-swe-20261697`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 37e04c24e263844f30fad373b5aa3068a5a68a0d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-201 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/PR.diff | 307／202 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `37e04c24e263844f30fad373b5aa3068a5a68a0d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-324-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 37e04c24e263844f30fad373b5aa3068a5a68a0d
**Review：** PASS

SA-201（PR #324）：實作已符合 REQ-201 驗收條件。interactive.rs 以原始位元組狀態機重寫 stdin 讀取，bracketed paste 讀至 ESC[201~ 完成並合併為單一輸入單元，於 stdout 印出 `[Pasted text #N +M lines]` 佔位符；提交時透過 expand_placeholders 還原完整內容，佔位符不進模型（滿足 AC-201-01/03）。非 bracketed 資料塊以 PASTE_NONBRACKETED_MERGE_MIN=4 作為合併門檻，5 行貼上合併為單一單元，3 行（ac200_07）與 2 行（D-018）預打輸入逐行提交（滿足 AC-201-05、保護預打輸入）。agent.rs / loop_.rs 新增 pending_stdin 保留 CLI 耗盡 stdin 時的未消費資料，權限提示總是先印出再檢查 pending_stdin，正確消費預打答案（滿足 ac200_07）。未動 scripts／hooks／.claude/.github／AGENTS.md，無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證；cargo check --workspace --tests 清、cargo test 僅 d020 預先存在 env 失敗與 d018 全集 flaky（個別通過）為已知非本 PR 問題。文件 SA-201.md 註解寫「≥3 行合併」與代碼/說明的「≥4 行」有微小出入，但不影響 AC-201-05（5 行在兩門檻下皆合併），僅為文件不一致，不列為缺陷。
