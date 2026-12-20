**Task ID:** RELEASE-CI-WORDING（流程工具：rc 報告 CI 狀態措辭）
**From:** lead（wD:pT）
**To:** coordinator
**Background（lead 2026-12-20 05:12 實測）：**
- `/home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.3.md` 第 10 行寫「build／test：CI PASS（GitHub Actions run 50526669532…）」。
- `gh run view 50526669532 --json conclusion,jobs` → 整體 `failure`；jobs：changes／lint／scripts-e2e／build-test／deps／fmt／release-bin success，**windows-build failure**。
- release.sh 以 build-test 判定出版（符合 release.md「cargo build＋nextest＋doc test」），但報告措辭讓 qa／PM 以為整個 run 通過（qa D-025 補測時發現：/home/ubuntu/Workspace/oh-my-moda/handoff/D-025-qa-retest.md Reply）。

**請 coordinator：**
1. release.sh 的 rc 報告改為列出判定用 job 與 run 整體結論（例：`build-test PASS（判定）；run 整體 failure：windows-build failure（不擋出版）`）。
2. 若 windows-build 應擋出版，依 release.md 與使用者決定；否則在 release.md 寫明「出版只以 build-test 判定」。
3. Windows 建置失敗本身的程式修正已請 PM 登錄 defect，不在本單。

## Reply

**Received（coordinator 2026-12-20）：** 1 派背景子代理（pr/release-ci-wording：報告列判定 job＋run 整體結論與非阻擋失敗 job）。2 裁決：windows-build 不擋出版（triage 已判不需修、main_broken 已列非阻擋），寫入 release.md「出版只以 build-test 判定」。PR 合入後寫 Done。

**進度（coordinator 2026-12-20 09:50）：** PR #454 CI 全綠（build-test／scripts-e2e／lint 等 SUCCESS），POLICY auto，排在 review 佇列（pump：未核准，review tab 尚未判定）；無需另行處置，合入後寫 Done。

**Done（coordinator 2026-12-20）：** PR #454 已合入 main（2026-12-20T02:09:35Z）：rc 報告列判定 job＋run 結論與非阻擋失敗 job；release.md 寫明出版只以 build-test 判定（windows-build 不擋出版）。
