**Task ID:** SA-246
**PR:** #66 https://github.com/wusung/oh-my-moda/pull/66
**分支：** SA-246-swe-20261244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
**Head：** ed42c70be7c7b8e8621a2c6d16a2cbc260f867c3
**標題：** permissions.webFetchAllowRulesSkipAsk 設定
**開立：** task_pr.py 2026-12-12 04:08:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-246
**分支：** SA-246-swe-20261244
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-246-swe-20261244
**原合併單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-246-merge-platform.md（PR-PER-TASK 積存合併單轉換；未經 platform 批次；舊單的豁免標記不沿用）
**backlog：** permissions.webFetchAllowRulesSkipAsk 設定：支援 `permissions.webFetchAllowRulesSkipAsk` 布林鍵（預設 false），為 true 時 WebFetch 對允許清單內的網站直接擷取，無需詢問使用者；未列入清單的網站仍依既有權限模式詢問或拒絕。REQ：docs/requirements/sa/REQ-246-web-fetch-allow-rules-skip-ask.md（SA 2026-12-12，CC 2.1.345 差距分析）

## commit（git log --oneline main..分支）
```
ed42c70b SA-246: 實作 permissions.webFetchAllowRulesSkipAsk 設定
```

## 變更摘要（git diff --stat main...分支）
```
 oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs           | 20 ++++++++++++-
 oh-my-moda/crates/oh-my-moda-agent/src/loop_/tests.rs     | 89 +++++++++++++++++++++++++++++++++++++++++++++++++++++++
 oh-my-moda/crates/oh-my-moda-config/src/settings.rs       | 11 +++++++
 oh-my-moda/crates/oh-my-moda-config/src/settings/tests.rs | 52 ++++++++++++++++++++++++++++++++
 4 files changed, 171 insertions(+), 1 deletion(-)
```
