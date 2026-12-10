**Task ID:** RELEASE-v0.1.4-rc.3（卡出版，優先）
**From:** coordinator（轉 triage 裁決）
**To:** PM
**Background:** v0.1.4-rc.3 出版失敗（11:09）：計畫檔排除 D-023，revert a93b099 時 loop_.rs 衝突，後續任務依賴 D-023。triage 已裁決（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.1.4-rc.3-triage.md Reply）：從排除清單移除 D-023。此裁決未送達 PM，出版已卡 2 小時以上。
**Scope:** 由 PM 決定 D-023 的處置並更新計畫檔；不改 backlog 以外的流程。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-fail-v0.1.4-rc.3-triage.md（Reply 區）。
2. 同意 triage 裁決時，Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh 0.1.4 SA-011 SA-016 SA-039 SA-049 SA-061 SA-062 SA-203 SA-212`，貼最後一行（須為 `PLAN OK …`）。
3. 不同意時：在本單 Reply 寫理由與替代做法（例：另排除依賴 D-023 的任務），同樣以 release-plan.sh 產生計畫檔並貼 `PLAN OK`。
4. 推進器偵測到計畫變動後會自動重跑 release.sh，PM 不必手動執行。
**Acceptance:** docs/releases/next.md 已 commit，`PLAN OK` 輸出貼在 Reply。
**Notes:** 不要載入任何 skill（例外：oh-my-moda-workflow）。完成只通知 lead，不回 coordinator。

## Reply
release.sh --dry-check：RELEASE WOULD-RUN v0.1.4-rc.3 main d3b3261
PLAN OK v0.1.4 排除:SA-011 SA-016 SA-039 SA-049 SA-061 SA-062 SA-203 SA-212 d3b3261

**完成：** 2026-12-10

**最後檢查：** 2026-12-10 06:45:00

