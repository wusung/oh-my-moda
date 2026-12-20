**Task ID:** PR-484-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-052 的 PR #484（swe 分支 `D-052-swe-20261948`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 02cc19500f0c50dc0bd89b5d05faa7b9dcf3e9d6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-484/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-052 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-052-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-484/PR.diff | 783／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-484/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-484/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `02cc19500f0c50dc0bd89b5d05faa7b9dcf3e9d6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-484-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 02cc19500f0c50dc0bd89b5d05faa7b9dcf3e9d6
**Review：** PASS

D-052（backlog 第 356 列修正範圍）逐項核對結果：resolve_mcp_config 在非 strict 模式合併 local（~/.ommd.json projects.<cwd>）／project（.mcp.json）／user scope，位置沿用 D-053；同名時 local > project > user，--mcp-config 再覆蓋（merge_flag 用 extend）；--strict-mcp-config 直接回傳旗標設定，不讀任何 scope；deniedMcpServers 對三個 scope 都生效，被隱藏或被 local 蓋掉的 project server 不詢問；.mcp.json 核准順序為 disabled > enableAll／enabled > 條目上的 approved／rejected。互動模式（無子命令、非 -p、stdin 是 TTY）逐一詢問並寫回 .mcp.json，空白或其他輸入視為不使用；EOF 不寫回。-p 不詢問、不載入，只印一行提示；子命令不印。reset-project-choices 一併清除 rejected。app.rs:338 在每次執行只 resolve 一次，default.rs 移除的是會蓋掉參數的重複呼叫，不影響行為。測試涵蓋 (a)～(e) 端到端與決策／寫回單元測試，PR 說明附舊碼 5/5 FAIL 證據。scripts/module-baseline.json 只把基準往下修（default.rs::run 287→286、loop_.rs 1278→1269），是更嚴的 ratchet，沒有改腳本邏輯，不算越界。沒有 unwrap 在使用者輸入上、沒有吞錯（scope 讀取失敗與寫回失敗都印 stderr，子命令模式例外是刻意靜默）、沒有備份檔或憑證。非阻擋觀察：[a] 只把本次待核准的條目寫成 approved，不像 CC 寫 enableAllProjectMcpServers，之後 .mcp.json 新增的 server 仍會再詢問；這是保守的做法，可接受。
