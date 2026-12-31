**Task ID:** PR-1179-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-420 的 PR #1179（swe 分支 `D-420-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1e80ff775182133636e5a99b1102147895d09922
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1179/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-420 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-420-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1179/PR.diff | 134／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1179/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1179/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1e80ff775182133636e5a99b1102147895d09922`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1179-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1e80ff775182133636e5a99b1102147895d09922
**Review：** PASS

任務 D-420（PR #1179）：
- `stop_hook.rs` 拆出 `shorten_into(context, results: Option<&ToolResults>)`，`shorten` 沿用並傳入 `output_limit::current().results`；與既存 Stop 回饋路徑（`push_feedback`）行為一致。
- `SessionStartHooks` 新增 `tool_results: Arc<ToolResults>`，從 `Agent.tool_results` 克隆；`Agent` 確實有此欄位（agent.rs:110），且 `bind_session`（session_helpers.rs:125，改為 `for_session` 會話目錄）先於 SessionStart 執行（session_switch.rs `opened`／`activate`），故超過 10,000 字元的內容會存入該會話的 `<session>/tool-results/hook-<uuid>.txt`，`/clear` 後重新綁定新會話會存進新目錄。
- 送給模型的內容為檔案路徑＋開頭 2,000 字元預覽，與其他 hook 事件同樣；未超上限則原樣送出，無 `Saved` 標記。
- 新增三項整合測試（d420_session_start_long.rs：超限存檔與短內容原樣、`/clear` 後存入新會話目錄、模型可讀取存檔而專案外檔案被擋），並已在 main.rs 註冊模組；長度邊界無 off-by-one（content(10_001)=10,001 字元＞CONTEXT_CHARS、content(10_000)=10,000 字元＝上限原樣送出）。
- docs/usage.md 增加 `SessionStart` 至 systemMessage 支援事件列表，與 SA-346/REQ-309 的 notices 顯示流程（interactive/session_start.rs:58、commands/default/session_start.rs:40）相符；docs/notes/swe/D-420.md 為新任務說明檔，與實作一致。
- 未碰到 scripts／hooks／.claude／.github／AGENTS.md；無巢狀重複目錄、無備份暫存檔、無衝突標記；本 PR 改動範圍內無憑證（checks.md 列出的 docs/usage.md:4845 private-key 掃描命中在第 4001 列改動之外，屬既存問題，不歸責於本 PR，亦不列為 FAIL）。
- CI：PR 記載 oh-my-moda-agent --lib 1735 項（run 53024814854）、d420_ 3 項（run 53027942961）已 PASS，未以測試未通過作為質疑依據。

**備註：**
- `shorten` 在 `output_limit::current()` 為 `None`（無作用中的回合範圍）時的行為未變：不存檔，以錯誤訊息佔位，內容仍會遺失；D-420 修正的僅為 SessionStart 取得會話目錄後能存檔的情況，屬設計取捨而非缺陷。
- REQ-309／FR-309-17 未規定 SessionStart 過長內容的存檔行為，本 PR 為 D-420 自身定義的行為變更，三項新測試已覆蓋驗收描述（過長存檔、路徑＋預覽送模型、`/clear` 後新會話目錄）。
