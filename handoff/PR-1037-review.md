**Task ID:** PR-1037-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-182 的 PR #1037（swe 分支 `SA-182-swe-20262693`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 50145eec326de7ca1cb2bffb238509b77e9c9e12
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1037/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-182 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-182-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1037/PR.diff | 1059／28 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1037/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1037/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `50145eec326de7ca1cb2bffb238509b77e9c9e12`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1037-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 50145eec326de7ca1cb2bffb238509b77e9c9e12
**Review：** PASS

SA-182 三項變更均已實作並對應驗收條件：Bash 讀取觸發 path-scoped 規則（`shell_reads.rs` 正面列舉，`rule_files.rs`／`tool_call.rs` 在 Bash 結束碼為 0 後附上規則、`claude_md.rs` 與 `rules.rs` 套用 `claudeMdExcludes`、`--add-dir` 僅在環境變數為真時載入並以同一 `rules::load` 走連結範圍與循環檢查）。AC-182-05／AC-182-10／AC-182-14 的 cli 整合測試（`sa182_rules.rs`、`sa182_rules_batch2.rs`）與 config 單元測試已覆蓋觸發／不觸發／複合命令／會話目錄／去重上限／debug 行／各設定層排除／連結路徑與目標排除／safe-mode／--bare 不變。CI 在 head 50145eec3 五組皆顯示 0 失敗（oh-my-moda-config --lib 1187、oh-my-moda-agent --lib 1368、cli sa182_ 23、sa349_ 7、d015 5），未以測試失敗作為 FAIL 理由。自動檢查確認：無 scripts／hooks／.claude／.github／AGENTS.md 改動，無備份暫存檔、巢狀重複目錄、衝突標記、憑證，所有 .rs 均在 crates/ 內。

**備註：**
- claudeMdExcludes 將所有設定層清單合併後統一比對，未針對 managed 層 CLAUDE.md 單獨保護「不可排除」（REQ-182 FR-182-10 文字要求），無對應測試；列為設計取捨，不列為 FAIL。
- `sed -n -E 1p f` 會觸發規則注入，符合 FR-182-04 表格（`-n` 可加 `-E`），未列於 AC-182-05 不觸發案例，實作與規格一致。
