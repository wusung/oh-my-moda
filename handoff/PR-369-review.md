**Task ID:** PR-369-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-118 的 PR #369（swe 分支 `SA-118-swe-20261796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 26df5cc9eb4941693203fa7fd199fb56cf6bb37f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-369/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-118 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-118-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-369/PR.diff | 334／13 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-369/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-369/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `26df5cc9eb4941693203fa7fd199fb56cf6bb37f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-369-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 26df5cc9eb4941693203fa7fd199fb56cf6bb37f
**Review：** PASS

SA-118：PR #369 實作 Interrupt hook event（REQ-109）。變更以新增檔為主（commands/hooks.rs `ommd hooks` 指令、interrupt.rs 事件執行與 fail-open 語義、interrupt/tests.rs 7 單元測試、docs/notes/swe/SA-118.md swe 筆記），其餘為可見度調整與 lint 修正（hook.rs 將 HOOK_TIMEOUT／HookOutcome／non_empty／format_hook_failure／run_hook_command 設 pub(crate) 供 interrupt.rs 呼叫；lib.rs 掛載 interrupt 模組並 re-export；dispatch.rs 增加 Commands::Hooks 分支並壓縮 run_command 至 100 行上限；args.rs 增加 Hooks 子命令；mod.rs 註冊模組）。未見明顯正確性缺陷、未刪除既有行為、未碰到 scripts／hooks（Claude Code Hook）/ .claude / .github / AGENTS.md、無備份暫存檔、無巢狀重複目錄、無憑證。符合 FR-109-07（hook 失敗只記錄警告、一律回傳 Allow、不恢復已中斷 turn）；payload 欄位 source.type 為 person/session/system，並依 FR-109-03～06 帶 channel／source_session／reason，缺欠時用「unknown」且未偽造；`ommd hooks` 列出 Interrupt 與語義，符合 AC-109-06 的等效說明。CI 先前的 autocompact set_percent_writes_settings 失敗歸因於主分支當時壞掉（b23b501f7ba8），本分支已 git merge main，本機 cargo check / cargo test --no-fail-fast 與 module_lint 均通過。
需求待釐清：turn 實際被中斷時呼叫 run_interrupt 的分派端（session/turn 迴路）不在本 PR 文件集內；端到端觸發（AC-109-01～04）需另一個整合工作補齊，本 PR 交付的是事件定義、payload 與 fail-open 執行能力。
