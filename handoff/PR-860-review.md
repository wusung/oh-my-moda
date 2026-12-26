**Task ID:** PR-860-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-084 的 PR #860（swe 分支 `D-084-swe-20262487`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 23648834352bd4973aa5ecee10f8b4945ce1acae
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-860/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-084 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-084-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-860/PR.diff | 100／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-860/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-860/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `23648834352bd4973aa5ecee10f8b4945ce1acae`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-860-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 23648834352bd4973aa5ecee10f8b4945ce1acae
**Review：** PASS

D-084（PR #860，head 23648834352bd4973aa5ecee10f8b4945ce1acae）：8 個檔案，新增 100／刪除 14，與 files.txt 一致；commit 訊息與標題一致。

逐項核對：
- `AgentType.model: Option<String>`（`#[serde(default)]`）已新增於 subagent.rs，`--agents` 定義的 `model` 被載入，並經 `settings.model_allowed()` 放行（REQ-175 FR-175-11），不套用 `validate_args` 的 sonnet/opus/haiku/fable 白名單。
- `tool/agent.rs` `invoke()` 以新輔助函式 `subagent_model()` 解析子代理模型；類型定義有 `model` 時使用之，未設定時沿用父模型（D-037）；`invoke()` 仍 100 行，未新增 module-lint 違規（module_lint.py OK）。
- 內建類型 `builtin.rs` 與測試用初始化（tool_filter/tests.rs、agent_prompt/tests.rs、agent_prompt.rs）均補 `model: None`；repo 內其餘 `AgentType` 完整初始化已掃描無遺漏（d050_subagent_types.rs 與 agent.rs 僅有 `ForwardTarget::AgentType` 列舉變體，不受影響）。
- `delegate()` 新增 `model` 參數，舊呼叫皆傳 `None`，行為不變；新增 stub 測試 `custom_type_uses_defined_model_for_child`（子代理請求 `model=moda-d084-m`）與 `custom_type_without_model_keeps_parent_model`（沿用 `moda`）。
- AC-035-17（FR-035-04）：子代理使用定義的 `model` `moda-d084-m`；主會話後續請求的 `tools` 不變（`invoke()` 未動父會話 tools）。
- 無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、crates/ 外僅 `docs/notes/swe/D-084.md` 與任務相關、無憑證。

全部驗收條件（條件 1／2、Redo 3／4、AC-035-17、stub 測試 11/11）由本 PR 覆蓋，或先前 PASS 且未動；代碼層級無可重現缺陷。PASS，交付 platform 以 merge commit 合併 main。

**備註：**
- REQ-175 OQ-8（PM 裁決 2026-12-23，AC-175-11／17，由 D-166 實作）：定義 `model` 不在允許清單時「不拒絕、改用上層會話模型＋stderr 單行警告，並指出原模型與替代模型」；D-084 的 `subagent_model()` 在此情況回傳 `Err`。此跨 PR 設計點歸 D-166 對齊，不列為 D-084 FAIL；若 platform 視 FR-175-11(a) 為現行約束，請 D-166 合入後補回。
- `docs/notes/swe/D-084.md` 新節筆誤：寫「tool/agent.rs 的 `exec_agent` 現在使用類型定義的 `model`」，實際函式為 `invoke()`；文件小錯，不影響判定。
- 該節寫 `cargo test --workspace --no-fail-fast`「執行中（結果待貼）」，測試證據尚未張貼；合併 gate（build／test／lint、merge-guard）由腳本另判，本判定不代替 CI 結果。
