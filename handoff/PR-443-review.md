**Task ID:** PR-443-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-176 的 PR #443（swe 分支 `SA-176-swe-20261904`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 4d949dccbefba9a0ee45f69c6f0226b5c3f41fc8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-443/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-176 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-176-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-443/PR.diff | 262／24 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-443/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-443/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `4d949dccbefba9a0ee45f69c6f0226b5c3f41fc8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-443-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 4d949dccbefba9a0ee45f69c6f0226b5c3f41fc8
**Review：** PASS

SA-176 Redo 逐條對應 QA 退回項 #1／#5／#10／#11／#13，改動對得上。改動一：sessions 目錄不再只認 UUID 檔名，改為要求 record 可解析，而且 record 內的 `id` 必須等於檔名主幹，用這條防護避免刪到非 session 的 JSON；AC-176-01 本來就寫 `<id>.json`，與 QA 腳本用的資料一致。改動二：孤兒逐字稿排除 `.` 開頭的隱藏檔。改動三：plans 目錄只有預設的 `~/.moda/plans`（以 `plans_dir("")` 比對）不限 session-id 形式，自訂 plansDirectory 仍只認 UUID；ommd 自己建立的 plan 檔名一律是 UUID，所以仍符合 FR-176-12「自訂路徑不豁免」。比對失敗時會落到只認 UUID 的路徑，偏保守、安全。改動四：`run_command` 是 app.rs 所有路徑的共同出口，結束前最多等 2 秒讓 sweep 收尾，啟動本身仍不等待，符合 FR-176-03；未啟動 sweep 時直接返回，逾時就放棄等待，不影響 exit code，也不寫 stdout。`is_plan_file` 改成 `#[cfg(test)]` 後只剩測試在用，不影響正式編譯。單元測試改動已核對：`unrelated_files_untouched` 把 `x.messages.jsonl` 換成 `.x.messages.jsonl`，因為非隱藏的舊孤兒依新規則本來就該刪，屬預期的行為調整。新增的整合測試走真實 `--settings … session list` 路徑，使用 QA 的 id 形式。沒有 unwrap 用在使用者輸入、沒有吞掉應回報的錯誤，也沒有無關改動、scripts／hooks、備份檔或憑證。兩點提醒，不阻擋合入：REQ 內 `<uuid>.json` 的措辭請 SA 同步放寬；dispatch 內部如果走 `process::exit`，會略過收尾等待，屬 best-effort 範圍。
