**Task ID:** PR-154-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-255 的 PR #154（swe 分支 `SA-255-swe-20261385`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a82c886119db371ce131477750550d7142b35dae
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-154/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-255 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-255-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-154/PR.diff | 183／59 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-154/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-154/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a82c886119db371ce131477750550d7142b35dae`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-154-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a82c886119db371ce131477750550d7142b35dae
**Review：** PASS

判定摘要：SA-255（PR #154，head a82c886119db371ce131477750550d7142b35dae）與 REQ-249 的 FR-249-01～05 及 AC-249-01～05 逐一核對皆符合：(1) 版本號與 `Type /help for available commands.` 純文字行保留且於歡迎框前印出（welcome box 移至 agent 建立後，版本/help 行位置不變）；(2) 歡迎框標題為 `Welcome to oh my jet!`（`PRODUCT_NAME` 常數），不含 `Claude Code`；(3) 每列以 `console::measure_text_width` 補齊／以 `…` 截斷至固定 58 欄，左右邊框寬度一致（INNER_WIDTH=58，規則線 INNER_WIDTH+2），CJK 寬字元正確，非 UTF-8 locale 退回 ASCII 框線；(4) 建議清單為歡迎框下方獨立區塊、可選擇編號、僅於啟動時印一次（原每輪 prompt 前重印之邏輯已刪除；`generate_suggestions("")` 在 `prompt_suggestions` 關閉時回傳 None，故不輸出，旗標語義未變）；(5) TTY 下透過 `prompt_with_footer`（`\n{footer}\r\x1b[1A{prompt}`）使 footer 與 prompt 分列且游標留在 prompt 後，送出後以 `\x1b[2K` 清除 footer 行；stdout 非 TTY 時 footer 獨立一行置於 prompt 上方；stdin 非 TTY 時無輸出（維持 FR-154-12）。`render::bottom_bar` 定義與唯一呼叫者已同步移除，全 repo 無遺留引用。

未發現正確性缺陷、未刪除既有行為、亦無與任務無關的改動、憑證、備份暫存檔或巢狀重複目錄；`scripts/module-baseline.json` 僅同步 `interactive_loop` 行數基線（313→298），與程式碼改動相關。新增 `welcome/tests.rs` 5 項測試涵蓋標題不含 Claude Code、邊框對齊（含 200 字長字串與中文目錄）、ASCII 退化、建議編號與 footer 排版。

已知限制非本 PR 缺陷，無需阻塞合併：NFR-249-03 UI 文字經設定覆寫保留為常數，留待 REBRAND 後續批次；FR-249-06 `--permission-prompts` 與 `--permission-mode` 對齊歸屬 REQ-152，本 PR 未動；啟動前 warning／Session 行由既有 stderr 輸出，本 PR 未變更。上述均已在合併單「未含／已知限制」說明。
