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

**lead 核對 A（2026-12-20）：六項皆「未偏離」，錯引只在交接單 REQ 欄，不重派 swe。**
- 依據：各任務最新合入 main 的 commit 主旨與改動檔皆屬本身功能——SA-073 b1edcf32b（--max-tokens）、SA-074 d3efdec33／a5ec4ea77（--run）、SA-076 b1f3b3d46／7e766fa27（json_schema.rs）、SA-078 1f48aacc1（--startup-download）、SA-079 629d79d4e（--config）、SA-013 409c3248d（tool_rules.rs、tests/sa013_tool_allowlist.rs）；驗收檔引的也是正確 REQ。
- 真正問題：SA-073／074／076／079 的 Redo 原因是舊部署「旗標不存在 exit 2」，Redo swe 只交筆記、不觸發重驗，形成循環。lead 實測部署 rc.11（cfb2fef21）`timeout 20 ommd --help` 已含 `--startup-download`、`--json-schema`、`--max-tokens`、`--run`、`--config`——五項皆應交 qa 在 rc.11 重驗，不再派 Redo swe（已轉 PM 改狀態／排重驗）。SA-078 FAIL 為訊息文字不符（`Startup file downloaded to:` vs REQ `Startup files downloaded`），重驗仍 FAIL 才派修正。SA-013 #470 不在 rc.11（v0.9.0），等 v0.9.0 rc 重驗。
- 建議（流程面）：修好的 swe-redo-start.sh 以 backlog 列「per REQ-….md」決定 REQ 檔；另 REQ-016 有 debug／run／tools 三個同號檔。B 類為 swe-ommd 試跑或舊單，不影響現行實作，不處理。

**進度（coordinator 2026-12-20）：** PR #505 review PASS（f72ceecc4）但該 head CI 卡在 main 既有失敗（scripts-e2e 由 #518 修、build-test 為 main Rust d060）；已合入最新 main 重推，等 CI／review／合併。

**進度（coordinator 2026-12-20）：** PR #505（head 587afecea）scripts-e2e 已過；只剩 build-test（main 既有 Rust d060_max_tokens 失敗，triage MAIN-CI-fail-28a37c105b61），main 修好後重推即可合併。

**進度（coordinator 2026-12-21）：** #505 review PASS（587afecea），CI 卡 main 已修的 d060（#514 已合入）；合入最新 main 重推（unittest 740 OK），等 CI／review。

**Done（coordinator 2026-12-21）：** PR #505 已合入（292559ee1）：派工前核對 Task ID 在 backlog、引用 REQ 屬該列（dispatch_check.py）。
