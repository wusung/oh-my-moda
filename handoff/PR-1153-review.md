**Task ID:** PR-1153-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-418 的 PR #1153（swe 分支 `D-418-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3ff30fa9d434963b0882e4030fb82107301db81b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-418 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-418-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/PR.diff | 316／446 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1153/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `3ff30fa9d434963b0882e4030fb82107301db81b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1153-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 3ff30fa9d434963b0882e4030fb82107301db81b
**Review：** PASS

任務 D-418（PR #1153，head 3ff30fa9d4…301db81b，為與 main 的合併 commit）17 檔、+316/−446，已全部讀完；checks.md、files.txt、D-418-merge-platform.md 與 REQ-121 規格均已核對。

判定依據：
- 驗收條件全達成：`git merge main` 已合併為 merge commit，head 與 main 無衝突，PR 可合併；PR 記錄註記 `module_lint.py --base main` → MODULE-LINT OK 1677、`quick_test.py test oh-my-moda-cli d418_` → QUICK PASS run 53078947043（5 項），CI 於此 head 已顯示 PASS，故不以「測試會失敗」列為 FAIL 理由。
- 行為符合 REQ-121（REQ-121-plugin-install-json-status.md 第 18–19 條）：外掛 SKILL.md 的 `install` 命令不再執行（安裝與更新皆同）；stderr 印「不會執行外掛宣告的 install 命令：<命令>」（經 `printable` 跳脫控制字元）；安裝照常完成、結束碼不變；`--json` 輸出單一 JSON 物件，`commandPrinted`、`commandFailed` 固定 `false`（boolean 型別、欄位恆存在）。
- 所有安裝來源（本機目錄、zip、git）與 `plugin update`（git 來源）皆經 `report_install_commands` 列出但不執行，無遺漏路徑。移除的 `run_each_install_command`、`run_install_command`、`warn_failed_commands`、`failed_install_commands` 與 `install/tests.rs` 在 repo 中無其他呼叫者（僅命中本 PR 自身改動的 4 檔，其中 tests.rs 為刪除）。
- 舊行為對應的測試（d116、d145、d266、d276、d329、d330 中與 install 命令執行相關者）已同步移除或改寫；新增 d418_plugin_install_command.rs 5 項涵蓋 dir/zip/git 不執行命令、update 不執行新版命令、--json 兩欄皆 false、無 install 欄位不印通知、控制字元跳脫且確實不寫入標記檔；D-329「寫入前重讀安裝紀錄」防護仍保留（以 stub 改寫驗證）。
- docs/usage.md 已同步說明 v0.12.0 起兩欄固定 false 與不再執行 install，並移除過時的「失敗 install 命令列於 stderr」描述。
- `mod d420_session_start_long`、`mod sa415_param_rules` 等係自 main 合入，字母序保留；無巢狀重複目錄、備份暫存檔、衝突標記、scripts／hooks／.claude／.github／AGENTS.md 改動，亦無資源類／策略類路徑；未動「屬其他任務」條件。

無可重現缺陷、無未達成驗收條件、無安全或資料遺失問題，判 PASS。

**備註：**
- docs/notes/swe/D-418.md 內部參考寫成「D-418-verify-fil.md」，實際檔名為 D-418-verify-fail.md（遺漏一個 e），文件小錯，不影響程式碼與判定，建議併入下一輪修正。
- checks.md 旗幟 docs/usage.md:4865（private-key）為 mTLS 用戶端金鑰環境變數的說明文件，並非實際憑證，且不在本 PR 改動行內，不列為問題。
