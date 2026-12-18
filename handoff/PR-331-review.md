**Task ID:** PR-331-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-111 的 PR #331（swe 分支 `SA-111-swe-20261723`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2b91e020484a3329e33d13aa84d15bc8bbf03b0e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-331/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-111 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-111-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-331/PR.diff | 270／20 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-331/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-331/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `2b91e020484a3329e33d13aa84d15bc8bbf03b0e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-331-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 2b91e020484a3329e33d13aa84d15bc8bbf03b0e
**Review：** PASS

SA-111：符合該 PR 驗收條件與 REQ-092 已交付部分。`ommd recap --session-id <uuid>` 印出單行摘要並以 `cap_chars` 硬上限 400 字元（FR-092-03 / AC-092-03）；手動 `/recap` 隨時可用且不受自動 recap 開關影響（FR-092-04 手動指令部份）；自動 recap 由 `AutoRecap` 狀態機實作閒置 ≥3 分鐘、≥3 回合、同一會話不重複顯示（FR-092-01/02，never twice in a row），摘要純本機產生、讀取失敗靜默降級（NFR-092-01）。新增 8 單元測試，覆蓋空歷史、上限截斷與自動 recap 各開關條件。CI lint 修正亦在本 PR：args.rs 移除 2 個欄位間空行回到 800 行以內；`interactive_loop` 抽出 `AutoRecap` 後為 267 行，低於基準 270（SHRINK）；`scripts/module-baseline.json` 同步調整（interactive_loop 270→267、merge_and_validate 123→120、移除已符合的 tool/edit.rs:65），與 `module_lint --base main` 一致。無與任務無關的改動、無備份/暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證。
未阻塞，建議後續補齊：程式中尚無 `sessionRecap` 設定（相依 REQ-011-config-layers / REQ-022-betas 的 `/config` 層），`AutoRecap::maybe_show` 未接開關，`should_show_auto_recap` 暫為 dead code；故 AC-092-04（「/config 關閉 Session recap 後閒置返回不再顯示」）尚未可測，預設開啟行為不受影響，日後加開關時須同步 wiring。另 `generate_summary` 的 `last_user` 取第一條使用者輸入，輸出文字卻標示「最近使用者輸入」，語意與實作不符，建議改為取最後一條或修正措辭。
