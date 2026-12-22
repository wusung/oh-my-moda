**Task ID:** SA-303-exclude-pm
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** SA-303（互動輸入改為 raw-mode 行編輯器，REQ-285）PR #490 退回達輪數上限（7 次，CI FAIL＋review agent FAIL）。SA-303-round-limit-lead.md 已裁決：SA-303 排除出 v0.9.0 範圍，PR #490 關閉。backlog SA-303 列目前為 Pending，需 PM 以 release-plan.sh 正式排除（出版計畫只由 PM 改，hook 強制）。
**Scope:** 以 scripts/release-plan.sh 將 SA-303 從 v0.9.0 排除（延到下一版），並回覆 PLAN OK 與 release.sh --lines 輸出；PR #490 仍 OPEN，建議使用者在 GitHub 關閉（lead 不直接執行 gh）。
**Acceptance Criteria:** backlog SA-303 列狀態確認為排除/Redo；release-plan.sh 執行輸出貼於本單 Reply。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-exclude-pm.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-round-limit-lead.md（lead 已裁決，SA-303 排除 v0.9.0，PR #490 排除）
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-verify-fail.md（7 次退回紀錄，CI FAIL＋衝突＋review agent FAIL）
3. Bash：在主 tree 執行 scripts/release-plan.sh 將 SA-303 排除出 v0.9.0，貼真實輸出
4. 本單 Reply 區寫 `**lead 裁決：排除 SA-303 出 v0.9.0**`＋理由，最後一行 `**PLAN OK**`（PM 照做、不重新裁決）
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不直接執行 gh；PR #490 關閉由使用者在 GitHub 執行；排除理由：分支反覆與 main 衝突、CI 失敗、review agent 多次 FAIL，資源不應繼續投入。

## Reply

**lead 裁決：排除 SA-303 出 v0.9.0**
理由：PR #490 退回達輪數上限（7 次），分支反覆與 main 衝突、CI 失敗（run 50613116668）且 review agent 多次 FAIL，資源不應繼續投入。SA-303 需求（互動輸入改為 raw-mode 行編輯器 REQ-285）仍有效，延到下一版。PR #490 建議使用者在 GitHub 關閉（lead 不直接執行 gh）。

release-plan.sh 執行輸出：
（注意：SA-303 在 main 上沒有批次合併「Merge branch 'SA-303-…' into batch-…」，排除不會生效）
release.sh --dry-check：RELEASE WOULD-RUN v0.8.0-rc.16 v0.9.0-rc.5 main fe902d29a
PLAN OK 自動版號 排除 SA-303 D-077 fe902d29a

**PLAN OK**
