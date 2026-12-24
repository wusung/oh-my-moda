**Task ID:** PR-255-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-083 的 PR #255（swe 分支 `SA-083-swe-20261564`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5affb11b8727e2c9b183e20f1c80619ef869ab3d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-255/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-083 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-083-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-255/PR.diff | 181／143 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-255/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-255/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `5affb11b8727e2c9b183e20f1c80619ef869ab3d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-255-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5affb11b8727e2c9b183e20f1c80619ef869ab3d
**Review：** PASS

判定摘要：PR #255（SA-083-swe-20261564，head 5affb11b）僅動 plugin 指令族三個命令（validate/init/uninstall，new 改為委派 init）與 args.rs 參數定義，另更新 SA-083 驗收腳本與 swe 筆記；符合 REQ-063 驗收條件：
- AC-063-03：validate 接受 <path>；檔案路徑做 JSON 語法解析，失敗輸出 line/column 錯誤位置並 exit 1；目錄路徑委派既有 validate_plugin_dir；不存在回 NOT_FOUND exit 1（acceptance 步驟 3 已斷言）。
- AC-063-04：`init <name>` 以位置參數 <name>、`--directory` 為選項，符合 `[options] <name>`；預設於 ~/.claude/skills/<name>/ 建立並寫入合法 plugin.json manifest（步驟 4 已斷言）。
- AC-063-05：uninstall 移除註冊並同步刪除 ~/.claude/skills/<plugin> 技能目錄（步驟 5 已斷言）。
- AC-063-01/02：list/install/disable/enable 未於本 PR 動過；查詢鍵與註冊鍵統一已於 PR #209/#249 併入本 tree（見 SA-083.md 筆記），本 PR 不回溯修。
CI 阻擋點（shellcheck SC1073/SC1072，SA-083.sh 訊息字串內反引號 `init <name>`）已移除；merge-platform 回報本機 shellcheck EXIT=0、bash -n、cargo check --workspace --tests、module_lint OK 204（僅 SHRINK 非違規）、build-test 與 clippy 在此 head 已通過。
自動檢查：無巢狀重複目錄、無備份／暫存檔、無衝突標記、無憑證、未碰 scripts／hooks／.claude／.github／AGENTS.md，所有 .rs 位於 crates/，可編譯。

小觀察（不列為缺陷，不阻合）：SA-083.sh 步驟 4 的 ok/ng 訊息仍寫「--name」，與新的位置參數用法不符；uninstall 非 purge 路徑的訊息寫「技能目錄尚保留於磁碟」，實際已移除。建議以 follow-up 改訊文。
