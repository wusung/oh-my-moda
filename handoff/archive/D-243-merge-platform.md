**Task ID:** D-243
**PR:** #789 https://github.com/wusung/oh-my-moda/pull/789
**分支：** D-243-swe-20262387
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-243-swe-20262387
**Head：** d570131d0b37e1c7468de443a87cf683d556b4f0
**標題：** D-243: 狀態列的上下文用量改以最近一次回應計算
**開立：** task_pr.py 2026-12-24 20:11:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
狀態列的 `context_window` 改以主對話最近一次模型回應計算，不再逐輪累加（REQ-076 FR-076-08，目標 v0.12.0）。

**本次修正（重推）**
- 併入 main 解衝突：唯一衝突 `docs/usage.md`，採用 main 較新的 `cost.total_cost_usd` 說明（D-279）。
- main 於本次併入後再前進，已再次併入（merge commit `d570131d0`），本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆通過（4484 passed，0 failed）。

**改動**
- `Usage` 加入兩個快取 token 欄位；串流、非串流、transcript 與 `assistant` 事件都帶上。舊 transcript 沒有這些欄位時視為 0。
- 百分比的分母為自動壓縮視窗，關閉時為 `context_window_size`。
- 第一次回應前，以及自動壓縮後到下一次回應前，百分比與 `current_usage` 為 `null`；內建狀態列顯示 `ctx --`。
- 端點沒有回報用量，或回覆被中斷時才估算。
- `cost.*`、`/usage`、goal 花費與 `-p` 結果的數值不變。

**行為變更：** 自訂狀態列腳本須處理 `null` 百分比。

**測試**
- 新增 `d243_statusline_context.rs` 13 項：修正前 12 項失敗，`cost` 對照項通過；修正後全部通過。
- 完整 workspace 測試於 d570131d0 通過（log：`/home/ubuntu/ommd-sandbox/D-243-test2.log`）。doctest 未在本機執行。
- 三個既有測試因 FR-076-08 調整，清單見交接單 Reply。

**限制：** `/compact` 指令尚不存在（SA-347），壓縮後的行為只以自動壓縮驗證。

## lead 裁決（2026-12-26，STALE 稽核回覆）
- PR #789 state: CLOSED，未合併，head `d570131d0` NOT in main。
- 但 D-243 實作 commit `9fa0a81bc` 已在 main（已核對 `git merge-base --is-ancestor 9fa0a81bc main` PASS），透過 PR #784 併入 main `24642ac13`。D-243 實作已合入，不需重開 PR #789，不續做 swe。
- D-243 backlog 狀態維持 In Progress（合入≠Deployed），等 rc 部署 PASS＋task_in_tag 核對後才標 Deployed。
- task PR #789 已關閉，PR 紀錄保留於本單，不移 handoff/archive/（實作已合入，非撤下案）。
- **Done：** D-243 merge 單結案，無 lead 待辦。
🤖 Generated with [Claude Code](https://claude.com/claude-code)

### 稽核回覆（lead，2026-12-26，本輪）
- PR #789 已關閉（未合併），但 D-243 實作 commit `9fa0a81bc` 已併入 main（透過 PR #784，commit `24642ac13`），`git merge-base --is-ancestor 9fa0a81bc main` PASS。
- D-243 backlog 維持 In Progress（合入≠Deployed），等 rc 部署 PASS＋task_in_tag 核對後才標 Deployed。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，D-243 merge 單結案。

### lead 稽核回覆（本輪，2026-12-26 稽核）
- 確認裁決不變：PR #789 CLOSED（未合併），但 D-243 實作 commit `9fa0a81bc` 已併入 main（透過 PR #784，commit `24642ac13`，`git merge-base --is-ancestor 9fa0a81bc main` PASS）。
- 不需重開 PR #789，不續做 swe。backlog 維持 In Progress（合入≠Deployed），等 rc 部署 PASS＋task_in_tag 核對。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，D-243 merge 單結案。

### lead 稽核回覆（本輪，2026-12-27 稽核）
- 確認裁決不變：PR #789 CLOSED（未合併），D-243 實作 commit `9fa0a81bc` 已併入 main（透過 PR #784，commit `24642ac13`，`git merge-base --is-ancestor 9fa0a81bc main` PASS）。
- Worktree 已 commit docs/notes/swe/D-243.md（e186ea4c0），tab wD:t393 已關閉。
- 不需重開 PR #789，不續做 swe。backlog 維持 In Progress（合入≠Deployed），等 rc 部署 PASS＋task_in_tag 核對。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，D-243 merge 單結案。

### lead 稽核回覆（2026-12-27 再稽核，推進器稽核回覆）
- 確認裁決不變：PR #789 CLOSED（未合併），D-243 實作已併入 main（PR #784，commit `24642ac13`），tab wD:t393 已關閉，swe 名額已釋放。
- 本單無 lead 待辦。**Done：** STALE 稽核確認完成，D-243 merge 單結案。

### work_audit 稽核回覆（lead，2026-12-27）
- audit 以 `task PR #789 沒有 OPEN PR` 判 STALE，但此為 stale 證據：D-243 實作 commit `9fa0a81bc` 已透過 `git merge-base --is-ancestor 9fa0a81bc main` 核實在 main 內（PR #784，merge `24642ac13`）。
- 裁決維持：不需重開 PR #789，不續做 swe。backlog 維持 In Progress（合入≠Deployed），等 rc 部署 PASS＋task_in_tag 核對後才標 Deployed。
- 本單無 lead 待辦。**Done：** work_audit 稽核確認完成，D-243 merge 單結案。

### lead 最終確認（2026-12-27，回覆 propagator 7 項稽核）
- 確認裁決不變：PR #789 CLOSED（未合併），head `d570131d0` 不在 main；但 D-243 實作 commit `9fa0a81bc` 已併入 main（透過 PR #784，merge `24642ac13`，`git merge-base --is-ancestor 9fa0a81bc main` PASS）。不需重開 PR #789，不續做 swe。
- backlog D-243 維持 In Progress（合入≠Deployed），等 rc 部署 PASS＋task_in_tag 核對後才標 Deployed。
- 本單無 lead 待辦。**Done：** STALE 稽核最終確認完成，D-243 merge 單結案。
