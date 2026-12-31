**Task ID:** PR-1079-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-347 的 PR #1079（swe 分支 `SA-347-swe-20262751`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d18541b3a910b3af3ae55978995df7fd9a1c37bd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1079/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-347 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-347-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1079/PR.diff | 266／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1079/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1079/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d18541b3a910b3af3ae55978995df7fd9a1c37bd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1079-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d18541b3a910b3af3ae55978995df7fd9a1c37bd
**Review：** PASS

SA-347（PR #1079，批次 5c：摘要請求的備援模型略過窗口較小的條目）符合驗收條件。AC-310-24：主要模型不可用且備援清單為小窗口＋同窗口模型時，摘要請求略過小窗口模型，使用同窗口模型，且摘要用量計入會話成本（sa347_compact_fallback.rs 的 summary_skips_smaller_fallback_and_uses_the_same_size 與 summary_usage_of_the_fallback_is_part_of_the_cost）。全部備援皆被略過時等同未設備援模型，回傳主要模型原本錯誤，不出現「all fallback models exhausted」（only_smaller_fallbacks_behave_like_no_fallback）。未回報窗口的模型以 128,000 計算，與自動壓縮一致（unreported_windows_count_as_assumed）。一般請求的備援行為不變：僅 `TurnFallback::for_summary()` 路徑啟用窗口過濾，主請求路徑（loop_.rs:290、streaming.rs:46）仍用 `default()`。

核對：所有摘要請求經單一進入點 `summary_generation`（compact_request.rs:35），已改用 `for_summary()`，互動／`-p`／子代理共用同一實作，符合 NFR-310-03。`drop_smaller_windows`（fallback_window.rs:75）：相等或較大者保留且順序不變、`switch` 回 `None` 的條目保留、空鏈時由 `generate_with_fallback` 的 `chain.is_empty()` 分支回傳 primary 原始錯誤（generate.rs:234）。自動檢查確認無 crates/ 外 .rs、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無憑證。

備註：
- 判定依 PR 頭號 d18541b3a 記載的執行結果（--lib 1627、sa347_ 86、d330_ 27、d106_ 6、subagent 101 等）；本審查為唯讀，未自行執行 cargo test，未獨立驗證各 CI run 編號。
- docs/usage.md 標註「v0.12.0 起，尚未出版」，與 docs/notes/swe/SA-347.md 一致；出版時間表異動由使用者／PM 調整文件，不阻礙合入。
