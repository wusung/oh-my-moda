*** Begin File ***
**Task ID:** T-015
**From:** coordinator (wD:p12)
**To:** lead
**Assignee:** lead (wD:pT)
**Background:** 使用者要求 lead 檢查其他 tab 是否卡關。剛發現 pm（wD:pW）停在 agent view（session 清單畫面），送進去的 prompt 全被串接在輸入框、從未送出，herdr 狀態仍顯示 idle，現有監聽偵測不到。
**Scope:** 只做偵測與分派，依 AGENTS.md §7 處置；lead 不得自行編輯程式碼或交付物（§8）。不要載入任何 skill。

逐一檢查 `herdr tab list --workspace wD` 中除 coordinator(1)、patrol 以外的所有 tab：

```bash
herdr pane list --workspace wD | jq -r '.result.panes[]|"\(.tab_id) \(.pane_id) \(.agent_status // "none")"'
herdr agent read <pane> --source visible | tail -15
```

卡關訊號（任一即算）:
1. agent view：畫面含 `enter to create` 或 `describe a task for a new session` → `herdr agent send-keys <pane> esc esc`，再 `herdr agent send-keys <pane> right` 回原 session；**不得按 enter**。回去後補送被吞掉的訊息。
2. API Error / `attempt N/10` 且 N ≥ 5。
3. 同一工具呼叫連續重複 ≥3 次無產出（`--source recent-unwrapped --lines 60`）。
4. working 超過 30 分鐘且 git diff／交付物無變化。
5. blocked：先讀內容，不盲答；涉及權限或破壞性操作回報 coordinator。
6. done/idle 但交付完成未關 tab（swe-N/test-N/qa-N）。
7. 無交接單在工作（handoff/ 中沒有 Assignee 為該 label 的單）。

處置分工:
- swe-N／test-N／qa-N：開發線（swe/test）通知 lead-2（wD:p13）處置；qa-N 由 lead 處置。
- lead-2、pm、sa、platform 卡住：回報 coordinator，不自行處置。

**Acceptance Criteria:**
- 每個 tab 一列：tab、label、pane、狀態、ctx%、卡關訊號（無／編號）、處置、結果。
- 寫入本檔 Reply 區，並在 docs/coordination/incidents.md 追加有卡關的列。
- 完成後 `herdr agent prompt wD:p12 "T-015 done，見 handoff/T-015-stuck-tab-sweep.md"`。

**Artifact Location:** handoff/T-015-stuck-tab-sweep.md（Reply 區）、docs/coordination/incidents.md
**Notes:** 監聽程式（tab patrol）正在跑，勿關閉 patrol tab。

## Reply

| Tab | Label | Pane | Status | Signal | Handling | Result |
|-----|-------|------|--------|--------|----------|--------|
| wD:tS | pm | wD:pW | working | 5 (blocked) | Report to coordinator | Reported |
| wD:tY | lead-2 | wD:p13 | done | - | No action | OK |
| wD:tQ | lead | wD:pT | working | - | No action | OK |
| wD:t12 | sa | wD:p18 | done | - | No action | OK |
| wD:tT | test | wD:pY | done | - | No action | OK |
| wD:tV | platform | wD:pZ | idle | - | No action | OK |
| wD:tW | qa | wD:p0 | idle | - | No action | OK |
| wD:t14 | patrol | wD:p1A | idle | - | No action | OK |
| wD:t1Z | swe-23 | wD:p25 | idle | - | No action | OK |
| wD:t21 | swe-1 | wD:p28 | idle | - | No action | OK |
| wD:t1G | swe-9 | wD:p1P | idle | 4 (working >30min) | Notify lead-2 | Reported |
| wD:t24 | swe-1 (second instance) | wD:p2B | working | 6,7 | Notify lead-2 | Reported |

已完成 Reply 區填寫，並已在 `docs/coordination/incidents.md` 中紀錄相關事件。*** End File ***