**Task ID:** SA-305-exclude-pm
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** SA-305（MCP tools/list 接線，以 mcp__<server>__<tool> 個）PR #492 退回達輪數上限（7 次，CI FAIL＋與 main 衝突）。SA-305-round-limit-lead.md 已裁決：SA-305 排除出 v0.9.0 範圍，PR #492 關閉。backlog SA-305 列目前為 Redo，需 PM 以 release-plan.sh 正式排除（出版計畫只由 PM 改，hook 強制）。
**Scope:** 以 scripts/release-plan.sh 將 SA-305 從 v0.9.0 排除（延到下一版），並回覆 PLAN OK 與 release.sh --lines 輸出；PR #492 仍 OPEN，建議使用者在 GitHub 關閉（lead 不直接執行 gh）。
**Acceptance Criteria:** backlog SA-305 列狀態確認為排除/Redo；release-plan.sh 執行輸出貼於本單 Reply。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-exclude-pm.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-round-limit-lead.md（lead 已裁決，SA-305 排除 v0.9.0，PR #492 排除）
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-verify-fail.md（7 次退回紀錄，CI FAIL＋衝突）
3. Bash：在主 tree 執行 scripts/release-plan.sh 將 SA-305 排除出 v0.9.0，貼真實輸出
4. 本單 Reply 區寫 `**lead 裁決：排除 SA-305 出 v0.9.0**`＋理由，最後一行 `**PLAN OK**`（PM 照做、不重新裁決）
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）；不直接執行 gh；PR #492 關閉由使用者在 GitHub 執行；排除理由：分支反覆與 main 衝突且 CI 失敗，資源不應繼續投入。

## Reply

**lead 裁決：排除 SA-305 出 v0.9.0**
理由：PR #492 退回達輪數上限（7 次），分支反覆與 main 衝突且 CI 連續失敗（run 50608408038），資源不應繼續投入。SA-305 需求（MCP tools/list 接線，以 `mcp__<server>__<tool>` 個別工具提供給模型）仍有效，延到下一版。PR #492 建議使用者在 GitHub 關閉（lead 不直接執行 gh）。

release-plan.sh 執行輸出：
（注意：SA-305 在 main 上沒有批次合併「Merge branch 'SA-305-…' into batch-…」，排除不會生效）
release.sh --dry-check：RELEASE WOULD-RUN v0.8.0-rc.16 v0.9.0-rc.5 main 3c7801c77
PLAN OK 自動版號 排除 SA-305 SA-210 D-067 3c7801c77

**PLAN OK**
