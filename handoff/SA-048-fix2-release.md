**Task ID:** SA-048-fix2
**From:** swe-1014
**To:** Platform
**Assignee:** Platform

**Background:** SA-048-fix（95c3a75，已部署、DEPLOY PASS）的測試造假修正：刪除 stray 檔 `oh-my-omda/tests/remote_control.rs`、將前綴驗證抽成 `validate_prefix`（行為/錯誤訊息不變）、重寫 `tests/remote_control.rs` 為真實呼叫真實實作＋assert_cmd e2e 拒絕案例。**本次僅測試/結構修正，不改變二進位行為。**

**Scope:** 依 platform 裁量決定是否需要重新部署；建議**不需要**重新部署（二進位行為未變，`validate_prefix` 與原內聯邏輯等價，錯誤訊息原樣保留）。

**Acceptance Criteria:** 若 platform 決定部署：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-048-fix2` 回報 `DEPLOY PASS <hash>`。若裁定不需部署，請於回覆中註明理由即可，並回報 lead。

**內容：**
- main hash: `905430e`（已 `git merge --ff-only` 併入 main，worktree/分支已清理，`git worktree list` 確認無殘留）
- 變更：`src/validate.rs`（新增）、`src/main.rs`（驗證區塊改呼叫 validate_prefix）、`src/lib.rs`（新增 `pub mod validate`）、`tests/remote_control.rs`（重寫）、`tests/remote_control.rs`（workspace 根 stray 檔，已刪）、`docs/test-reports/SA-048-fix.md`（重寫為事實版）、`docs/qa/SA-048-fix2.md`（新增）
- 驗證：`cargo test --workspace` 全綠（137 passed / 0 failed / 33 targets；rebase 後重跑確認）；e2e：`omd --remote-control --remote-control-session-name-prefix 'bad:prefix'`（設 `OMD_REMOTE_KEYS=test-key`）→ exit 1，stderr `--remote-control-session-name-prefix only allows [A-Za-z0-9._-]`
- 報告：`oh-my-omda/docs/test-reports/SA-048-fix.md`、`oh-my-omda/docs/qa/SA-048-fix2.md`

**Steps:** 1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/deploy-ommd.sh SA-048-fix2`（或回覆「無需部署」理由）

**Notes:** 本次無任何行為變更；部署純屬平台例行裁量。
