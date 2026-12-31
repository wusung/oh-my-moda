**Task ID:** PR-1076-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-392 的 PR #1076（swe 分支 `SA-392-swe-20262746`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 65b777913748d3aace2e41e1cc7e702a002b61cd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1076/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-392 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-392-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1076/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1076/PR.part-01.diff | 899／39 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1076/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1076/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `65b777913748d3aace2e41e1cc7e702a002b61cd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1076-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 65b777913748d3aace2e41e1cc7e702a002b61cd
**Review：** PASS

判定：SA-392（PR #1076）實作符合 REQ-332 第 4a 批（hooks，不含 Stop；Stop 改由 SA-394）的驗收條件 AC-332-20～22：代理定義的 `hooks` 只在該代理執行期間生效（PreToolUse／PostToolUse；以 `--agent` 作為主會話時亦執行），輸入補 `agent_id`、`agent_type`；執行順序為設定檔、代理、外掛，任一擋下即擋下；專案／`--add-dir` 代理檔僅在代理檔所在資料夾本身受信任時保留 hooks，否則清空 `groups` 並以 stderr 警告一次，代理照常載入；`disableAllHooks`、`allowManagedHooksOnly`（經 `HookScope::All` 閘門，--bare 一併適用）停用代理 hooks；hooks 格式錯誤時代理檔整體略過並由 `ommd doctor` 列出，`--agents` 則直接報錯；`Stop` 不予保留，僅警告，與本 PR scope 一致。

全部 36 個改動檔（+899/-39）已逐條讀完，無與任務無關的改動，無 crates/ 外不可編譯的 .rs，無巢狀重複目錄、備份暫存檔、衝突標記或憑證；`plugin/hooks/load.rs` 屬 agent crate 共用 hook 載入程式碼，非 repo 的 `.claude/hooks`。新增測試 `tests/it/sa392_agent_hooks.rs`（12 項，每個「沒執行」皆有只差一個條件的對照）、`subagent/agent_hooks/tests.rs`、`hook/tests.rs`、`mcp_servers/tests.rs`、`files/tests.rs`；現有 `sa381_agent_files.rs` 已改為「未受信任時略過並警告」的新行為。PR 所載 CI 在同 head 已通過（sa392_ 12、sa381_ 28、hooks --lib 210、agent --lib 1564、subagent 52、sa393_ 16、d196_ 49），不以推測性「測試可能失敗」列為 FAIL。

**備註：**
- `Stop`：解析時不保留，有內容時僅警告；`Stop` 的執行（SubagentStop）與擋下上限屬 SA-394，不在本 PR，與 PR 說明及 REQ-332 批次劃分一致。
- `--bare` 未有專屬整合測試，但與外掛 hooks 共用 `HookScope::All` 閘門，行為一致。
- `has_post_tool`/`has_permission_request`/`has_user_prompt` 改用含代理來源的 `Hooks::configured`，僅影響準備輸入的前置判斷；實際執行仍經 `matching_hooks` 閘門，不會誤殺。
- `docs/usage.md` 正本為 repo 根路徑（SA-392.md 已註明），與現況一致。
