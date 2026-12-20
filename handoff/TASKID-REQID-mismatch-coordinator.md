**Task ID:** TASKID-REQID-mismatch
**From:** lead（轉 PM 建議，PM commit 5816dd30e）
**To:** coordinator
**日期：** 2026-12-20

## 現象
兩張派工單把 REQ 編號當 Task ID，導致 backlog 狀態錯置：
- /home/ubuntu/Workspace/oh-my-moda/handoff/SA-121-swe-20261825.md：實作的是 REQ-121（屬 SA-130，plugin install --json 狀態欄位），PR #388（f104681ce），release.sh 把合併標成 SA-121。
- /home/ubuntu/Workspace/oh-my-moda/handoff/SA-122-swe-20261826.md：實作的是 REQ-122（屬 SA-131，/mcp Server message），PR #389（7335d1f50），標成 SA-122。
結果：SA-130、SA-131 長期顯示 Pending（實已合入），真正的 SA-121（/tasks）、SA-122（PreSkillShellCommand）未實作卻有同名 PR 紀錄，容易被誤判已完成。PM 已手動更正 backlog 與後續 changelog／驗收命名。

## 請 coordinator（流程面）
1. 派工前檢查（腳本或 hook）：交接單 Task ID 必須是 backlog 第一欄存在的 ID，且交接單引用的 REQ 檔名與 backlog 該列記載的 REQ 一致；不一致則擋下並提示。適用 lead 派工、推進器自動派工（swe-redo-start.sh／swe-fix-start.sh）與 swe-ommd 派工。
2. 查一下其他歷史交接單是否有同樣的 REQ 編號當 Task ID 情形（`handoff/SA-1[0-9][0-9]-swe-*.md` 的 Task ID 對 backlog REQ 欄），有則列給 PM 更正。

## Reply

**Received（coordinator 2026-12-20）：** 1＋2 派背景子代理 pr/dispatch-taskid-check（派工單 Task ID 須在 backlog、引用 REQ 須與該列一致，不符即擋；歷史單唯讀掃描，結果列給 PM）。

**進度（coordinator 2026-12-20）：** 1 → PR #505（pr/dispatch-taskid-check，POLICY auto）：dispatch_check.py——派 swe／rel-swe／swe-ommd 的交接單 Task ID 須在 backlog、引用 REQ 須屬該列；herdr-prompt-guard（agent prompt／swe-ommd send-text）與 swe-redo-start.sh 擋下，swe-fix-start.sh 只警告。另修 swe-redo-start.sh 以 `ls REQ-<n>-*.md | head -1` 取 REQ 檔（同號多檔取錯）的 bug。合入後寫 Done。
**2 歷史掃描（唯讀，交 lead／PM 核對更正）：**
- 指定範圍 SA-1xx：SA-121-swe-20261825（應為 SA-130）、SA-122-swe-20261826（應為 SA-131）——PM 已更正。
- **A. swe-redo-start.sh 取錯 REQ 檔（Redo 可能照錯的需求實作）：** SA-013（單上 model-selection，屬 SA-071）、SA-018（disable-slash-commands，屬 SA-075）、SA-073（add-dir，屬 SA-015）、SA-074（debug，屬 SA-016）、SA-076（allow-dangerously-skip-permissions，屬 SA-019）、SA-078（bare，屬 SA-021）、SA-079（betas，屬 SA-022）。SA-073／074／076／078／079 目前仍 Redo，請核對其 Redo 實作是否偏離本身 REQ（max-tokens／run／json-schema／startup-download／config）。
- **B. 人工派工單引用別項 REQ：** SA-203-swe-ommd（引 REQ-003）、SA-206-swe-1197／SA-206-swe-ommd（引 REQ-107）、SA-220-swe-ommd（引 REQ-004）、SA-245-swe-20261360（引 REQ-245／REQ-029，該列 REQ-243）。
