**Task ID:** PR-953-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-355 的 PR #953（swe 分支 `SA-355-swe-20262580`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c5cd92e7dfa795e7c0c91069281789da1d3596f7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-953/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-355 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-953/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-953/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-953/PR.part-02.diff | 2483／92 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-953/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-953/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `c5cd92e7dfa795e7c0c91069281789da1d3596f7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-953-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** c5cd92e7dfa795e7c0c91069281789da1d3596f7
**Review：** PASS

**備註：**
- CI 聲稱 module_lint OK 1229、sa355_ 22 passed，本 tab 無法獨立重跑；依合併單記載，未以測試結果作為 FAIL 理由。
- `NeedsPrompt` 擴展為 `(String, Offers)`，所有比對分支（d009_manual_reason、pre_tool_hook、rule_decision、streaming、tool_call、測試斷言）皆已同步改為 `..` 或 `_,`，未遺漏。
- `gate_target` 重構為 `gate_sync`（同步判定）＋ `classifier_permission`（異步分類），`NeedsPrompt` 分支在 `gate_target` 內補上 `offers_for` 算出的第 2 項。
- `offers_for` 依效果檢查（fail-closed、ask、deny、受保護路徑、沙箱鎖定、plan 模式、子代理）自動排除不提供第 2 項，符合 FR-316-11。
- `consistent_with` 確認畫面參數（寫入目標、讀取目錄、save_rule）與實際判定參數一致，符合 FR-316-12。
- `remember_rule` 先寫入會話規則（立即生效），再嘗試寫 `.claude/settings.local.json`；寫入失敗只顯示警告，不影響本次呼叫，符合 FR-316-16。
- `local_rules/ignore.rs` 改用 `sensitive_command("git")`，修正 d280；只讀使用者層 `core.excludesFile`，不讀 repo `.git/config`。
- `local_main/is_main_local` 排除 cwd 自己的 local 檔，避免 `reduce` 丟掉頂層 `allowedTools`，修正 d174。
- WebFetch 重新導向只跟隨同一主機，換主機回傳目標網址不連線，避免存下的 `domain:` 規則越主機。
- `WebFetch(domain:…)` 含路徑／連接埠／使用者資訊的規則在 `check_rule` 即判無效，never matches；`domain:*` 與 `*.` 子網域比對正確。
- 會話規則以 `Arc<Mutex<Vec<String>>>` 共用，子代理 `AgentTool` 每次 `run` 由 `model_shared_with_subagents` 同步，符合 c-2a。
- 會話規則僅存在記憶體，重新啟動後消失，已在 docs/notes/swe/SA-355.md 與 usage.md 說明。
- usage.md 已說明會修改全域忽略檔（FR-316-17、OQ-5）。
