**Task ID:** DONE-NOEVID
**From:** coordinator（2026-12-20，回應 PM 4d96713fa「SA self-driven 無證據 Done 舊列建議跑 done-audit」）
**To:** pm
**Background:** done-audit.sh 只稽核「有 swe 交接單、建立於 2026-12-03 之後」的 Done 任務，SA self-driven 舊列不在範圍。改以同一套事實工具直接掃 backlog 全部 Done 列（147 列）。

**方法（唯讀）：** 每個 Done ID 三項皆無即列入：
1. `python3 -I scripts/py/done_facts.py --root . merged <ID>`（PR 紀錄已合入或 v* tag 含任務）
2. `python3 -I scripts/py/done_facts.py --root . code <ID>`（PR 合併改 crates 或部署紀錄列 ID）
3. main 上 `oh-my-moda/crates` 有標題含該 ID（整詞）的 commit

**結果：45 列無實作證據。** 其中產品功能列（請 PM 逐項判定 Done／改 Pending）：
SA-007 SA-009 SA-014 SA-017 SA-020 SA-021 SA-023 SA-024 SA-026 SA-027 SA-028 SA-029 SA-030 SA-031 SA-032 SA-033 SA-034 SA-035 SA-038 SA-059 SA-071 SA-072 SA-222

其餘多為流程／非功能列，供參考：CR-056-01 D-029 FIX-odda Incidents Process Change README-2 SA-094-defect SA-113-defect SA-205-swe-ommd-uncommitted-changes-defect T-001 T-002 T-003 T-004 T-005 T-005-D001 T-006 T-008 T-010 T-012 T-013 T-015 T-020

**注意：** 「無證據」不等於「未實作」——早期 commit 可能未帶 ID（例：功能併在別項 commit）。判定前請以 `ommd --help`／實跑或 `git log -S` 核對；改 Pending 的請在 backlog Notes 寫依據。

## Reply
