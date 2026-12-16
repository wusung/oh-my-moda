**Task ID:** PR-111-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-201 的 PR #111（swe 分支 `SA-201-swe-20261286`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c8cc6468495f9aaa9915ebaf421870959c08b22b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-201 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/PR.diff | 1099／116 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-111/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c8cc6468495f9aaa9915ebaf421870959c08b22b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-111-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** c8cc6468495f9aaa9915ebaf421870959c08b22b
**Review：** PASS

SA-201（PR #111，REQ-201 貼上折疊）僅修 lint 閘門與貼上折疊實作，未改變貼上折疊行為；head c8cc6468495f9aaa9915ebaf421870959c08b22b 已合併 main，與 main 無衝突。核對結果：
1. args.rs 791 行 ≤ 800 門檻；main.rs 250→248 行 ≤ 基準 249；scripts/module-baseline.json 僅下修（main.rs 249→248、interactive_loop 298→289），未上修任何基準，與本輪 lint 修正同屬任務。
2. REQ-201 逐條核對皆符合：800 字元／3 行折疊門檻、`[Pasted text #N +M lines]` 佔位格式、`~/.moda/paste-cache`（目錄 0700、檔案 0600）、僅於互動 TTY 啟用 bracketed paste（DECSET 2004）並於 /exit／/quit／EOF 復原、before／折疊佔位符／after 合併為單一輸入單元（AC-201-03）、非 bracketed ≥2 換行視為一次貼上（AC-201-05）、提交前移除零寬字元（FR-201-07）、快取遺失時印出 notice 並移除佔位符（FR-201-06）、`/` 指令夾帶遺失佔位符時不呼叫模型（AC-201-06 斜線路徑）。新增 paste.rs、paste/tests.rs 與 sa201_paste_collapse.rs（AC-201-01/03/05/06，4 測試）。
3. 無明顯正確性缺陷：無使用者輸入上的 panic/unwrap，無錯誤被靜默吞掉（快取目錄／檔案建立與權限失敗皆印 notice），未刪除既有 /model／/resume／/exit／slash 行為；無與任務無關的改動（docs/notes/swe/SA-201.md 為本輪 swe 筆記）、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無憑證。

判定 PASS，platform 可以 merge commit 併入 main；CI build/test/lint 之最終判定以平台腳本另行執行為準。
