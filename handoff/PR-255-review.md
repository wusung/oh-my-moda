**Task ID:** PR-255-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-083 的 PR #255（swe 分支 `SA-083-swe-20261564`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 65e9d7529c9336bf768b64320e67adea4091ab8f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-255/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-083 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-083-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-255/PR.diff | 170／143 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-255/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-255/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `65e9d7529c9336bf768b64320e67adea4091ab8f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-255-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 65e9d7529c9336bf768b64320e67adea4091ab8f
**Review：** PASS

SA-083 實作與 REQ-063 五項驗收條件一致：
- AC-063-01：未動 list，保留退碼 0 與空清單正常輸出。
- AC-063-02：install/disable/enable 簽名未變更；同名狀態機由 state::find_plugin 共用查詢鍵，與 install 註冊鍵 display_name 一致（PR #209／#249 已於此 tree 統一）。
- AC-063-03：validate 改以 <path> 位置參數；檔案路徑以 serde_json 解析，失敗輸出語法錯誤的 line 與 column，並以非零退碼結束；目錄路徑保留既有 validate_plugin_dir 行為；不存在路徑退碼 1。
- AC-063-04：init 改為 `init <name>` 位置參數，預設於 ~/.claude/skills/<name>/ 建立目錄並寫入合法 plugin.json manifest（SKILL.md 保留）。
- AC-063-05：uninstall 在移除註冊同時清理 ~/.claude/skills/<name> 技能目錄；之後 list 不再列出。
- new 為 init 別名，不再維護獨立 scaffold 邏輯；args/mod 子命令呼叫已相應調整。
未動 scripts／hooks／.claude／.github／AGENTS.md；無備份／暫存檔、巢狀重複目錄、crates/ 外的 .rs、憑證。cargo check/clippy 與 module_lint 已於合併單報告通過；cargo test 僅 3 個與本任務無關的既存失敗，不在本輪修正範圍。tests/acceptance/SA-083.sh 已同步新介面（`init <name>`；install 本地路徑後 uninstall，並驗證 list 不再列出且目錄被移除）。
