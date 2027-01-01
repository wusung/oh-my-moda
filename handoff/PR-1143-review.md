**Task ID:** PR-1143-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-369-prA 的 PR #1143（swe 分支 `SA-369-prA-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a08768bbef360f7fc0bc020fb90eddef0884ceb9
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1143/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-369-prA | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-369-prA-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1143/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1143/PR.part-01.diff | 1309／6 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1143/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1143/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `a08768bbef360f7fc0bc020fb90eddef0884ceb9`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1143-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a08768bbef360f7fc0bc020fb90eddef0884ceb9
**Review：** PASS

已讀完 checks.md、files.txt、5 份 commit diff（PR.part-00／PR.part-01）、REQ-325（FR-325-01～07）、SA-369 設計第 1、2、3、6、7 節，以及 lead 與 swe 的交接單。本 PR 為第一批（腳本、核准清單、快照、載入、授權、doctor）；FR-325-08 以後（選單、登入、價格等）歸 PR-B，在 SA-366 合入後才進入驗收範圍，不在此 PR 判定內。

逐條對照 FR-325-01～07：`fetch` 唯一連網子命令，User-Agent 為一般名稱；`build` 離線、同一輸入逐位元相同，快照第 1 行記錄 date/source/sha256；核准清單與排除清單內 id 重複或同一 id 同時列入時結束碼 1；模型篩選（工具呼叫、文字輸出、非 deprecated、已知協定、端點主機與 baseURL 相符、無模型則不列供應商）；baseURL 依 FR-323-05 檢查，不符即失敗且不寫檔；欄位轉換依表（context 取 limit.context 與 limit.input 的較小者、image、effort 等級、price/tiers、npm/shape → api、env 僅金鑰變數）；型錄中出現未確認變數時腳本失敗；發行檔內嵌 models.dev MIT 授權全文，`doctor` 顯示資料日期與來源，`doctor --licenses` 與 LICENSE 逐字相同。對應測試皆到位：P1～P4（腳本，含決定性與主機變更報告）、T1（損壞測試型錄不影響普通對話）、T2（快照逐筆網址、數值、協定檢查）、T3（doctor 日期來源與 `meta()` 取值、授權逐字比對）。

CI 結果（同一 head，PR 說明）：oh-my-moda-config --lib 1331 項、oh-my-moda-cli sa369_ 2 項、doctor 14 項、sa403_ 16 項皆 PASS；MODULE-LINT 1668。未以「測試會失敗」作為 FAIL 理由。

未發現可重現的缺陷：無對使用者輸入的 panic／unwrap、無吞掉的錯誤（build 失敗於寫檔前結束，舊檔保留）、無憑證、無衝突標記、無巢狀重複目錄、無 crates/ 外的 .rs、無與任務無關的改動（scripts/py/pr_policy.py 未觸碰）。三處 `Commands::Doctor` 比對皆已隨 struct 變更一併更新，無遺漏呼叫處。PASS 後由 platform 以 merge commit 合併，不需使用者在 GitHub 合併。

**備註：**
- 執行檔大小增加與首次載入時間（NFR-325-02／03）尚未量測，lead 已排入 GitHub 建置；快照 gzip 後 157,451 bytes，在 500 KB 上限內。
- docs/usage.md:4835「private-key」為自動檢查列出的既存行，本 diff 未改動（變更僅在 2405 行附近），不列為本 PR 問題。
- 核准清單以 approved.draft.json 複製，lead A1 審查已核逐位元相同；型錄數字（285 供應商、7,927 模型、sha256 d6340bc8…）與 design.md 試算一致。
