**Task ID:** PR-1041-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-403 的 PR #1041（swe 分支 `SA-403-swe-20262702`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 190882f29d1607d79ffd6ce0203a92db75123aae
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1041/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-403 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-403-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1041/PR.diff | 510／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1041/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1041/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `190882f29d1607d79ffd6ce0203a92db75123aae`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1041-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 190882f29d1607d79ffd6ce0203a92db75123aae
**Review：** PASS

SA-403 第 2 批（PR #1041，head 190882f29）只改 docs 與 config/agent/cli 的 managed claudeMd 與 companyAnnouncements，與 REQ-340 FR-340-01／02 及 AC-340-01／02 對應：managed_claude_md::load 僅讀 managed 來源，非字串或空白回 None 且不警告；claude_md.rs 將 managed claudeMd 置於 out.block 最前，不經 claudeMdExcludes／--setting-sources，--safe-mode 不載入並寫 debug log；company_announcements 合併 managed 與各設定層、去重複、空白與非字串項目，--safe-mode 僅讀 managed；announcement.rs 純函式 pick，首次以標記檔 announcements-shown 判定並固定顯示第一則，之後隨機挑選，顯示後建立標記檔、寫入失敗不報錯，輸出經 for_stdout 過濾控制字元；interactive.rs 僅在互動模式歡迎畫面呼叫 show，故 -p 列印模式不出現公告亦不建立標記檔。新增單元測試與整合測試 s1～s13 分別覆蓋 managed 順序、僅 managed 生效、非法值略過、claudeMdExcludes 不影響、safe-mode／bare／--setting-sources 對照、@路徑不展開、子代理亦受 managed claudeMd、公告首次／隨機／標記檔／managed＋使用者層、無公告時不建立標記、控制字元過濾、-p 不顯示；CI 在此 head 已顯示 config --lib、sa403_、agent --lib 等過，0 失敗。檢查項目（巢狀目錄、備份暫存檔、衝突標記、scripts／hooks／.claude／.github／AGENTS.md、資源類策略路徑、憑證）皆無；13 檔 510 行全為新增，無刪除既有行與無任務外改動。

**備註：**
- announcement::show() 用 trust::list_path(&home).parent().unwrap() 定標記檔目錄；list_path 固定回傳 $HOME/.config/ommd/trusted-folders，parent 一定存在，實務不會 panic，屬觀察而非缺陷。
- pick 的隨機索引用 gen_range(0..usize::MAX) % 長度，有極微小模組偏差，不影響 AC-340-02 的隨機驗證。
