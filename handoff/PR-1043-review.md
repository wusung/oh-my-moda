**Task ID:** PR-1043-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-330 的 PR #1043（swe 分支 `D-330-swe-20262698`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** af409e9f5b3e91e8c5559b120cdbec1c125a9b01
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
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `af409e9f5b3e91e8c5559b120cdbec1c125a9b01`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1043-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** af409e9f5b3e91e8c5559b120cdbec1c125a9b01
**Review：** PASS

D-330 PR #1043 實作「自訂供應商接上 Chat Completions 用戶端」，涵蓋 REQ-323 第 1a 批與部分 1b 批：供應商路由（route/model_for/switch）、自訂供應商 ChatCompletions 用戶端（custom.rs）、停用供應商回錯（unsupported.rs）、金鑰順序 apiKey→憑證庫→env（key.rs）、子程序與 HTTP hook 不外洩供應商 env（FR-323-18）、禁止的 env 變數名（parse.rs）、專案層不能換供應商（repo_model.rs、session_agent.rs、child_model.rs、generate.rs）、`/model` 不跨供應商（interactive.rs）、無效 JSON 參數不執行工具與 hook（pre_tool_hook.rs、invalid_args.rs）、goal 評估與分類器走同一供應商（goal/evaluator.rs、classifier.rs）、agent-prompt 與 remote_control 對自訂供應商送請求（setup.rs、agent_prompt.rs、remote_control/session.rs）。全部 76 個檔案的變更皆與 D-330 任務相關，無 crates/ 外的 .rs、無備份暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 變更、無憑證。CI 在 head `33416f53c` 已顯示全部測試 0 失敗（後續 commit 只改 docs/notes/swe/D-330.md）。驗收條件 AC-01/02/06/07/08/09/12/18/29/30/41 皆有對應測試覆蓋；留給 SA-365 段三的項目（/model 換供應商、模型清單查詢、effort、計價、availableModels、恢復會話）已在 PR 說明與 docs/notes/swe/D-330.md 註明，不列為 FAIL。

**備註：**
- FR-323-10（查詢 {baseURL}/models 驗證模型是否存在）與 FR-323-11（模型清單顯示）未在此 PR 實作，PR 說明已註明留給 SA-365 段三，不列為 FAIL。
- `docs/usage.md` 中三個供應商範例標註「未實測」，僅以本地假伺服器驗證，符合 FR-323-31。
- `session_agent.rs` 的 `exit_if_unavailable` 對使用者層代理檔的自訂供應商不查 moda 清單，僅檢查 model_reject_message，行為符合 FR-323-10。
- part-01 與 part-02 diff 有重疊區段（ultrareview.rs 以降），僅為分割工具產生的重疊，實際變更無重複。
