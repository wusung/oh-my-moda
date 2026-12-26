**Task ID:** PR-844-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-220 的 PR #844（swe 分支 `D-220-swe-20262457`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e7a618caef3c023ef72b8bc7eb873ca8a4532a85
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-220 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-220-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/PR.part-02.diff | 2263／123 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-844/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e7a618caef3c023ef72b8bc7eb873ca8a4532a85`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-844-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** e7a618caef3c023ef72b8bc7eb873ca8a4532a85
**Review：** PASS

靜態審查（未執行任何命令或測試）。三段 diff 全部讀完，對照 REQ-153 FR-153-33～38、AC-153-20～27；未發現未達成的驗收條件或本 PR 新增的退化。既有測試預期的改動（a06 的 find／xargs 案例、d140 的串接命令）與 D-194 a06、FR-153-36 一致。改動均與任務相關，crates/ 外僅兩份文件。

**備註：**
- oh-my-moda/crates/oh-my-moda-config/src/permission_rules/bash/variants.rs 的 `variants()` 提早返回只把「有展開」或「`{` 開頭」視為需代換：命令內沒有任何變數指定時，deny `Bash(touch *)` 對 `tou{ch,} f`（bash 實際執行 `touch tou f`）不會代換，與同檔開頭註解「含大括號時也列出展開後的命令」不一致。依程式碼推得，未實跑。FR-153-37／38 與 AC 未要求此寫法，修改前同樣不擋，建議後續把條件改為含 `has_braces` 並補測試。
- permission_rules/bash/allow.rs 的 `may_link()` 只去除 allow 前綴清單（不含 `env`、`sudo`、`setsid`）：以 `Bash(env *)` 之類規則放行 `env ln -s …` 後，同一串後面的檔案命令在 acceptEdits 下不會因「剛建立的連結」而詢問。需使用者先設定很寬的 allow 規則。
- docs/usage.md「`tee` 寫入的檔案，與 `>` 相同」不精確：`>` 在工作目錄內仍需 `Edit` 規則或 acceptEdits，`tee` 在工作目錄內（未受保護）由 `Bash(tee *)` 即放行（符合 FR-153-35 與 AC-153-21）。
