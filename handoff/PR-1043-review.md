**Task ID:** PR-1043-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-330 的 PR #1043（swe 分支 `D-330-swe-20262698`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0e7e055f2fffc3fa7d920d7cf1c1ca97dbf1db21
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1043/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-330 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1043/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1043/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1043/PR.part-02.diff | 2010／145 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1043/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1043/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0e7e055f2fffc3fa7d920d7cf1c1ca97dbf1db21`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1043-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0e7e055f2fffc3fa7d920d7cf1c1ca97dbf1db21
**Review：** PASS

自訂供應商接上 Chat Completions 用戶端（D-330 / REQ-323 第 1a 批）的實作已完整閱讀。路由（route/custom/unsupported）、金鑰順序（provider/key）、子程序 env 隔離（supplier/subprocess）、專案層不可換供應商（repo_model/changes_provider、usable_fallbacks）、無效 JSON 參數攔截（invalid_args/pre_tool_hook/structured_output）、備援略過自訂供應商、各命令與子代理改經 model_for 單一取得點，均與 REQ-323 條文與 PR 說明一致；AC-01～30 所涉項目在 diff 與測試中都有對應覆蓋。未見可重現的正確性缺陷、憑證外洩、刪除既有行為、與任務無關的改動、備份暫存檔或巢狀重複目錄；CI 在 head 33416f53c 的各項測試皆顯示 0 失敗。

備註：
- d196_（49）與 json_schema（11）於較早 commit f7d5279ce 通過，第 5 個 commit 後未單獨重跑；其餘 PR 測試均在 33416f53c 通過，oh-my-moda-cli 整套測試由本 PR 完整 CI 執行，未見失敗，不以此列 FAIL。
- docs/usage.md 範例標「未實測」，由 d330_providers::documented_example_works 以本機假伺服器驗證，符合 PR 說明與 AC-323-30。
- FR-323-16（/model 會中換供應商時的說明）與 SA-365 段三（effort、計價、availableModels、模型名稱檢查等）由 PR 說明明確留給後續任務，不在本單範圍內，不列為缺失。
