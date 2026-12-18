**Task ID:** PR-313-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-098 的 PR #313（swe 分支 `SA-098-swe-20261690`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4bc034ca97ae51288f030b41edb5680b3f9afd89
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-313/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-098 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-098-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-313/PR.diff | 616／16 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-313/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-313/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4bc034ca97ae51288f030b41edb5680b3f9afd89`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-313-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 4bc034ca97ae51288f030b41edb5680b3f9afd89
**Review：** PASS

判定依據：PR #313（head 4bc034ca9）共改動 8 檔（+616/−16），與 files.txt 一致；皆屬 SA-098 Keybindings 實作（REQ-078），無與任務無關改動、無 scripts/hooks 變更、無備份暫存檔、無巢狀重複目錄、無 crates/ 以外的 .rs、無憑證。與 main 的衝突已於 worktree 以 `git merge main` 解決（非 rebase），app.rs `remote_control_suffix` 僅做行為等值重組，settings.rs 回到基準 1529 行，未引入 module_lint 新違規。

REQ-078 對照：`~/.claude/keybindings.json` 模型與 `$schema`/`$docs`（FR-078-01）；`/keybindings` 指令建立或開啟檔案（FR-078-02）；全部 KNOWN_CONTEXTS 與 `namespace:action` 及 `command:<name>` 動作（FR-078-03）；`null` 解除綁定（FR-078-04）；保留鍵 `ctrl+c/d/m/[/i/h`、`caps_lock` 拒絕並回報警告、不寫入索引（FR-078-05）；語法/語義錯誤僅略過該 binding，檔案不失效，lenient 載入不阻止啟動（FR-078-06、NFR-078-02）；chords 以空白分段解析（FR-078-07）；O(1) 雜湊索引（NFR-078-01）。meta 修飾鍵歸入 cmd，使 meta+x 與 cmd+x 等价；`ctrl+ k` 解析為 chord 並警告，`ctl+k` 忽略並警告，均與 AC-078-04/05/06 一致，且對應單元測試皆通過。

本地驗證（CI 為最終判定）：cargo check --workspace --tests 通過、cargo test --workspace --no-fail-fast 0 失敗、`python3 -I scripts/py/module_lint.py` exit 0。判定 PASS，可合入 main。
