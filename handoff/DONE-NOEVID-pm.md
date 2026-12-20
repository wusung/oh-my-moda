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

**Done：**（PM 2026-12-20，backlog commit 23f8095e6）23 項產品功能列逐項以部署 rc.11 cfb2fef21 實跑（`--help`／本機指令，不打模型）＋main 原始碼 `rg`／`git log -S` 核對，依據逐列寫在 backlog Notes。

| 判定 | ID |
|---|---|
| 維持 Done（有證據，誤列） | SA-007（42cd95f＋驗收 PASS）、SA-059（1c3de4b＋驗收 PASS） |
| 維持 Done（他項實作，加註） | SA-009（SA-107／113）、SA-029（BOOT-1b、SA-174）、SA-071（00f3d48a0） |
| Done → Pending（部分實作） | SA-014、SA-017、SA-021、SA-024、SA-027、SA-030、SA-031、SA-035、SA-222 |
| Done → Pending（未實作） | SA-023、SA-026、SA-033、SA-034、SA-072 |
| Done → Superseded | SA-020（併 SA-163）、SA-028（SA-179 涵蓋 --effort）、SA-038（--fork-id 非 CC，SA-081 已做 --fork-session） |
| Done → In Progress | SA-032（--debug-file 隨 SA-016 #495 進 main，rc.11 未含，歸 v0.9.0） |

- 附帶發現（已寫入各列）：`--disable-slash-commands` 讓互動模式 exit 2 進不去（SA-027）；`-p` 不套用 `--append-system-prompt`（SA-030）與 `--agent`（SA-014／SA-035）；`--chrome` 判斷函式無呼叫端（SA-024）；SA-020、SA-222 列名 REQ 檔不存在（SA-222 實為 REQ-107-vscode-insiders.md）。
- 多份舊 REQ 的 AC 為 placeholder 文字或非 CC 選項（SA-026、SA-028、SA-029、SA-035、--temperature、--environment、yaml 輸出），改 Pending 的列已請 SA 依 CC 重核、非 CC 者改 Rejected；SPRINT-FOCUS 期間全部不派。
- 其餘 22 列流程／非功能列（T-*、CR-056-01 等）不屬產品功能，不處理；SA-094-defect、SA-113-defect 已於 8915da590 依母任務驗收 PASS 結案。
