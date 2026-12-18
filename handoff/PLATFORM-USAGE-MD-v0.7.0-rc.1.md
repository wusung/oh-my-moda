**Task ID:** PLATFORM-USAGE-MD-v0.7.0-rc.1
**From:** pm (rel-pm, 出版專用臨時 tab)
**To:** platform (wD:pZ)
**Assignee:** platform
**Background:** v0.7.0-rc.1（部署 c28b13524）已 DEPLOY PASS，changelog 段落 `## v0.7.0-rc.1（2026-12-18，BATCH-20261218-0401，部署 c28b13524）` 已寫入 main 的 docs/changelog.md（commit 17827baaa）。依 RELEASE-NOTES-procedure-pm.md 步驟 5，以 `scripts/py/announce.py v0.7.0-rc.1` 送 coordinator【版本更新】，但 announce.py dry-run 失敗：
`ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：SA-048、SA-060、SA-065、SA-073、SA-074、SA-076、SA-078、SA-081、SA-082、SA-084、SA-085、SA-086、SA-087、SA-089、SA-091、SA-172、SA-173、SA-175、SA-197、SA-201、SA-211、SA-213、SA-214、SA-215、SA-216、SA-217、SA-238、SA-242、SA-245、SA-258、SA-039、SA-049、SA-202`
依步驟 5「使用者可見任務沒有教學段落 → 寫交接單請 platform 補 docs/usage.md，補好後重跑」。
**Scope:** 在 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 為上列 33 個任務各新增使用方式教學段落（段落標題或內文需出現該 Task ID，讓 announce.py 的 usage_titles 能匹配）。
**Acceptance Criteria:** `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.7.0-rc.1 --dry-run` 輸出 `ANNOUNCE OK v0.7.0-rc.1 → wD:p12（dry-run，未送出）`；再執行不帶 --dry-run 輸出 `ANNOUNCE OK v0.7.0-rc.1 → wD:p12`。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/docs/usage.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/usage.md，了解既有教學段落格式（如 `### --verbose 旗標（對應 SA-018）`）。
2. 為上列 33 個任務各新增一個 `### <功能名>（對應 <TaskID>）` 教學段落，簡述使用方式。
3. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.7.0-rc.1 --dry-run`，確認輸出 `ANNOUNCE OK v0.7.0-rc.1 → wD:p12（dry-run，未送出）`。
4. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.7.0-rc.1`，送出 coordinator【版本更新】，貼 herdr 回傳 JSON 與 `ANNOUNCE OK v0.7.0-rc.1 → wD:p12`。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。docs/usage.md 在主 tree /home/ubuntu/Workspace/oh-my-moda/docs/usage.md，改檔用 Edit，old_string 從 Read 輸出逐字複製。changelog 已 commit 進 main，不再動 docs/changelog.md。
