**Task ID:** D-221
**PR:** #726 https://github.com/wusung/oh-my-moda/pull/726
**分支：** D-221-swe-20262338
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-221-swe-20262338
**Head：** f5ced90657cfd7e57212499a3d91ab303efdc444
**標題：** respawn 測試在重啟前記下請求基準，修正偶發逾時
**開立：** task_pr.py 2026-12-23 19:34:41（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`ac24_trusted_respawn_does_not_ask` 偶發等滿 60 秒逾時，讓無關 PR（#650、#614）的 CI 失敗。只改測試，不改產品碼。

- **Task ID：** D-221
- **分支：** D-221-swe-20262338
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-221-swe-20262338
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-221-swe-20262338.md
- **Commit：** f5ced9065 D-221: respawn 測試在重啟前記下請求基準，只數 SLOW 請求

## 原因
測試在 `respawn` 返回後才讀請求數當基準。新行程的請求若先到，次數不再增加，條件永遠不成立。備用條件 `hits() >= 4` 也不可靠：舊行程可能還沒送出請求就被結束，總數只有 2。

實測每個行程只送一個含 `SLOW` 的請求，重啟後的行程確實有送出，產品行為正常。

## 修改
- `tests/d114_support/mod.rs`：新增 `wait_slow_requests`，只數含 `SLOW` 的請求（不計啟動時的 `GET`），逾時訊息附基準與目前次數。
- `tests/d114_respawn.rs`：先等舊行程的請求到齊並記下基準，再重啟；移除 `hits() >= 4`。

## 驗收
- AC1：在 `respawn` 返回後延遲 5 秒，舊寫法失敗，新寫法通過。
- AC2：讓重啟後的行程不送模型請求，新寫法失敗：`SLOW 請求：基準 1，目前 1`。暫時改動已還原。
- AC3：該測試連跑 50 次（2 組同時），全部通過。
- AC4：`d114_respawn` 6 項、`d114_background` 9 項全過；其他測試未改。
- AC5：`cargo check --workspace --tests` 與 `module_lint.py` 通過。

本機未跑完整 workspace 測試（交接單指定由 CI 判定）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #726 992cc35ec51b612ca227b5d107f0544ede7f657e（pr_merge.py）
