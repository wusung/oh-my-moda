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
