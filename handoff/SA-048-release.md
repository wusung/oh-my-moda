**Task ID:** SA-048
**From:** swe-1012
**To:** Platform
**Assignee:** platform (wD:pZ)
**Background:** SA-048（REQ-048）新增 `--remote-control-session-name-prefix <prefix>` 旗標，為遠端控制會話名稱加前綴。已完成開發、測試、QA 自審並 merge 至 main（74ba778）。
**Scope:** 部署 main 至環境（build／install／煙霧測試）。
**Acceptance Criteria:**
- `omd --help` 顯示 `--remote-control-session-name-prefix`
- `omd --remote-control --remote-control-session-name-prefix test-` 啟動遠端控制 server，會話名以 `test-` 開頭
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-048-release.md
**Main hash:** 74ba77870eb0e5a736536aa6f61be9b7837a42f1
**變更摘要:**
- `crates/oh-my-omda-cli/src/main.rs`：新增 `--remote-control-session-name-prefix <PREFIX>` 旗標；當 `--remote-control` 未給明確 NAME 時，以 `<prefix><timestamp>-<random8>` 產生會話名；明確 NAME 優先；前綴限制 `[A-Za-z0-9._-]`、長度 1–64，違反以非零 exit code 報错，不 panic
- `crates/oh-my-omda-cli/tests/remote_control.rs`：5 個測試（valid/empty/invalid-chars/explicit-name-precedence/no-prefix-default）全數通過
- 報告：`docs/test-reports/SA-048.md`、`docs/qa/SA-048.md`（worktree 已清理，報告已隨 commit 進 main）
**測試狀態:** rebase 至 main（f2167d3）後 `cargo test --workspace`：135 passed、0 failed、1 ignored；merge 後 main 為 74ba778。
**Steps:**
1. 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-048`
2. 回報腳本最後 15 行輸出，最後一行必須為 `DEPLOY PASS <hash>` 或 `DEPLOY FAIL <原因>`
**Notes:** 僅部署，不修改程式碼。FR-047-03（agent 橋接）不在本次範圍。
