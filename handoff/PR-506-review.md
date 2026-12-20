**Task ID:** PR-506-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-100 的 PR #506（swe 分支 `SA-100-swe-20261987`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 507d9757c32e956985908bfa7f26c39ffb0e2399
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-506/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-100 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-506/PR.diff | 982／109 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-506/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-506/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `507d9757c32e956985908bfa7f26c39ffb0e2399`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-506-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 507d9757c32e956985908bfa7f26c39ffb0e2399
**Review：** PASS

SA-100 Redo 逐條對應 docs/acceptance/SA-100.md 的退回範圍：AC-02 新增 oh-my-moda-config/src/model_pricing.rs，只讀 managed settings 的 modelPricing（數字倍率／各模型倍率或每 1M 費率／`*`），有套用時標註 configured rates；AC-03 新增 usage/plan.rs，OMMD_USAGE_ENDPOINT 成功時寫快照，429／失敗時顯示 60 分鐘內快照＋Showing last-known usage＋年齡，無快照時明確報錯，未設端點時不發請求；AC-04 新增 usage/breakdown.rs，從 session 歷史 tool_call／tool_result 歸因 MCP server／plugin／subagents／skill，share ≥10% 才列出並附 Recommendations，`--window d|w` 依檔案修改時間篩 24h／7d；AC-01 用量改歸目前生效模型，修正原本恆為 $0 的問題。驗收測試 acceptance.rs 覆蓋 AC-01～04（含 stub HTTP 429／200）。已在 worktree 確認相依 API 存在（Settings::model_name、settings::resolve_managed_settings 為同 crate 的 pub(crate)、env::lookup_env、SessionStore::default_dir），被移除的 run_with_session／managed_pricing_factor 已無其他呼叫端。crates 外只改了 docs/usage.md 與 docs/notes/swe/SA-100.md，兩者都與任務相關；沒有動到 scripts／hooks，沒有備份檔、巢狀目錄或憑證。非阻擋備註：ModelPricing::rule_for 用原始模型名精確比對，沒有經過 normalize_model，所以 `anthropic/` 前綴或 `-4-5` 寫法的模型名對不到 modelPricing 中的單一模型鍵，只能套用 `*`；互動模式的 d／w／r 按鍵與 /clear 歸零未實作（ommd 目前沒有互動 /usage 入口，也不在本輪 Redo 範圍），PR 已在「未做項目」中列明。
