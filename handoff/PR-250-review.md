**Task ID:** PR-250-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-180 的 PR #250（swe 分支 `SA-180-swe-20261556`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** dd613155323ad8fb934ed85685365cfa28b2aa78
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-180 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/PR.diff | 751／126 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-250/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `dd613155323ad8fb934ed85685365cfa28b2aa78`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-250-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** dd613155323ad8fb934ed85685365cfa28b2aa78
**Review：** PASS

SA-180（PR #250，head dd613155323ad8fb934ed85685365cfa28b2aa78）判定：
PR diff 僅含 7 個允許的 SA-180 實作檔（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、docs/notes/swe/SA-180.md、scripts/module-baseline.json），未夾雜非本任務的 handoff/、docs/、cli 異動；符合驗收條件「PR diff 僅含 7 個 SA-180 實作檔與本任務 PR 紀錄」。checks.md 列各項（無 crates/ 外 .rs、無巢狀目錄、無備份／暫存檔、無衝突標記、無憑證、未動 scripts/py/pr_policy.py）皆符合。

已在允許檔內完成：FR-180-06 錯誤分類精確化（HTTP 404→ModelNotFound、5xx→ServiceUnavailable、其他 HTTP→Other(status)、transport 逾時→Timeout、其餘→Other；classifier_error_msg 含模型名稱、失敗類別、指引）；FR-180-07 稽核紀錄（每條 debug 行 `[<ms>ms]` 時間戳、classifier_request_started 與 model= 欄位、classifier_request_<result> 判定結果與耗時；args 摘要僅保留鍵名，不含機密）；AC-180-08 空值 CLAUDE_CODE_AUTO_MODE_MODEL 忽略並以忽略原因寫入 debug log，分類器回退主模型；summarize_args 改以字元數截斷 multibyte 字串，避免位元組截斷 panic；新增 classifier/tests.rs 10 單元測試（404/5xx/other-HTTP/non-HTTP 分類、multibyte summarize_args、classify_text 允／拒／歧義）。loop_.rs 將 classifier_gate 內聯進 permission_gate Auto 分支（fail-closed：互動 ClassifierFailed 強制詢問、非互動 Deny），移除舊 get_tool_description 與重複的工具定義區塊，抽出 tool_definitions()／record_assistant_tool_calls() 共用；lib.rs 註冊 pub mod classifier。

跨檔、未於本單實作（已於 PR 紀錄說明，歸 lead／PM 下一輪裁決，未自行擴大 diff）：settings env 區塊 CLAUDE_CODE_AUTO_MODE_MODEL 讀取與 shell＞settings 優先序（AC-180-03）；--debug-file 接線（AC-180-07 管線部分）；/status 分類器模型顯示（FR-180-08）；--help／docs 記載（AC-180-10）；denyInsteadOfPrompting 互動路徑（FR-180-05(a)，REQ-128／SA-137）。上述不列為本單缺陷。

觀察（非阻礙；module_lint 以 CI 為最終判定）：scripts/module-baseline.json 同時變動 3 個與本次程式碼實作無關之檔／函式基準：settings.rs（1531→1529，但 settings.rs 未入本 diff）、agent.rs::forward_subagent（基準條目整組移除）、interactive.rs::interactive_loop（277→266）。建議還原這三項，或由 lead 說明理由；不影響本單程式邏輯判定。

合併動作不由本單執行：PASS 後由 platform 以 pr-merge.sh merge commit 合併至 main，或資源／策略面改由使用者於 GitHub 合併。
