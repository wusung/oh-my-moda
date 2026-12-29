**Task ID:** PR-996-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-027 的 PR #996（swe 分支 `SA-027-swe-20262643`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fda52999259a3dd4b7d360047e874458656c7c7e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-996/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-027 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-027-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-996/PR.diff | 231／26 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-996/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-996/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `fda52999259a3dd4b7d360047e874458656c7c7e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-996-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** fda52999259a3dd4b7d360047e874458656c7c7e
**Review：** PASS

判定摘要：PR #996（SA-027-swe-20262643，head fda52999259a3dd4b7d360047e874458656c7c7e）實作符合 REQ-027 全部驗收條件：
- AC-027-01～04：移除 `workspace_trust/arg_errors.rs` 的 `exit(2)` 與 `commands/default.rs` 早期退出；`-p` 加旗標後會話正常啟動、結束碼 0；`print_disabled.rs` 依 `slash_commands/registry.rs` 對內建命令輸出 `…isn't available in this environment.` 並 `exit(0)`，不送模型、`mock API 0 個請求`；`tools::apply_skill_flags` 依旗標關閉 skill 探索與清單，`Skill` 工具不出現在模型工具清單，SessionStart hook 照常執行。
- AC-027-05：互動模式以 `slash_disabled::report` 在任何命令處理前攔截 `/<名稱>`，顯示 `Unknown command: /<名稱>`、有參數時補 `Args from unknown skill: …`，不送模型；`/exit`、`/quit` 不結束會話；無斜線 `exit`/`quit` 與路徑開頭輸入（第一個詞含第二個 `/`）照常送模型。
- AC-027-07：不加旗標時 `report` 與 `is_command` 均不介入，現行行為不變（回歸）。
- AC-027-08：`/code-review`、`/review` 為 `PrintKind::ForegroundReview`，被 `print_disabled` 過濾，以原文送模型，不出現 `isn't available`。
- 測試：新增 `sa027_disable_slash_commands.rs`（142 行）涵蓋 `-p` 與互動模式；`d114_dialog.rs` 移除已不報錯的 `--disable-slash-commands` 引數錯誤案例；`d320_slash_skills.rs` 將旗標列入不跑自訂內容的對照組；merge 單註記 sa027_、d114_、d320_、d138_、d103_、d113_、d245_、sa095_ 於 head fda529992 皆通過。
- 文件：`docs/usage.md`、`docs/notes/swe/SA-027.md` 已同步更新；未加旗標行為無異動；無 scripts/hooks/.claude/.github/AGENTS.md 改動、無備份暫存檔、無衝突標記、無憑證。

備註：
- `-p` init 的 `slash_commands`/`skills` 欄位與命令選單的 `No commands match` 提示，本 PR 尚未處理，已在 `docs/notes/swe/SA-027.md` 註記並併入 REQ-031／REQ-126，非本 PR 缺陷。
- `-p /usage` 以 registry 為準（`Unchanged`），加旗標時回 `isn't available in this environment.` 並結束，與 `endpoint_trust`／`proxy_check` 的 `!args.disable_slash_commands` 守門一起解讀：旗標下不再以本機指令略過端點與代理檢查。
