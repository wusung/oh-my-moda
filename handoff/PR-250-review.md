**Task ID:** PR-250-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-180 的 PR #250（swe 分支 `SA-180-swe-20261556`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5ac8cc1efe62cab8933e53a61f99df8194affd74
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-180 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/PR.diff | 646／126 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5ac8cc1efe62cab8933e53a61f99df8194affd74`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-250-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5ac8cc1efe62cab8933e53a61f99df8194affd74
**Review：** FAIL

PR diff 範圍正確：僅含 7 個 SA-180 實作檔（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、docs/notes/swe/SA-180.md、scripts/module-baseline.json），無非本任務異動、無巢狀重複目錄、無備份暫存檔、無衝突標記、無憑證；scripts/module-baseline.json 為本任務列明之檔。核心 fail-closed 分類器（allow/deny 解析、錯誤分類、debug log 欄位 `classifier_request_started`/`model=`/`classifier_request_<result>`、互動與 -p 失敗路徑）實作完整，module_lint 基準同步下修（無基準上調）。

但 REQ-180 多項驗收條件與功能需求未實現：(1) `CLAUDE_CODE_AUTO_MODE_MODEL` 僅讀取 shell 環境變數（`std::env::var`），未從 `~/.claude/settings.json` 的 `env` 區塊讀取，也未實作 shell ＞ settings 解析優先序（settings.rs 已有 `claude_settings_env()`／`lookup_env()` 基礎，loop_.rs 未呼叫）（FR-180-03、AC-180-03）；(2) `set_debug_sink()` 未由 CLI 呼叫，`--debug-file` 不生效，分類器 debug 強制寫入 stderr，且各 debug 行無「時間戳」（FR-180-07、AC-180-07）；(3) `CLAUDE_CODE_AUTO_MODE_MODEL=""` 被靜默視為未設定，未在 debug log 寫入忽略原因（AC-180-08、FR-180-04）；(4) `/status` 未顯示分類器使用的模型（FR-180-08；swe 筆記亦承認為未實作）；(5) `--help` 與 docs 未記載該變數的名稱、預設、範例與失敗行為（FR-180-10、AC-180-10）；(6) 互動模式下分類器失敗一律強制詢問，未檢查 `permissions.denyInsteadOfPrompting: true`（依 REQ-128 應直接拒絕）（FR-180-05(a)）；(7) `classify_error` 將 transport 錯誤（連線拒絕／DNS）統一歸為「逾時」、非 404 的 4xx 歸為「服務不可用」（FR-180-06）；`summarize_args` 的 `&s[..80]` 於多位元組字串非字元邊界會 panic，而工具引數來自使用者輸入。次要：`Classifier::new` 永不傳回 None，`classifier_gate` 的 None 分支為死碼。

- SA-180｜實作缺陷｜REQ-180 驗收條件未完全達成：settings env 區塊的 CLAUDE_CODE_AUTO_MODE_MODEL 與 shell＞settings 優先序未實作（AC-180-03）；--debug-file 未接線且 debug 行無時間戳（AC-180-07／FR-180-07）；空值忽略原因未記錄（AC-180-08）；/status 未顯示分類器模型（FR-180-08）；--help／docs 未記載該變數（AC-180-10）；互動模式未檢查 denyInsteadOfPrompting（FR-180-05(a)）；錯誤分類不精確且 summarize_args 多位元組截斷可能 panic（FR-180-06）。建議退回原分支補實作後重推，再以 module_lint、cargo check、cargo test 做最終判定。
