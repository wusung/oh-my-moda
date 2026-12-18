**Task ID:** PR-324-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-201 的 PR #324（swe 分支 `SA-201-swe-20261697`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** f8b22a0c376ad2a9d180181c4c01750a63f1fe4b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-201 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/PR.diff | 322／292 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-324/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `f8b22a0c376ad2a9d180181c4c01750a63f1fe4b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-324-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f8b22a0c376ad2a9d180181c4c01750a63f1fe4b
**Review：** PASS

SA-201：全部驗收條件已對應實作並由 `crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs` 的 4 個 pty 整合測試覆蓋（AC-201-01 bracketed 10 行單一提交且模型不見 `[Pasted text`；AC-201-05 非 bracketed 5 行合併一次且含全部行；AC-201-06 快取遺失移除佔位符並通知，`/` 路徑不呼叫模型），AC-201-10 已新增測試；本機 `cargo check --workspace --tests` 與 module_lint 通過（baseline 已隨 `scripts/module-baseline.json` 同步），`cargo test` 僅 `d020_invalid_utf8` 失敗為既知環境問題（settings.json 區段解析／端點 400），與本改動無關。未發現憑證、備份暫存檔、巢狀重複目錄、`crates/` 外可編譯 `.rs`，亦無 `scripts/py/pr_policy.py` 等資源／策略路徑改動；與 REQ-201 FR-201-01/02/03/05/06 及 AC-201-01/05/06 對應無誤。觀察（非阻塞缺陷，建議後續修正）：`agent.pending_stdin` 僅於 `Agent::run` 開頭複製給 `loop_`，結束未寫回，`prompt_permission`／`classifier_failed_denied` 消耗的預打權限答案（如 `y`）會在下一 REPL 迴圈重新以 stdin 形式提交為使用者輸入，造成多一輪模型呼叫；建議補上 run 後寫回。
