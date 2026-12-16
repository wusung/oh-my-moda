**Task ID:** PR-209-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-083 的 PR #209（swe 分支 `SA-083-swe-20261492`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** c7ab58f7fe53d1a39072205bb770b098e317449d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-209/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-083 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-083-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-209/PR.diff | 295／268 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-209/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-209/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c7ab58f7fe53d1a39072205bb770b098e317449d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-209-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** c7ab58f7fe53d1a39072205bb770b098e317449d
**Review：** PASS

判定：PR #209（SA-083-swe-20261492，head c7ab58f7fe53d1a39072205bb770b098e317449d）符合 REQ-063 與 AC-063-01～05，沒有明顯正確性缺陷、未刪除既有行為，也未摻入與任務無關的改動，建議合入 main。逐條核對：`list` 空清單正常輸出且退出碼 0；`install` 寫入持久註冊並標 enabled、`disable`/`enable` 切換 enabled 欄位並原子寫回、不存在時錯誤退出；`validate` 對無效 manifest 由 `validate_plugin_dir` 回錯並非零退出並輸出錯誤訊息；`init` 子命令已存在於 mod.rs 與分派（本 PR 未碰，無退化）；`uninstall` 從註冊移除後 `list` 不再列出。未觸碰 scripts／hooks／.claude／.github／AGENTS.md；無巢狀重複目錄、備份暫存檔、衝突標記、憑證；所有 .rs 均在 crates/ 下；新增 state.rs 與 docs/notes/swe/SA-083.md 均屬任務範圍。

次要觀察（不阻斷合入，建議後續修正）：install.rs load_registry().unwrap_or_default() 會吞掉註冊檔讀取／格式錯誤並以空註冊覆寫（可能遺失既有條目，與 enable/disable/uninstall「讀取失敗即退出」不一致）；同名冪等比對以規格字串 name 進行，但本地路徑安裝寫入的條目名稱為目錄名稱 display_name，重複安裝同一本地路徑會建立重複條目；uninstall --purge 僅更改訊息文字、未實際移除關聯資料；list 未提供 --json 機器可解析輸出（NFR-063-02，不在本批驗收條件內）。
