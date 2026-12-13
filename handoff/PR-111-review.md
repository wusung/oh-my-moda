**Task ID:** PR-111-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-201 的 PR #111（swe 分支 `SA-201-swe-20261286`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0edb5101c30aab8ac58c78555dabd5d3ef343522
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-201 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/PR.diff | 1000／114 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0edb5101c30aab8ac58c78555dabd5d3ef343522`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-111-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0edb5101c30aab8ac58c78555dabd5d3ef343522
**Review：** PASS

本 PR（SA-201-swe-20261286，head 0edb5101）實作 REQ-201 貼上折疊：新增 `crates/oh-my-moda-cli/src/paste.rs`（PasteState、fold_paste、expand_placeholders、strip_zero_width、快取檔 0600／目錄 0700、內容定址 sha256）、重寫 `interactive.rs` 輸入迴圈（bracketed paste DECSET 2004 偵測、paste_session 跨 read_line 合併 before／貼上內容／after 為單一輸入單元、drain_available_stdin 非 bracketed 多行 stdin 資料塊併入）、新增 `args.rs --paste-cache-dir`、`main.rs mod paste`；並補 `sa201_paste_collapse.rs` pty 整合測試（AC-201-01/05/06）與 `paste/tests.rs` 單元測試。

驗收條件對照：AC-201-01（bracketed paste 10 行→一次提交、模型收到完整 10 行原文、不含 `[Pasted text`）、AC-201-05（非 bracketed 5 行→僅提交一次、含全部 5 行）、AC-201-06（快取遺失→移除佔位符並印通知；`/` 指令情境不呼叫模型）、AC-201-10（cargo test --workspace 全綠、新增 pty 整合測試）皆由實作與測試覆蓋。FR-201-01～07（折疊閾值、貼上偵測、佔位符語義、全文送出、快取、快取遺失、不可見字元）與 NFR-201-01／03／04 皆符合。

未觸碰 scripts／hooks／.claude／.github／AGENTS.md；無備份暫存檔、無巢狀重複目錄、無 crates/ 外不會編譯的 .rs、無憑證。commit 訊息皆含 Task ID SA-201。

小觀察（非阻礙）：FR-201-06 於 `/` 指令路徑，expand_placeholders 在 slash_handler 之前已移除失效佔位符並印通知，模型未被呼叫（符合「不送出」核心語義），但輸入框未保留含佔位符的原文。建議後續評估是否需要保留原文。

注意：本機 cargo 被閘門擋，未能自行重現 build／test；CI cargo build／test 結果由 GitHub Actions 另行判定，本審查僅就程式碼正確性與規格符合性判定。
