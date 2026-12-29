**Task ID:** PR-973-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-136 的 PR #973（swe 分支 `D-136-swe-20262613`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6e69a89a2279ad8498015e1e33fbd854d342731d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-973/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-136 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-136-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-973/PR.diff | 511／18 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-973/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-973/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6e69a89a2279ad8498015e1e33fbd854d342731d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-973-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 6e69a89a2279ad8498015e1e33fbd854d342731d
**Review：** PASS

判定摘要：D-136（PR #973）把 plan 與 bypassPermissions 納入受保護路徑／關鍵路徑判定（AC-153-13），與需求文件 REQ-153 的 AC-153-13 一致：
- plan：寫入受保護路徑與刪除關鍵路徑皆回 Prompt（詢問），`-p` 拒絕，allow 規則不能核准；
- bypassPermissions：寫入受保護路徑回 None（原流程放行，與 CC 一致），刪除關鍵路徑回 Prompt，`-p` 拒絕。

核對項目：
- `crates/oh-my-moda-config/src/permission/protected.rs` `decision()`：Plan 與 Manual/Accept/AcceptEdits 對 Guarded 命中回 Prompt；BypassPermissions 對 ProtectedWrite 回 None、對 CriticalRemoval 回 Prompt；Auto 回 None（送分類器），符合 AC-153-13 模式矩陣。
- `crates/oh-my-moda-agent/src/loop_/tool_permission.rs`：`plan_denial` 不再攔截 Guarded 呼叫（`!plan_guarded`），讓受保護/關鍵路徑落到 `protected::decision` 處理。
- 單元測試：新增 `ac153_13_plan_and_bypass_permissions_protected_paths`，更新 `decisions_by_mode`、`bypass_mode_still_runs_removals_in_scripts`、`protected_paths::tests`（plan 期待 `NeedsPrompt`）。
- 整合測試 `d136_plan_bypass_paths.rs` 387 行，已註冊於 `cli/tests/it/main.rs`，涵蓋驗收矩陣 5 條（plan 寫入/刪除，bypassPermissions 寫入放行／關鍵路徑刪除詢問，`rm -rf sub` 對照放行）。
- `docs/usage.md` 已補 plan 與 bypassPermissions 行為，標「v0.12.0 起」。
- checks.md 已確認：無 crates/ 外 .rs、無備份／暫存檔、無巢狀重複目錄、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 改動、無資源類／策略面路徑、無憑證。

備註：
- `protected.rs` 決策函式上方註解寫「Plan 與 BypassPermissions 皆詢問（互動可核准）」，但 BypassPermissions 對 ProtectedWrite 實際回 None（不詢問，放行），註解與代碼不完全一致。屬文件小錯，不影響行為，不列為 FAIL。
- `d235_worktree_state.rs` 的改動是因 D-136 行為變更而改既有測試（直接刪除目前目錄會被擋，改由腳本刪除），屬預期的伴隨更新。
- CI 結果：PR 說明聲明全部通過（config permission 444、agent protected_paths 4、cli d136_ 6、d135_ 10、d314_ 12、d133_ 11，0 failed）。本 tab 權限僅為只讀，未獨立跑 CI；如 CI 結果與此不符，以 CI 為準。

**沿用判定：** 舊 head 6e69a89a2279ad8498015e1e33fbd854d342731d 的 PASS 沿用於新 head bd123adcde8ea0f08c286d245da43ad6ff0a026a（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。

**沿用判定：** 舊 head 6e69a89a2279ad8498015e1e33fbd854d342731d 的 PASS 沿用於新 head a45e7709e06c34f3c2d8c1b90090ea6e9923053f（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。

**沿用判定：** 舊 head 6e69a89a2279ad8498015e1e33fbd854d342731d 的 PASS 沿用於新 head 3ac92d8bc062645f731bb5c79e5ed89fad3f5a8f（新 head 只比舊 head 多併入 origin/main 的合併 commit，每個合併 tree 與自動合併相同；未重審，CI 照常在新 head 執行）。
