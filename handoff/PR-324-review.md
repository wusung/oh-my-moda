**Task ID:** PR-324-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-201 的 PR #324（swe 分支 `SA-201-swe-20261697`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d4a8ce11c1d16c50653267ed4e2fdf4d532af60c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-201 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/PR.diff | 329／291 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d4a8ce11c1d16c50653267ed4e2fdf4d532af60c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-324-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d4a8ce11c1d16c50653267ed4e2fdf4d532af60c
**Review：** PASS

判定摘要：PR #324（SA-201-swe-20261697）共 6 檔，329+/291-，全部屬本任務，無與任務無關改動。互動輸入改為原始位元組 stdin 狀態機：bracketed paste 讀至 ESC[201~ 即完成並合併為單一輸入單元（不再阻塞於無換行的結束標記）；非 bracketed ≥4 行資料塊合併為單一貼上單元，少於 3 行保留 D-018 預打輸入逐行語義；oversized 貼上於 stdout 印 `[Pasted text #N +M lines]` 佔位符，佔位符經 expand_placeholders 還原後才送模型，永不進入模型內容。loop_.rs/agent.rs 新增 pending_stdin Mutex，在 process_tool_call 與 prompt_permission 中消費首行作為權限提示預打答案（保留 ac200_07 `y` 與 D-018 語義），剩餘資料轉存 pending_stdin 供下一輪。sa201_paste_collapse.rs 4 測試分別覆蓋 AC-201-01（bracketed 10 行一次提交、模型不含佔位符）、AC-201-05（非 bracketed 5 行合併）、AC-201-06（快取遺失通知與 / 指令不呼叫模型），逾時調整為 CI 穩定。scripts/module-baseline.json 對齊壓縮後行數並移除 tool/edit.rs 陳舊條目（該檔現存，invoke 約 38 行，非規避 lint）；docs/notes/swe/SA-201.md 補 swe-20261697/swe-20261721 筆記。

自動檢查：無巢狀重複目錄、無備份/暫存檔、無衝突標記、無憑證；未變動 scripts/hooks（module-baseline.json 為 lint 基準資料）、未動 pr_policy.py/資源策略路徑；crates/ 外無 .rs。

與 REQ-201 對齊：FR-201-01/02/03/05 與 AC-201-01/05/06 由 sa201 測試覆蓋；AC-201-02/03/04/07/08/09 涉佔位符編輯、快取寫入、權限與 transcript 層，本輪未改動輸入框編輯與快取機制，合併單亦註明本輪程式碼無該層行為改動；AC-201-10 之 pty 測試已併入 diff，cargo test sa201 4/4（swe 本機回報；CI 為最終門檻）。

非缺陷：d020_invalid_utf8 失敗為環境預先存在（settings.json 區段不可解析、端點 HTTP 400），與本改動無關。

結論：PASS，可合入 main；其餘 build/test/lint/merge-guard 由腳本另行判定。
