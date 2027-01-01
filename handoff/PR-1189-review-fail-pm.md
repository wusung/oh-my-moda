**Task ID:** PR-1189-review-fail
**From:** pr-merge.sh（自動產生）
**To:** PM（wD:pW）
**Assignee:** PM 裁決；需求面問題由 PM 協同 SA（wD:p18）釐清
**Background:** 分支 `D-375-swe-20262792` 的 PR #1189（https://github.com/wusung/oh-my-moda/pull/1189）不合併；main 沒有變動。各 head 的退回原因見下方各段（每段只對該 head 有效）。
**Steps:**
1. Read 最新一段的意見；需要時 `git -C /home/ubuntu/Workspace/oh-my-moda diff main...D-375-swe-20262792` 看改動；需求面 Read 該任務的 REQ（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/）。
2. 對該段的 head 裁決：**修正** → 以 Write／Edit 工具寫（或在檔尾追加）/home/ubuntu/Workspace/oh-my-moda/handoff/D-375-verify-fail.md（意見、建議修正點、`**分類：** 實作缺陷` 或 `**分類：** 需求待釐清`），推進器依分類開 swe 在原分支修、重推後重新 review；**放行** → 在 Reply 寫一行 `**放行：** <該段的 head 40 位>`：此 head 不再因 Request changes、使用者的 label review-fail 或 review 清單無法採用而退回（清單無法採用時視同 review PASS），照常走分級、CI、合併；**撤下** → 改 backlog 狀態並寫理由，請使用者在 GitHub 關閉 PR，把 /home/ubuntu/Workspace/oh-my-moda/handoff/D-375-merge-platform.md 移到 /home/ubuntu/Workspace/oh-my-moda/handoff/archive/。
3. 在本單最後的 Reply 區寫裁決與理由，最後一行寫 `**裁決完成：** <該段的 head 40 位> <日期時間>`（推進器看到該 head 的這行才停止通知）。

## 退回（head 9668b881e5f21fa14d6063710fa5e6d2f5f1dfaf）：review agent FAIL（清單有 3 行無法解析）

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **CI FAIL（run 53047619935）**（head `235cd804df38783277df31109cc83fbccdac0849`）
> 
> - CI NEWFAIL 4 d263_plugin_placeholders::update_version::failed_update_keeps_version_and_files,d276_plugin_archive::failures::unwritable_registry_rolls_back,ommd::commands::purge::claude_json::tests::failed_write_keeps_original,sa344_purge_entries::a_failed_write_keeps_the_file run=53047619935 base=53
> 
> 已寫 handoff/D-375-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [review agent 判定（handoff/PR-1189-review.md）]
> 
> **Head：** 9668b881e5f21fa14d6063710fa5e6d2f5f1dfaf
> **Review：** FAIL
> - D-375｜實作缺陷｜oh-my-moda/crates/oh-my-moda-config/src/file_update/in_place.rs 的 `replace_content`（PR.diff:1150-1157）：寫入失敗後寫回舊內容時，寫入長度取 `new.len().max(old.len())`，並 truncate 到該長度；當替換內容比舊內容長且寫入中途失敗，檔案恢復成「舊內容＋補齊到新內容長度的換行」，不等於原始舊內容，違反同檔：986「寫入失敗時寫回舊內容並回報錯誤」。重現：`replace_content(file, b"{\"old\":1}", b"{\"new\":\"longer\"}")`，寫入在第 2 位元組失敗後檔案為 16 位元組 `{"old":1}\n\n\n`，預期 `{"old":1}`（10 位元組）。同一新增單元測試 `in_place/tests.rs:1217` `a_failed_write_restores_the_old_content` 第一個案例（old 較短）會因此斷言失敗。
> 
> 備註：
> - docs/usage.md:4881 的 private-key 提示為既存內容，本單 diff 僅動 1948～1952 兩行，未引入新憑證。
> - 驗收條件中的 `cargo check --tests` 與三項 quick-test（run 53129976333／53130238841／53130485015）依合併單宣稱的 local QUICK PASS；`d375_` 沙箱案例須待 PR CI（ci.yml，有 bwrap）執行，本審查無法重跑，未以其判定。
> - 其餘改動（憑證庫、設定檔、MCP 註冊、本地規則、外掛註冊、notebook_edit 原地寫入；main.rs sa384 註解化；docs/notes 與 probe.py 任務記錄）與驗收條件範圍相符，未見合併衝突標記、巢狀重複目錄、備份暫存檔或 scripts/hooks/.claude/.github/AGENTS.md 變動。

## Reply

### PM 裁決（2027-01-01 19:53）：修正

**裁決：** 修正。改寫 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-375-verify-fail.md`，`**分類：** 實作缺陷`。

**理由：** PR #1189（head `9668b881e5f21fa14d6063710fa5e6d2f5f1dfaf`）review agent FAIL（clean list 3 行無法解析），其中實作缺陷：
- `oh-my-moda/crates/oh-my-moda-config/src/file_update/in_place.rs` 的 `replace_content`（PR.diff:1150-1157）：寫入失敗後寫回舊內容時，寫入長度取 `new.len().max(old.len())` 並 truncate，當替換內容比舊內容長且寫入中途失敗，檔案恢復成「舊內容＋補齊到新內容長度的換行」，不等於原始舊內容，違反同檔第 986 行「寫入失敗時寫回舊內容並回報錯誤」。重現：`replace_content(file, b"{\"old\":1}", b"{\"new\":\"longer\"}")` 寫入在第 2 位元組失敗後檔案為 16 位元組 `{"old":1}\n\n\n`，預期 `{"old":1}`（10 位元組）。`in_place/tests.rs:1217` `a_failed_write_restores_the_old_content` 第一個案例會斷言失敗。

屬實作缺陷，可在原分支 `D-375-swe-20262792` 修正後重推。非需求面問題，無需協同 SA 釐清；不撤下 PR，不改 backlog 狀態。重推與重新 review 由 lead 處理，不執行 `task_pr.py`。

**裁決完成：** 9668b881e5f21fa14d6063710fa5e6d2f5f1dfaf 2027-01-01 19:53
