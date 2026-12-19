**Task ID:** PR-250-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-180 的 PR #250（swe 分支 `SA-180-swe-20261556`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b794924f90aa85d32168fbc55f6ed9522299558e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-180 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/PR.diff | 758／125 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `b794924f90aa85d32168fbc55f6ed9522299558e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-250-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b794924f90aa85d32168fbc55f6ed9522299558e
**Review：** PASS

本 PR #250（SA-180-swe-20261556，head b794924f）僅異動 7 個 SA-180 實作檔（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs）＋docs/notes/swe/SA-180.md＋scripts/module-baseline.json，未碰非本任務 handoff/ 與 docs，符合驗收條件「git diff <merge-base> 僅含本任務檔」。

REQ-180 核心需求在 7 個允許檔內皆已實作：任意 moda 模型皆可為分類器（無 Claude 白名單，FR-180-01）；未指定時退回 session 主模型（FR-180-02）；分類器失敗 fail-closed，互動時強制詢問、非 TTY/非互動拒絕（FR-180-05）；失敗訊息含模型名稱、失敗類別與指引（FR-180-06）；debug log 寫入 classifier_request_started、model=、判定結果行與耗時，不含機密參數（FR-180-07、NFR-180-04）；分類器請求與主對話隔離（FR-180-09）。

新增 classifier/tests.rs 10 個單元測試（HTTP 404→ModelNotFound、5xx→ServiceUnavailable、其他 HTTP→Other、非 HTTP→Other、多位元組字串截斷不 panic、classify_text allow/deny/ambiguous、summarize_args 僅保留鍵名），本機 cargo test -p oh-my-moda-agent classifier 10/10 通過；cargo check --workspace --tests EXIT=0（僅 oh-my-moda-cli 預先存在警告）；module_lint MODULE-LINT OK（baseline 已下修 loop_.rs、loop_/tests.rs、process_tool_call、run、run_streaming、settings.rs，CI 仍為最終判定）。

已知未完成項（settings env 區塊 CLAUDE_CODE_AUTO_MODE_MODEL 與 shell＞settings 優先序、--debug-file 接線、/status 分類器模型顯示、--help／docs 記載、互動模式 denyInsteadOfPrompting）已在 docs/notes/swe/SA-180.md 明確標記為待 lead／PM 裁決，且因驗收條件限制 PR diff 僅含 7 個實作檔，不列為本 PR 缺陷。
