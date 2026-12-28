**Task ID:** PR-936-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-329 的 PR #936（swe 分支 `SA-329-swe-20262563`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2205b1fc3b011e78eac21905198b120a3bb9392c
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-936/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-329 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-329-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-936/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-936/PR.part-01.diff | 1404／25 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-936/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-936/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2205b1fc3b011e78eac21905198b120a3bb9392c`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-936-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2205b1fc3b011e78eac21905198b120a3bb9392c
**Review：** PASS

SA-329 所有驗收條件（AC-301-01～10、13～15；11、12 選單項屬 SA-330）與 FR-301-01～10、13 在 `-p` 路徑上均有對應 e2e/單元測試（swe 回報：agent lib 27 passed、agent sa329_ 2 passed、cli sa329_ 17 passed、module_lint OK）。diff 範圍限於 @路徑 功能：新增 mentions 模組（解析、權限、內容、記憶檔、行範圍）、loop_/mention_files.rs 與 loop 接線（expand_mentions、start_user_turn 改 async、read_fence 公開）、CLI typed 旗標傳遞（default.rs、goal_loop.rs、turn_interrupt.rs），以及 docs/usage.md、docs/notes/swe/SA-329.md。無與任務無關改動、無 crates/ 外非 .rs 檔、無備份/暫存檔、無巢狀重複目錄、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源類／策略類路徑（故 PASS 後由 platform 腳本 merge commit 合併，不須使用者在 GitHub 合併）、無憑證。

正確性核對：deny/ask 與 blockReadsOutsideWorkingDirectories 皆經 Access 嚴格過濾，拒絕原因固定為 BLOCKED，不透露檔案是否存在；目錄清單僅列可見名稱；符號連結、256 KB、非 UTF-8 記憶檔皆有防禦；超過模型上下文上限時在寫入會話前即 bail（Prompt is too long，-p 結束碼 1，--continue 可正常對話）；總量讀取累計、超過即停止，不先讀全進記憶體；去重以 (path, lines) 為鍵，子目錄記憶檔以實際路徑去重且會話恢復不重複載入（render_layer marker 與 in_conversation 匹配）。

未做項目（swe 已在 PR 說明與「未做項目與原因」列為未做、由 lead 裁決，非缺陷，不影響 PASS）：AC-301-09 中技能本文／技能參數／工具結果含 @a.txt 的 e2e 測試（管線輸入已測）；stream-json 輸入（ommd 無 --input-format，lead 裁決 4）；互動模式「超過上限時保留輸入文字」（rg 無預填功能，未自行實作，待 lead 決定）。FR-301-11、FR-301-12（選單、respectGitignore）屬 SA-330，SA-329 只做 A 階段（FR-301-01～10、13）。

備註：
- 「模型產生的文字不展開（FR-301-09）」由 CLI 的 typed 旗標控制：-p 與互動輸入為 true，goal 評估後續為 false，agent.run 的低階 API 預設為 false。呼叫端需自行正確傳 typed，建議 PM 在文件註記此預設，避免新進入點誤設為 true 導致模型產生的提示被展開讀檔。
