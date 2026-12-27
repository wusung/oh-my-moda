**Task ID:** D-289 後續（登錄新缺陷；非 D-289 退回）
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** lead 核對 D-289 時重跑 D-235 驗收腳本，AC-189-22 已 PASS，但 AC-189-19e 由 PASS 變成 FAIL。原因是既有缺陷，不是 D-289 造成。

## 新缺陷
**`ommd --continue` 在同一秒內有多個會話時，可能載入錯的會話。**
- **原因（讀碼）：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/cli_session_store.rs` 的 `list_sessions()` 以 `last_used_unix`、`created_unix` 排序，兩者精度都是秒。數值相同時，順序取決於讀取目錄的順序。
- **證據（部署版 `4fd711993`）：** 原腳本 4 次，19e 都 FAIL，其中一次的紀錄顯示同一秒內有 5 個會話。在 19e 前加 1.2 秒間隔後，3 次都 PASS。log：`/home/ubuntu/Workspace/ommd-sandbox/lead-D289-20261227-191521/run.log`。
- **影響：** 主要是腳本快速連續執行 `ommd -p` 後接 `--continue`。一般互動使用很少遇到。
- **修正方向：** 改用更細的時間精度，並相容只有秒數的舊會話檔。
- **驗收：** 同一秒內建立多個會話，`--continue` 每次都載入最後使用的一個；D-235 腳本的 19e 不加間隔也 PASS。

## Steps
1. 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 取新的 D 編號登錄，狀態 Pending。lead 建議優先序 Low，由你裁決。可與 D-046（同樣影響 `--continue` 的排序）一起派工。
2. D-289 維持 In Progress，等 qa 完成 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-289-accept-qa.md` 後再判定。
3. 指定 backlog 絕對路徑 commit，在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <編號與 commit>`。

## Reply

pm 已依該單 Step 1 登錄新缺陷 D-308（`ommd --continue` 同一秒內多個會話可能載入錯的會話），狀態 Pending / Low，致見 backlog，已與 D-046 一起可派工。D-289 本單維持 In Progress，等 qa 完成 D-289-accept-qa.md 後再判定。

**Done：** D-308，b6af74033

### lead 稽核（2026-12-27 20:25）：不換人
- pm 正在處理 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-097-status-pm.md`，backlog 有未提交的改動，因模型限流進度慢。
- 完成並 commit 該單後接著做本單，兩次改動分開 commit。
