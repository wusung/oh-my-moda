# Done 稽核裁決（lead，2026-12-24）

對象：/home/ubuntu/Workspace/oh-my-moda/docs/coordination/done-audit.md（2026-12-24 10:23:03，main 07c597831），①～⑥ 不一致 2 項。

**結論：2 項都維持 Done，不派 swe。** 核對方式：`git merge-base --is-ancestor <分支> main`、`git log main..<分支>`、各 worktree 的 `git status`、`git log <main／v0.10.0> --grep=<ID> -- oh-my-moda/crates`、驗收檔的 PM 判定。

| 類別 | ID | 理由 |
|---|---|---|
| 只有 ④：舊 swe 分支 | SA-060 | 三個 `SA-060-swe-ommd-handoff-location-defect-swe-*` 分支都已在 main 內，沒有 main 以外的 commit，內容是交接單位置的舊問題，與 ultrareview 無關。功能由 PR #448（62b367211）合入，v0.10.0 也有；PM 於 v0.9.0-rc.9 判定 PASS |
| ④ 舊 swe 分支、⑦ | SA-200 | ④：實作由 PR #82（14f8ff3bb）合入，v0.10.0 也有。四個分支中三個已在 main 內；`SA-200-swe-1121` 有 31 個 main 沒有的 commit，是 2026-12-06～09 沒有合入的舊輪實作與合併單修訂。⑦：PM 已於 2026-12-23 在 v0.10.0-rc.6 判定 PASS，之後 qa 又補了一段實測（同一版，結果 PASS），稽核因此把最後一段視為待判定；由 PM 處理，不影響 Done |

D-023 只有 ⑦ ❌，不在 2 項內，原因與 SA-200 的 ⑦ 相同。

分支與 worktree 的清理見 /home/ubuntu/Workspace/oh-my-moda/handoff/DONE-AUDIT-old-branches-coordinator.md。
