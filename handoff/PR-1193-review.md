**Task ID:** PR-1193-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-384 的 PR #1193（swe 分支 `D-384-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9191d37145064688d738c4426400674760edc211
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-384 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-384-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/PR.diff | 517／21 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1193/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `9191d37145064688d738c4426400674760edc211`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1193-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 9191d37145064688d738c4426400674760edc211
**Review：** PASS

判定摘要：D-384（PR #1193）把互動 plan mode 下的 Write/Edit 從直接拒絕改為詢問使用者（Yes 執行／No 取消），`-p` 與遠端（local_approver）一律拒絕且不寫入，含受保護路徑；`deny` 規則優先、不詢問；`allow` 規則與 PreToolUse `allow` 不能代替使用者、仍要詢問；主會話寫自己的計畫檔不詢問，子代理寫主會話計畫檔要詢問。對照 REQ-203 FR-203-01（PM 2027-01-01 裁決：互動一律詢問、-p 拒絕、allow 不能略過）、AC-203-01-c/e、AC-203-05（plan 檔豁免）與 SA-153 AC-153-13。變更：`plan_gate.rs` 新增 `can_ask`／`PlanWrite`／`plan_write`；`tool_permission.rs` Ask 時把 Allow/HookAllow 導向 `NeedsPrompt`（由 `d009_manual_reason::on_prompt_permission` 產出，TUI 再出詢問選單），計畫檔豁免加 `!is_subagent`；新 `d384_plan_write_asks.rs` 7 項測試，並同步修正 `d176`（等全螢幕 PTY 選單「❯ 1. Yes／2. No」出現後再 Ctrl+D 拒絕，文字端等 `Allow this action? [y/n]:`，符合 D-300 游標先出現）、`d313`/`d314`/`sa203`/`protected_paths`，`sa305` 夾具加 `STUB_REPLY`；文件 `docs/notes/swe/D-384.md`、`docs/usage.md`、`args/help.rs`。CI：head 引用之 run 53070426740（--lib 1743 項通過）、run 53070801819（cli d384_ 12 項通過）；d176 先前 4 項失敗（run 53050718348／53055690725）已由本 head 的 `2d42ee422c` 修正，不列為開放缺陷。

**備註：**
- `main.rs` 測試註冊表併入的 `// dNNN` 位置預留註釋與 TESTLIST 分隔行，屬本 PR 其自己 commit（07e207d154）的約定做法，不影響既有測試。
- `docs/usage.md:4865` 被自動檢查列為「私密金鑰」僅為 mTLS 變數說明文件（`CLAUDE_CODE_CLIENT_KEY_PASSPHRASE`），非實際憑證，且不在本 PR 改動範圍內，不列為問題。
- `D-384.md` 自揭：本機終端機上的互動核准、子代理寫主會話計畫檔、遠端 plan 寫受保護路徑三項僅以 CI/stub 驗證，未在實體終端機實測，文件未標示「已實測」；`-p` 一般檔案交核准工具追蹤於 D-444，不在本單。
