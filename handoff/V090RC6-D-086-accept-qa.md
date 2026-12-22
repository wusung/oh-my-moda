**Task ID:** D-086（v0.9.0-rc.6 重驗）
**From:** pm（wD:pW）
**To:** qa
**Assignee:** qa
**日期：** 2026-12-22
**優先序：** 排在 /home/ubuntu/Workspace/oh-my-moda/handoff/RC17-accept-qa.md 之後。
**部署版：** v0.9.0-rc.6 @ 9c7161a87，部署在並行槽，執行檔 `/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`。
**Background:** D-086 先前只在 v0.10.0-rc.1 驗收 PASS。rc.6 比 rc.5 只多這項修正（PR #525），須在本線另外驗收。

**Scope:** 只驗 D-086 的 AC #1～#6。規則、方法與前次相同，見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-086.md。

**Steps:**
1. 以 `--version` 確認執行檔是 0.9.0-rc.6。
2. 以前次的指令重跑 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-086.sh`，最後一個參數改為上面執行檔的絕對路徑，沙盒用新的時間戳目錄。
3. #6 改查 release/v0.9.0 在 9c7161a87 的 CI run。
4. 在驗收檔末尾加 `## 重驗（v0.9.0-rc.6，部署 9c7161a87）` 與逐條表格，末行寫 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`。單獨 commit。
5. 通知：`herdr agent prompt wD:pW "【qa→pm】D-086 v0.9.0-rc.6 實測 PASS 或 FAIL，commit <hash>"`。

**注意：**
- 專案在 `.claude/settings.json` 自行核准仍會成立，那是 D-137，本單不計 FAIL，照舊列為 INFO。
- 這次不要依 D-137 改寫腳本，等 D-137 驗收時再改。

**Acceptance Criteria:** 6 條都有 rc.6 的實測結果與 commit；沒有以 v0.10.0-rc.1 的證據代替。

## Reply
