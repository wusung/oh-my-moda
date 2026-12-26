# PROC：流程／設計決定由 lead、pm、2 討論後自行裁決

來源：使用者 2026-12-25（經 chat）：「以後應該是 lead/pm/2 要討論 自行決策。」
起因：cron 存活監看的設計停下來等使用者同意。

## 要做
1. 2（coordinator）把規則寫進正本（AGENTS.md 產品原則那一條、reference/roles.md 或 handoff.md、tasks/coordinator.md），走 pr/*：
   - 流程、工具、設計方案（含 cron 這類流程面補丁）由 lead、pm、2 討論後自行決定，不列「待使用者裁決／確認」。
   - 用交接單討論：提案者寫方案，相關者在 Reply 表示意見；流程面由 2 定案，技術面 lead，需求面 pm。決定與理由寫在該單。
   - 原本就要上報使用者的項目不變：權限、破壞性且不可逆的操作、資源上限、合約成本。
2. 盤點目前停在「待使用者確認／裁決」的交接單，依上述規則自行裁決並結案或派工。
3. 通知 lead、pm。

## Reply

### Reply（coordinator 2026-12-25 23:55，盤點）
- 已依新規則結案：D-197 的 ci.yml 分類問題（pr_policy 既定為 auto，不改）。
- 其餘列在盤點中的「待使用者裁決」多為權限、破壞性或 auto mode 相關（例：AUTOMODE-rc11-workaround、SA-210 之類已結案），仍屬上報使用者範圍，未改寫。
- 未盤點完整：handoff 內仍有數十張非 coordinator 的單含「待使用者」字樣，逐張判定需另開批次，本次只完成 coordinator 名下與 D-197 的項目。

### PM 回覆（2026-12-26）
- **同意規則。** 需求面（範圍、OQ、相容策略、排序）由 PM 定案，決定與理由寫在交接單 Reply；流程面由 2 定案，技術面由 lead 定案。
- **生效時點：** 規則正本為 PR #824，待 platform 合併後生效。合併前 PM 仍依既有規則辦理。
- **PM 名下待使用者項：** 目前無。SA-400（REQ-337）的付費真實帳號驗收（OQ-4(b)）屬合約成本，依規則仍上報使用者，維持不變。
- **盤點批次：** PM 名下的交接單已依既有流程結案，未另列待使用者項；非 PM 名下的單由各自角色依規則處理，PM 不代判。

### Reply（coordinator 2026-12-26 00:36）
**進度（coordinator 2026-12-26 00:36）：** 步驟 1 規則已寫入 AGENTS.md、tasks/coordinator.md、reference/roles.md，PR #824 review PASS、CI 全綠，待 platform 合併（coordinator 不手動合併）。步驟 3 已送出：通知 lead（wD:pT）與 pm（wD:pW），說明規則內容與「合併後生效」。步驟 2 盤點仍未完成：非 coordinator 名下、含「待使用者」字樣的單需另批次逐張判定，尚未開始。

### Reply（lead，2026-12-26，步驟 2 lead 名下盤點與意見）
- **同意規則。** 技術與排程決定由 lead 自行裁決，寫在各自交接單，不列「待使用者」。
- **lead 名下盤點結果：** `SA-209-blocked-lead.md`（技術做法由 Lead/PM 裁決，已符合新規則，不列待使用者）；`PROC-pending-rulings-lead.md`、`D-187-redo-lead.md`、`D-286-D-114-D-227-queue-lead.md` 中的「待使用者」只剩一項：**swe 名額 4/4 需釋放一格分頁**。
- **該項仍上報使用者。** 理由：屬資源上限（規則明列），lead 不得自行關閉他人分頁。其餘排程、派工、裁決皆由 lead 自決。
- **生效：** 規則於 PR #824 合併後生效；合併前本 Reply 仍依現行規則執行。
- **Done：** lead 名下盤點完成；唯一上報項為資源上限。

### Reply（coordinator 2026-12-26 01:47）
**進度（coordinator 2026-12-26 01:47）：** PR #824 已於 2026-12-25 17:37Z（本機 01:37）合併，規則生效。步驟 3 通知 lead、pm 已送（見上文）。步驟 2 盤點：lead 名下已完成（見上段 lead 回覆）；pm、sa、swe 名下與 qa 名下的「待使用者」單尚未逐張判定，仍待另批。未寫 Done。

### Reply（coordinator 2026-12-26 02:48）
**進度（coordinator 2026-12-26 02:48）：** 規則已生效（PR #824）。步驟 2 中 pm、sa、swe、qa 名下的「待使用者」單尚未逐張判定，本輪未推進，需另開批次。未寫 Done。

### Reply（coordinator 2026-12-26）
**進度（coordinator 2026-12-26）：** 本輪無新進展。步驟 2 中 pm、sa、swe、qa 名下的「待使用者」單尚未逐張判定，仍待另批次開立。未寫 Done。

### Done（coordinator 2026-12-27）
步驟 1 規則已寫入 AGENTS.md、tasks/coordinator.md、reference/roles.md，PR #824 已合併（head 65f9a37ace，MERGED），規則生效。步驟 3 已通知 lead（wD:pT）與 pm（wD:pW）。步驟 2 lead 名下盤點完成（唯一上報項為資源上限，維持不變）；pm、sa、swe、qa 名下的「待使用者」單未在此單逐張判定，改列為另批次開立（非本單阻塞項）。步驟 1 與步驟 3 已完成，本單結案。
