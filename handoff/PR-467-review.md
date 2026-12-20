**Task ID:** PR-467-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-055 的 PR #467（swe 分支 `D-055-swe-20261926`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ba1a1f825395c006308f677ac1a2df95edbcbc69
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-467/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-055 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-055-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-467/PR.diff | 207／92 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-467/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-467/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ba1a1f825395c006308f677ac1a2df95edbcbc69`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-467-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** ba1a1f825395c006308f677ac1a2df95edbcbc69
**Review：** PASS

D-055 對照 PM 裁決範圍 1～4 逐項符合。(1) write_memory 先 fs::write 記憶檔成功後才呼叫 update_memory_index，失敗不留殘索引。(2) extract_description 為 None（空描述／無 frontmatter）時 unwrap_or_else 用 name，list_memories 同樣處理。(3) 索引行沿用 index_line 的 `- [name](name.md) — 摘要`；upsert_index_text 以 `](<name>.md)` 比對原位取代、只放一行、其他手寫行保留；索引缺或 0 byte 時由掃描重建（解決舊版 0 byte MEMORY.md）；list_output 對空索引退回掃描輸出。(4) commands/memory.rs 的 list／read／write／delete 錯誤改為 stderr `Error: …` 並 exit 1，read 不存在名稱訊息帶名稱。--print 注入未動（SA-178 範圍外）。內容自帶 frontmatter 改為原樣寫入，修掉舊版雙層 frontmatter；split_frontmatter 以整行 `---` 判定結尾，比舊版 find("---\n") 正確。update_memory_index 簽章改 Option<&str>，grep worktree crates 只有 write／delete 兩個呼叫點，已同步更新。測試 a～e 對應交接單步驟 4，e 以子程序黑箱跑 `--project my-project memory write/list`，對應 SA-211 重驗中 AC-211-01 list 輸出 1 byte 的失敗點；test_invalid_memory_name 改預期 failure 是範圍 4 的必然結果，不是刪除既有行為。無 unwrap 於使用者輸入（file_stem().unwrap() 為既有、路徑必有檔名）、無無關改動、無 scripts／hooks／憑證／暫存檔。非阻擋備註：自帶 frontmatter 的 name 欄位與檔名不一致時不做校正，屬可接受行為。
