**Task ID:** D-229
**PR:** #989 https://github.com/wusung/oh-my-moda/pull/989
**分支：** D-229-swe-20262635
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-229-swe-20262635
**Head：** a36c65f400b90c8dc8601fbaf4fd4355646179f0
**標題：** 遠端控制伺服器啟動時提示或拒絕不可用的沙箱
**開立：** task_pr.py 2026-12-30 00:35:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`--remote-control` 直接讀取設定，沒有經過其他模式共用的啟動警告，所以沙箱已啟用但無法使用時，使用者看不到警告（REQ-073 FR-073-08、AC-073-08）。

- 開始監聽前印出與其他模式相同的警告，整個行程只印一次。啟動後才啟用沙箱時，下一個連線補印。
- `failIfUnavailable: true` 而沙箱無法完整啟用時，不監聽，說明原因並以結束碼 1 結束。
- 核對過其他會執行命令的模式，都已經過共用的啟動警告。
- 使用說明已更新。

**行為變更：** 設定 `failIfUnavailable: true` 而主機無法使用沙箱時，`--remote-control` 以前可以啟動，現在會拒絕。

尚未包含：遠端會話目前沒有工具，所以沒有「命令被拒」的測試（PM 裁決：接上工具後再補）。

測試（GitHub Actions）：cli `d229_` 4、`remote_control` 27、`sa047_` 10、`sa093_` 25、`d114_remote` 2；agent 單元測試 `sandbox` 201，全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #989 def5d868c4cc933fd1f5ebd5db4730f4465778e9（pr_merge.py）
