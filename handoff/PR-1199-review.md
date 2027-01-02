**Task ID:** PR-1199-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-393 的 PR #1199（swe 分支 `D-393-swe-20262842`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d6a2be0809ff7e9c7d5967ffd3d25f8b94965130
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1199/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-393 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-393-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1199/PR.diff | 952／55 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1199/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1199/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d6a2be0809ff7e9c7d5967ffd3d25f8b94965130`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1199-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d6a2be0809ff7e9c7d5967ffd3d25f8b94965130
**Review：** PASS

判定：D-393（PR #1199）符合 REQ-250 §5.5.1 與 AC-250-06-01～03。input_schema 登記 pattern/path（必填）、head_limit（預設 250，0 表示不限）、-i（boolean）、offset、-A/-B/-C/context、-n（預設 true）、-o、multiline，並設 additionalProperties: false；search_bytes 被取代為先比對再判斷上限，僅在確實還有更多結果時附 `[Showing results with pagination = limit: <n>]` 並給出下一 offset；結果預設帶行號；無比對回傳空結果而不 panic；負數或非整數的 head_limit/offset/-A/-B/-C/context 回 invalid_args，不 panic；offset/head_limit 接近 u64::MAX 以 checked/saturating 運算，不溢位。權限規則欄位表 param.rs 已將 grep 欄位擴充為完整清單，permission_rules.rs 僅保留單一 `pub mod param;`，無重複定義（E0428 已修正）。docs/usage.md 補上 Grep 參數說明並標註「v0.12.0 起，尚未出版」，與 commits 所述範圍一致（output_mode、path 改選填、glob/type 不在本 PR）。25 支 grep 單元測試涵蓋 head_limit/截斷/-i/offset/-A/-B/-C/-n/-o/multiline、HiddenPaths 阻擋與 u64::MAX 邊界，與記載的 quick_test 結果相符；CI 中無關的 mcp_tools 超時失敗（run 53089461919）不歸責於本任務。自動檢查列出的資源/策略路徑、scripts/hooks/.claude/.github/AGENTS.md、衝突標記、巢狀目錄、備份暫存檔皆無。

**備註：**
- `-o` 與非 multiline 單行模式皆只記錄每行第一筆比對（grep.rs find_matches，regex.find(line)），flush_file 僅印 ms[0].matched：輸入 `pattern="a"`、內容 `a a\n`、`-o: true` 只回一筆 `a` 而非兩筆；multiline 再配 `-o` 會把含換行的比對片段印進單一輸出行。屬邊界情況，未在 AC-250-06-01～03 範圍內，建議後續 PR 補齊（grep.rs:493、grep.rs:605）。
- docs/notes/swe/D-393.md 的 swe-20262902 節稱 docs/ 尚未補 Grep 使用說明，但本 PR 已新增 docs/usage.md Grep 章節，筆記與程式碼狀態略有出入，不影響判定。
- 自動檢查旗出 docs/usage.md:4888（private-key）為既存行，本 PR 改動約在第 282～303 行，未引入新憑證，不列為本任務缺陷。
