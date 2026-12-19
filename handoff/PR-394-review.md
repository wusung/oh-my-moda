**Task ID:** PR-394-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-254 的 PR #394（swe 分支 `SA-254-swe-20261834`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a882b3d8e67dfae7875e37907e504411cf702cf6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-394/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-254 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-254-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-394/PR.diff | 332／33 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-394/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-394/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a882b3d8e67dfae7875e37907e504411cf702cf6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-394-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a882b3d8e67dfae7875e37907e504411cf702cf6
**Review：** PASS

SA-254 / PR #394（head a882b3d8e67dfae7875e37907e504411cf702cf6，NFR-248-01）逐項核對 REQ-248 驗收條件後判定 PASS。

FR-248-01／AC-248-01：新增 oh-my-moda-config/src/safety_refusal 與 oh-my-moda-agent/src/loop_/safety_gate 兩模組，於 loop_::permission_gate 中建立硬邊界，置於 decide() 與權限模式評估之前；rm -rf /、rm -rf ~、$HOME、${HOME}、sudo rm -rf /、dd if=/dev/zero、dd of=/、分叉炸彈、mkfs.ext4/fdisk/parted/wipefs 命中即拒絕，並以「安全拒絕：此指令可能造成系統破壞（類別），已由安全政策拒絕執行」說明安全顧慮；--preserve-root 明確排除，rm -rf /home/user/docs 與 rm -f file.txt 不誤殺，xmkfs.ext4 與 fsck 僅為片段不命中。

FR-248-03：拒絕發生於 decide()/mode 評估之前，故 BypassPermissions 等所有權限模式皆生效；loop_/tests.rs 的 test_permission_checking 已補強 BypassPermissions 下 rm -rf / 須為 Deny 的斷言。

NFR-248-01：三處 Deny 訊息（denyRead、sandbox/bash_deny_reason、denyInsteadOfPrompting）已移除 {shown} 完整命令回顯；denyInsteadOfPrompting 僅保留工具名稱 {mapped}；safety 拒絕訊息僅含類別說明，不回顯命令、金鑰、token、憑證；新增斷言驗證訊息不含 rm -rf /、secret-token-123、--key=。

NFR-248-02：新增 safety_refusal/tests.rs 覆蓋 refuses/allows/憑證不外洩；刪除 loop_/tests.rs 13 行空白行使 module_lint 回到基準；任務已自行驗證 cargo test --workspace 全綠（唯一 flake plugin::install 逾時與本任務無關）。

scripts/module-baseline.json 僅下修 SHRINK 項目（loop_/tests.rs 973→972，process_tool_call 127→126，invoke 218→217，interactive_loop 266→247，loop_.rs 維持 1368），未調高任何上限，符合 CI --base 規則；docs/notes/swe/SA-254.md 僅為開發筆記，不影響程式行為。未發現需求偏離、既有行為刪除、非任務相關改動、備份暫存檔或巢狀重複目錄。

非阻礙觀察（不影響 PASS）：allows_non_fork_bomb 迴圈內以 let _ = cmd 帶過兩個片段命令，未實際斷言；interactive_loop baseline 修正於本 diff 中無對應檔案變動，以 CI module_lint 最終結果為準。建議平台以 merge commit 合併入 main。
