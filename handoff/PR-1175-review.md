**Task ID:** PR-1175-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-416 的 PR #1175（swe 分支 `D-416-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4f711870bb30d1c05b8e38d9e2253dcccd82b8d2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1175/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-416 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-416-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1175/PR.diff | 275／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1175/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1175/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `4f711870bb30d1c05b8e38d9e2253dcccd82b8d2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1175-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4f711870bb30d1c05b8e38d9e2253dcccd82b8d2
**Review：** PASS

判定 D-416 PASS。本 PR 共 5 檔（275 新增／3 刪除），核心改 `oh-my-moda/crates/oh-my-moda-config/src/settings/hook_policy.rs` 的 `apply`：另以 `evaluate(&switches, &others, false)` 求狀態列範圍（第三參數 `false` 使 `--bare` 不收窄狀態列），層不在範圍內時 `settings.statusline = Default::default()`，與 hook 同層級清除。逐案核對符合 REQ-167 FR-167-14／AC-167-15 與合併單行為描述：managed `disableAllHooks: true` → 所有狀態列命令不執行；`allowManagedHooksOnly` 或非 managed `disableAllHooks` → 只執行 managed 的 `statusLine`，managed 未設則停用且不警告；專案層 `disableAllHooks: false` 不解除使用者停用；`--bare` 本身不停用狀態列命令；會話中重讀走同一流程，限制持續有效。

新增 `tests/it/d416_status_line_policy.rs` 6 項測試（d416_*）並註冊於 `tests/it/main.rs`，涵蓋上述各情形；`docs/usage.md` 同步說明狀態列受 hook 政策限制；`docs/notes/swe/D-416.md` 記錄本輪解衝突與重推。swe 回報此 head CI：oh-my-moda-config `--lib` 1344 通過、`d416_` 6 項通過、`d174_` 24 項通過、`sa096_` 5 項通過；build／test／lint 與 merge-guard 由腳本另判，不在此單裁定。

類型定義已核對：`FileLayer = (String, PathBuf, Settings, FallbackParse)`，第三元為 `settings`；`StatusLineSettings`  derive `Default`，修改可編。REQ-167 已 Grep 確認存在於 `oh-my-moda/docs/requirements/sa/REQ-167-allow-managed-hooks-only.md`，功能描述與驗收條件與實作對齊。

**備註：**
- `docs/usage.md:4868` 被自動檢查標記為疑似憑證（private-key），但非本 PR 改動行（本 PR 改 3042–3044、3540–3544），屬既存內容，不列為 FAIL。
- `docs/test-reports/D-416.md`、`docs/qa/D-416.md` 尚未產出，歸 platform 撰寫，不在此單補齊，亦不影響 PASS。
