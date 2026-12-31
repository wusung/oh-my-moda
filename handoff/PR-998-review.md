**Task ID:** PR-998-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-030 的 PR #998（swe 分支 `SA-030-swe-20262644`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** da0786203cd93721483f1e00cf45001982bed5db
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-998/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-030 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-030-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-998/PR.diff | 179／8 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-998/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-998/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `da0786203cd93721483f1e00cf45001982bed5db`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-998-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** da0786203cd93721483f1e00cf45001982bed5db
**Review：** PASS

SA-030 第 1 部分（`--append-system-prompt-file`、重複旗標取最後一個、附加段順序）與 REQ-030 對應驗收條件一致；本 PR 不含第 2 部分（`--system-prompt`、`--system-prompt-file`、FR-030-07），不在本單審查範圍。
- `args/system_prompt_files.rs` 在啟動時讀檔併入 `append_system_prompt`，相對路徑以啟動目錄為準；檔案不存在或讀不到時以結束碼 1 結束並輸出 `Error: Append system prompt file not found: <路徑>`，讀檔在第一個 API 請求與 session 建立前完成，失敗不發出任何請求（AC-030-09、NFR-030-01）。
- 檔案內容在前、`--append-system-prompt` 文字在後，中間空一行，與參數順序無關；只有檔案時保留檔尾換行；檔與文字併用時先去掉檔尾換行（AC-030-05、AC-030-07）。
- 同一附加旗標重複指定時採用最後一個，不報錯（AC-030-08）。
- `-file` 旗標標記 `hide = true`，不出現在 `--help`；`--help` 仍列 `--system-prompt` 與 `--append-system-prompt`（與 AC-030-12 相容）。
- `docs/usage.md` 已同步說明；`docs/notes/swe/SA-030.md` 為實作筆記；`d198_queue_edges` 僅改測試的穩定性修正，與產品程式碼無關。
- 新增 `sa030_append_system_prompt` 整合測試，覆蓋檔案附加、兩種參數順序、重複旗標、空檔、缺檔（含 `.` 與不存在路徑）、互動模式。

**備註：**
- `args.rs:63`、`args.rs:66` 的 `overrides_with` 指向旗標自身，repo 中此前無此寫法，clap 4.5 的自我覆蓋行為未在此環境重現確認；新測試已驗證重複旗標取最後一個，且無法在此環境重現故障，故不列為 FAIL，建議合併前確認 clap 行為或移除該屬性。
- swe 筆記所記 CI run 52582928335 中 d198 單一測試失敗為舊結果，與本次 diff 無關；本 PR 說明指出 sa030_ 與 d198_queue_edges 皆通過，最終以 CI 結果為準。
