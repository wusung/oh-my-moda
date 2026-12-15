**Task ID:** SA-011
**PR:** #182 https://github.com/wusung/oh-my-moda/pull/182
**分支：** SA-011-pm-accept
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-pm-accept
**Head：** 5006431b20dd7bf40dacfbcafc7fdbb289fe5861
**標題：** pm-accept 純文件重推（補純文件標記，重推 PR #175）
**開立：** task_pr.py 2026-12-15 16:09:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-011 pm-accept 純文件重推（第 3 輪）

**Task ID:** SA-011
**分支：** SA-011-pm-accept
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-011-pm-accept
**派工單：** handoff/SA-011-swe-20261435.md

### 本次修正與原因

SA-011 程式碼（--settings／--setting-sources／--strict-mcp-config，REQ-011 config layers）已由 PR #129 併入 main（2026-12-14，v0.6.0-rc.2 已發布含本任務）；本分支與 main 的 crates/ 無實際差異（`git diff main HEAD -- crates` 空），agent.rs 與 main 相同（668 行），2026-12-08 批次合併的 agent.rs 衝突為舊遺留，已 `git merge main` 同步（不 rebase）。

退回原因（SA-011-verify-fail.md，PR #182）：merge-guard FAIL，「task PR 不得改 handoff/（…handoff/SA-214-verify-fail.md……請 git checkout <merge-base> -- handoff/ 還原後重推）」。非本任務的交接單（SA-214-*、MAIN-SYNC-FAIL、PR-163、TASKPR）隨 `git merge main` 帶入 HEAD 與 main 內容不同，觸發 merge-guard 規則 6。本輪將 branch HEAD 的 handoff/ 全部回復為與 main 相同 blob，僅保留本任務的 handoff 記錄（SA-011-merge-platform.md、SA-011-verify-fail.md、SA-011-swe-20261435.md），並補寫 docs/notes/swe/SA-011.md 2026-12-15 筆記。

CI lint 49274179702 與 PR #129 為舊批次，已併入 main；本樹 `scripts/py/module_lint.py` 通過。
本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過。
只修本任務問題；未動其他分支或角色的檔案。

### Head commits (main..HEAD)

```
5006431b SA-011: 再次對齊 handoff/SA-214-* 與 main（main 於規則 11 自動提交後前進）
ad08d5c0 SA-011: merge-guard handoff 還原並補寫 2026-12-15 筆記
8962c278 Merge branch 'main' into SA-011-pm-accept
f349ea9f SA-011: pm-accept 純文件重推，歸檔 swe-20261432 筆記
764e5172 Merge branch 'main' into SA-011-pm-accept
0d304017 Accept SA-011: PASS（PM 判定）
```

### 驗收條件（oh-my-moda/docs/acceptance/SA-011.md；PM 判定 2026-12-15 14:20:25：ACCEPTANCE PASS）

- AC-011-01：`ommd --settings ./custom-settings.json --print "test"` 非 exit 2，訊息符合 ✅
- AC-011-02：`ommd --setting-sources user,project --print "test"` 非 exit 2，訊息符合 ✅
- AC-011-03／04／05：⏭ 需模型端點，本環境 127.0.0.1:4000 回 HTTP 402，不可觸達；非 REQ-011 實作缺陷（PR #129 已合入 main，CI Build PASS / Test PASS）。

**純文件：** 是
