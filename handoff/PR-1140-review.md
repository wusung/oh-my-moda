**Task ID:** PR-1140-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-346 的 PR #1140（swe 分支 `D-346-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f1c9f7a36cca0c8386c3be48b93eb1e4768a8752
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-346 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-346-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/PR.diff | 333／41 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1140/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f1c9f7a36cca0c8386c3be48b93eb1e4768a8752`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1140-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** f1c9f7a36cca0c8386c3be48b93eb1e4768a8752
**Review：** PASS

判定摘要：D-346（含 D-348）兩批次改動符合驗收條件與 REQ-309 FR-309-13／FR-309-14。`asks_hook` 現在以 `local_approver`、`permissions_fail_closed`、`DontAsk` 模式為唯一不執行 hook 的排除條件；`--permission-prompts none`、`permissions.denyInsteadOfPrompting`、`auto` 模式且有詢問時會執行 `PermissionRequest` hook 並可核准，沒有核准時照原本方式拒絕（`none` 命中 ask 規則且無核准時用 `none` 的固定訊息，非 ask 規則訊息）。`denial.rs` 來源分類新增 `NeedsPrompt`（denyInsteadOfPrompting）記為 `Gate`。hooks 端多個 `allow` 採最先完成者及其 `updatedInput`，較晚改寫不採用，`deny` 仍立即生效，警告／失敗／systemMessage 保留設定順序；既有「最後一個 updatedInput 生效」測試已換成以行程完成順序控制的三項測試。`auto` 模式改寫後的參數重新判定，分類器未給出結果時不由 hook 代替核准（新增端對端測試覆蓋）。關鍵路徑刪除與一律詢問損失仍不可由 hook 核准。新增 `sa346_permission_unattended.rs` 六種情境端對端測試；各 commit 的 `cargo check` 與 `module_lint.py` 均通過，合併後 CI 記錄 `sa346_` 145 passed、`oh-my-moda-hooks --lib` 255 passed；與 main 已 `git merge main` 解決衝突，無衝突標記，可合併。

備註：
- REQ-309 AC-309-09 最後一行「兩個 `allow` 依序改寫為 m2、m3 → 只執行 m3」與本 PR 採用的「最先完成的 `allow`」（D-348，並已在 REQ-309 變更紀錄中以 lead 指示修訂 FR-309-13）不一致；該條為需求文件尚未同步的舊條，非本 PR 實作缺陷，建議下一輪 REQ-309 修訂時一併對齊，不阻塞本 PR。
- `tool_permission.rs`：`prompts` 變數現在只經 `apply_gate` 取 `mode`，未再直接使用（僅編譯警告，不影響行為）。
- 已知未端對端測試的路徑（lead 已裁決不擋）：auto 模式中 `always_ask: false` 的損失（例如 ExitWorktree 丟棄變更）由 hook 核准後交給工具比對。
- 自動檢查標記的 `docs/usage.md:4877` 為誤報（mTLS 環境變數說明表格，非真實憑證）。
- CI 的 build／test／lint 與 merge-guard 由腳本另外判定，本審查不過問；FAIL 理由未採用「測試可能失敗」（同 head CI 已顯示 sa346_ 與 hooks PASS）。
