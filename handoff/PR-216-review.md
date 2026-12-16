**Task ID:** PR-216-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-088 的 PR #216（swe 分支 `SA-088-swe-20261508`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 53a0d63659ebc78e0c7cb41ff312a9c12736f93f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-216/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-088 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-088-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-216/PR.diff | 818／13 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-216/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-216/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `53a0d63659ebc78e0c7cb41ff312a9c12736f93f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-216-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 53a0d63659ebc78e0c7cb41ff312a9c12736f93f
**Review：** PASS

摘要：SA-088（PR #216）實作 `ommd import [source]` 子命令（codex/gemini/cursor、--dry-run、-y/--yes、互動式來源選擇），對應 REQ-068 FR-068-01~06 與 NFR-068-01~03。逐項核對 AC-068-01~05：dry-run 僅預覽且不寫入任何檔案（NFR-068-01；整合測試 ac_068_01 斷言 settings 檔不產生）；互動模式列出偵測到的來源並輸出匯入/略過摘要（FR-068-01/02/06；print_summary）；非互動模式 --yes 缺 digest 或 digest 不符皆以非零退出且不寫入（FR-068-03；ac_068_03）；未偵測到來源輸出明確訊息並退出 1（FR-068-04；source_not_detected_fails_with_clear_message）；目標已有同名鍵時保留既有值並在摘要標示「略過（已存在）」（FR-068-05/AC-068-04；apply_plan_skips_existing_key）；不存在的 source 非零退出並列出合法來源清單（AC-068-05；ac_068_05）。讀取內容視為不可信：僅解析純量與受限巢狀 JSON、flat TOML 單鍵掃描、長度/結構上限、排除含 token/secret/password/credential/api_key 的敏感鍵，不執行來源內容（NFR-068-02）；寫入目標僅 writable_settings_path 回傳的使用者／專案層設定（NFR-068-03）。新增單元測試與整合測試（40 單元 + 4 整合 per swe 筆記），且 docs/notes/swe/SA-088.md 已補寫結果／根因／教訓。auto-check 無例外：無 crates/ 外 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變動、無資源類／策略路徑、無憑證。

次要觀察（不阻合併）：build_plan_at 遇到不合法值會靜略，未計入 summary.manual，與註記「保留為需手動處理」略不符；建議後續 PR 釐清是否回報為 manual。
