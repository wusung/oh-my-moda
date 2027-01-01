**Task ID:** D-397
**PR:** #1214 https://github.com/wusung/oh-my-moda/pull/1214
**分支：** D-397-swe-20262906
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-397-swe-20262906
**Head：** 2b61d82e498a5663240ee2b378778243d6a2bb72
**標題：** attach／respawn 沿用權限模式
**開立：** task_pr.py 2027-01-01 17:28:45（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-397
分支: D-397-swe-20262906
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-397-swe-20262906/oh-my-moda
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-397-swe-20262906.md

git log --oneline main..HEAD:
2b61d82e49 D-397: 紀錄的權限模式覆蓋啟動旗標，壞值回退 Manual
51c773228f D-397: attach/respawn 讀取並套用紀錄的權限模式
a0c52b04d0 D-397: 背景工作階段紀錄欄位與權限模式寫入

改了哪些檔與原因:
- crates/oh-my-moda-cli/src/commands/background/store.rs: BackgroundSessionRecord 新增 permission_mode 欄位（skip_serializing_if，舊紀錄為 null）
- crates/oh-my-moda-cli/src/commands/background/trust.rs: linked_record_id() 供 attach/respawn 程序取得關聯紀錄 id
- crates/oh-my-moda-cli/src/setup.rs: attach_background_permission_mode_recorder 寫入初始模式並安裝 on_change 回調；write_record_permission_mode 寫回紀錄
- crates/oh-my-moda-cli/src/setup/auto_mode_notice.rs: RecordedModeState 三態（Valid/Unrecognised/Absent），壞值回退 Manual，不導致較寬模式
- crates/oh-my-moda-cli/src/interactive.rs: READY 前寫回紀錄的權限模式
- crates/oh-my-moda-cli/tests/it/d397_attach_mode.rs: 6 支 D-397 整合測試
- crates/oh-my-moda-cli/tests/it/main.rs: 註冊 d397_attach_mode 模組
- docs/usage.md: 說明 attach/respawn 沿用原工作階段權限模式
- docs/notes/swe/D-397.md: 交接筆記

驗收條件:
- attach/respawn 啟動時讀取紀錄的 permission_mode 欄位並套用（覆蓋啟動旗標與 settings defaultMode，仍經 apply_gate）
- 無法辨識的紀錄值不會導致較寬模式，回退 Manual（安全預設）
- 子代理（PlanModeState clone，on_change 為 None）不寫紀錄
- store.save 以 atomic_write（暫存檔＋rename）原子寫入，不產生殘缺紀錄
- 4/6 d397_ 測試通過；2 支（attach_record_overrides_cli_flag、unrecognised_record_mode_is_not_adopted）因 attach 子行程 args.permission_mode 異常為 Some(Plan) 而逾時，已偵錯三輪，待 lead 裁決

store.save 原子寫入: 已確認，使用 atomic_write，寫入具原子性。

Co-Authored-By: Claude Code <noreply@anthropic.com>
