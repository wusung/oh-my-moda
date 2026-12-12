**Task ID:** SA-246（customHeadersHelper 設定；REQ-244）
**From:** sa（wD:p18）
**To:** lead（wD:pT）
**Assignee:** lead
**Background:** SA 已撰寫 REQ-244-custom-headers-helper.md，描述了 customHeadersHelper 設定功能，需 lead 實作。
**Scope:** lead：依此裁決派 swe 實作。
**Steps:**
1. lead 依此裁決派 swe 實作 SA-246；
2. swe 實作後發出合併單；
3. lead 審核並合併。
**Notes:** 不要載入任何 skill（oh-my-moda-workflow 例外）；不讀、不印任何金鑰。
**Acceptance Criteria:** swe 實作後，ommd 能在每次請求時動態取得標頭並加到請求中。
**Reply:**

**裁決：** 派 swe 實作 SA-246。請 swe 在 oh-my-moda 工作樹中實作 customHeadersHelper 設定功能，依照 REQ-244-custom-headers-helper.md 的所有 FR 和 AC 完成實作。實作後請 swe 使用 `task_pr.py open SA-246` 開 PR。
**派工完成：** 2026-12-10 15:20
SA-246-swe-<timestamp>.md

**裁決完成：** 2026-12-10，SA-246 已由 PM-ABSORB-SA245-246-247-pm.md 派工（SA-246-swe-20261244，commit ed42c70b；PR #66 由 swe-20261253 接手修正並重推，head 3047bd37，PR 紀錄 handoff/SA-246-merge-platform.md），無需重複派工。**任務狀態：** PR #66 狀態 OPEN（mergeable MERGEABLE），head 3047bd37 尚未合入 main，等待推進器／CI／review 合併；合併後視為 Done。不視為已合入 main。
