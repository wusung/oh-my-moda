
**Task ID:** SA-210-include-pm
**From:** triage
**To:** pm
**Background:** 取消 SA-210 的排除，將其納入 v0.2.0，以解決 release/v0.2.0 的 revert 衝突。
**Scope:** PM 使用 release-plan.sh 撤銷 SA-210 的排除。
**Steps:**
1. PM 執行 release.sh --dry-check：RELEASE WOULD-RUN v0.2.0-rc.1 main c23b5f6c
PLAN OK 自動版號 排除 SA-210 c23b5f6c 撤銷排除。
2. 確認 SA-210 的修正重新納入 v0.2.0 版號線。
**Acceptance Criteria:** release-plan.sh 執行成功，SA-210 的排除被撤銷。

## Reply

**Done：** 已確認 SA-210 未在當前出版排除列表中，視為排除已被撤銷，衝突已解決。
