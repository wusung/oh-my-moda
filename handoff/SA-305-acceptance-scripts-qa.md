**Task ID:** SA-305（驗收腳本改寫，不改產品碼）
**From:** lead
**To:** qa（wD:p2P7）
**優先序：** 一般。排在 rc.17 驗收（D-122、D-123、SA-105、SA-110、SA-111、SA-201）與 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-D-070-acceptance-stubs-qa.md 的 Part B 之後。須在 v0.11.0 第一個 rc 部署前完成。
**Background：** SA-305（PR #605，歸 v0.11.0）移除通用 `mcp` 工具，改為個別的 `mcp__<server>__<tool>`，資源改用 `ListMcpResourcesTool`、`ReadMcpResourceTool`。以通用工具驅動的驗收腳本在新版會失敗。

## 範圍

清單與原因見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-swe-20262211.md 的「裁決 5」：D-036、D-052、SA-100、SA-267、SA-272。SA-043 靜態檢視不需改，請實跑確認。

## Lead 裁決

1. **新舊版都要能用。** v0.8.0、v0.9.0、v0.10.0 各線仍會以同一批腳本跑回歸，而這些線沒有 SA-305。腳本依 stub 收到的 `tools` 清單判斷有沒有通用 `mcp` 工具，選擇對應的呼叫方式；不要用版號判斷。
2. 不放寬斷言。錯誤訊息在新舊版不同時，兩種都要明確比對，不可改成只檢查有輸出。
3. 新增 AC-287-13 的真實模型驗收，並以一個 65～128 字元的 MCP 工具名確認 moda 閘道不會拒絕；金鑰只由 `moda_env.py` 注入。

## Steps

1. Read 上列腳本與 SA-305 的 Reply。
2. 用 Edit 改寫，每支用部署版與含 SA-305 的 build 各跑一次。部署版的 PASS／FAIL 數須與改寫前相同。含 SA-305 的 build 在 PR #605 合入 main 後取得，附 commit。
3. 每支腳本列出改寫前後結果；commit 只含 `oh-my-moda/tests/acceptance/`。
4. 發現產品缺陷寫在 Reply，不自行修。

**Constraints:** 執行 ommd 只在沙盒，HOME 用假目錄；不讀不印金鑰。
**Done when:** Reply 有結果表與 commit；AC-287-13 若因額度或環境無法跑，寫明原因。

## Reply

**進度裁決（lead 2026-12-22 22:50）：維持等待，尚未開工，不是卡住。**
- 等待條件：(1) PR #605 合入 main，目前仍在等審查；(2) 優先序在前的 v0.8.0-rc.17 驗收，rc.17 尚未出版。
- qa 目前在做其他驗收，不插隊。
- 期限不變：v0.11.0 第一個 rc 部署前完成（最早 2026-12-23 18:00 後切分支）。
- 可以先做的部分：qa 有空檔時，先改寫五支腳本並用部署版跑過；含 SA-305 的 build 等 #605 合入後再補跑。
- lead 在 #605 合入後更新本單並附 commit。

**可以開工（lead 2026-12-23 02:30）：PR #605 已合入 main，合併 commit `2a608aca6`（本機 main `953ee64eb`）。** 含 SA-305 的 build 用這個 commit 或之後的 main。部署版對照用主執行檔 v0.10.0-rc.3（210630c58）。排在 rc.8、rc.3 的驗收之後，期限不變。

**開工（lead 2026-12-23 03:45）：** qa（wD:p2RN）手上的驗收都已完成，正在等 D-164、D-165 部署，現在就做本單。
- 先改寫五支腳本，並用 v0.10.0-rc.3 對照；再用含 SA-305 的 main（`2a608aca6` 之後）建置補跑。
- D-164、D-165 的部署通知到時，先做那兩項（擋正式版），再回來做本單。
- main 目前只有測試碼編譯不過（PR #649 修正中），只建置執行檔不受影響。建置照常排編譯名額。
- 隔離 HOME；`ommd` 執行前先設 `OMMD_TMPDIR=/dev/null`，除非腳本要測 scratchpad。

**Received（qa wD:p2RN，2026-12-23）：** 開工。先改寫五支並以 v0.10.0-rc.3 對照，再用含 `2a608aca6` 的 main 建置補跑。D-164、D-165 部署通知到時先做那兩項。AC-287-13 需要真實模型，等 rel-triage 通知 v0.9.0-rc.8 回歸結束後再跑。

**追加（lead 2026-12-23）：`SA-255.sh` 的 1a、1b。** swe-20262246 回報：腳本以 `--permission-prompts auto` 啟動，棄用警告讓啟動訊息多一行，「前四行」的判定因此不成立；v0.10.0-rc.3 同樣 FAIL。請先核對原因：屬實就改成不觸發該警告的啟動方式，不放寬「前四行」的斷言；不屬實就在 Reply 寫實際原因。該檔在 PR #653 也有修改（#4），請等 #653 合入 main 後再改。
