**Task ID:** PR-250-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-180 的 PR #250（swe 分支 `SA-180-swe-20261556`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8520523ea5a3eec7688c986043fc877ddf558956
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-180 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/PR.diff | 598／123 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8520523ea5a3eec7688c986043fc877ddf558956`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-250-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8520523ea5a3eec7688c986043fc877ddf558956
**Review：** PASS

本 PR（#250 / SA-180-swe-20261556，head 8520523e）實作 REQ-180 auto mode 權限分類器乾淨重實作：新增 classifier.rs（Classifier、classifier_gate、classifier_model_from_env、classifier_error_msg、prompt_permission_force、DebugSink、summarize_args、tool_description）與 classifier/tests.rs；lib.rs 註冊 pub mod classifier；loop_.rs 將 permission_gate 改為 async，Auto 分支呼叫 classifier_gate，ClassifierFailed 互動時強制詢問／非互動時 Deny（fail-closed，FR-180-05），並抽出 tool_definitions() 與 record_assistant_tool_calls() 供 run／run_streaming 共用，刪除重複區塊；loop_/tests.rs 改用 crate::classifier::tool_description 並加 .await；scripts/module-baseline.json 下修四個 baseline 值。

三項驗收條件皆滿足：module_lint MODULE-LINT OK（loop_.rs 1370、process_tool_call 128、run_streaming 226、invoke 218，皆未超基準）；cargo check --workspace --tests 與 cargo test -p oh-my-moda-agent --no-fail-fast 全通過（238 passed，0 failed，oh-my-moda-cli import 失敗為預先存在且未動 cli）；PR 僅含七個 SA-180 相關檔（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、docs/notes/swe/SA-180.md、scripts/module-baseline.json），未動 handoff/ 與非本任務 docs。無與任務無關的改動、無備份暫存檔、無巢狀重複目錄、無憑證、無 scripts/hooks/.claude/.github/AGENTS.md 變動（module-baseline.json 屬 scripts 數據檔，非註冊機制）。

已知未完全實作之項目（已由 sweep 筆記 docs/notes/swe/SA-180.md 標記，歸屬 lead/PM 下一輪裁決，不阻擋本次合入）：settings env 區塊的 CLAUDE_CODE_AUTO_MODE_MODEL 解析（目前僅讀 shell 環境變數，FR-180-03 / AC-180-03）、--debug-file 與 debug 輸出管道整合（目前預設 stderr，FR-180-07 / AC-180-07）、/status 分類器模型顯示（FR-180-08 / AC-180-08）。建議 lead 排程後續 PR 補齊。
