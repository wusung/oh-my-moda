**Task ID:** MAIN-CI-fail-d380a2b67009
**From:** 推進器（main_broken.py fix-dispatch，自動）
**To:** triage（wD:pF8）
**Background:** main 最新已完成的 push run（run 52599606002，commit d380a2b67009b889083bc1957f401cb94626f60d）CI 失敗，且沒有未修的 MAIN-CI-fail 單涵蓋（不是 task PR 合入造成，例：主 tree 直接 commit 的驗收腳本／文件）。失敗的 job／測試（ci-result.sh）：
> JOB build-test failure
> FAILED d235_worktree_state::l11_parallel_sessions_do_not_interfere
> CI FAIL 52599606002 tests=1 d235_worktree_state::l11_parallel_sessions_do_not_interfere
上次綠的 main push run 之後的 commit（上次綠 f7b2755b7e84）：
- d380a2b67 wusung：Merge PR #1000 merge 6e1435b into main（本機 main 同步，pr_merge.py）
- 6e1435b60 Wusung Peng：Merge pull request #1000 from wusung/SA-334-swe-20262649
- cf8fd6171 wusung：Merge PR #999 merge 0b6f0b4 into main（本機 main 同步，pr_merge.py）
- 0b6f0b47a Wusung Peng：Merge pull request #999 from wusung/D-202-swe-20262647
- 1deff3a56 wusung：handoff: 自動提交 7 張交接單（pump 規則 11）
- 6564c62f4 wusung：backlog: SA-395 改 In Progress；D-237/SA-307/SA-395 行為變更列入 v0.12.0 changelog
- b3468bf32 wusung：handoff: 自動提交 2 張交接單（pump 規則 11）
- 41df38d45 wusung：SA-395、REQ-020: 修訂條文與驗收條件
- 39b16984f wusung：deploy: ommd @ a94ea68b1 (BOOT-4 CC-ALLTOOLS D-004 D-008 D-009 D-015 D-016 D-018 D-019 D-020 D-021 D-022 D-023 D-025 D-025-swe-ommd-handoff-exe
- be9339893 wusung：SA-334: safe mode 停用 AGENTS.md 與自動記憶，背景工作階段重啟後仍有效
- b2d60cac8 wusung：D-202: Stop hook 的決策、繼續對話與 -p 輸出照 Claude Code（第 1 部分）
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha d380a2b67009b889083bc1957f401cb94626f60d --timeout 0 --require scripts-e2e,lint 2>&1 | tail -30`，貼真實輸出。
2. `git -C /home/ubuntu/Workspace/oh-my-moda log --format='%h %an %s' f7b2755b7e84..d380a2b67009` 找出肇事 commit 與角色。
3. 裁決：修正（寫 handoff/MAIN-CI-fail-d380a2b67009-verify-fail.md，推進器規則 10 以 swe-fix-start.sh 從 origin/main 開 swe；或交肇事角色在原處修正）或 revert（revert 也走 PR）。
4. 裁決與派出的單寫在本單 Reply。

## Reply

### 裁決（2026-12-30，triage；依 D-235-L11 工作流程單）

**判定：** 不穩定測試（git 工作tree 管理資料競態），非產品缺陷，不需修正，不另派 swe。

**根因：** `d235_worktree_state::l11_parallel_sessions_do_not_interfere` 是兩個會話在同一個 repo 同時反覆進出 worktree，git 本身的競態：a 移除自己的 worktree 時，git 讀取所有 worktree 管理資料；b 的 worktree 正在建立，`commondir` 還沒寫完，git 中止。錯誤訊息形如 `failed to read .git/worktrees/worktree-b4/commondir: Success`。這不是 ommd 產品碼缺陷，且 `exit_worktree_tool.rs`、`enter_worktree_tool.rs`、`worktree_access/` 在區間內均未被修改。

**證據：**
- `ci-result.sh`：build-test job 單一失敗 `d235_worktree_state::l11_parallel_sessions_do_not_interfere` run=52599606002。
- `handoff/D-235-L11-worktree-remove-race-pm.md`：已記錄此為已知偶發，錯誤為 git `commondir` 讀取競態，不擋 v0.11.0，D-235 不退回。
- D-261（192c7cd89）：已登記 defect，Low 優先度，修正方案為「在錯誤是讀取其他 worktree 管理資料失敗時短暫重試」，做法由 lead 決定。
- 區間內未修改 worktree 相關產品碼（`exit_worktree_tool.rs`、`enter_worktree_tool.rs`、`worktree_access/` 均無變更）。

**行動：** 不 revert、不另派 swe、不改產品碼。**偶發：** 測試為平行會話對 git worktree 管理資料的競態，重跑可能通過。若下一個 main run 綠，視為已修復，不派 swe（patrol.log 記一行「不派 swe：main 不是紅的…」）。修正（若有）依 D-261 backlog 排程，由 lead 決定。

**patrol.log：** 已記「MAIN-CI-fail-d380a2b67009 改判為不穩定測試（git worktree 管理資料競態），非產品缺陷，不 revert、不另派 swe」。

**不需修：** D-261 已登記 Low，不擋出版；修正由 lead 依 backlog 排程，與本單無關。

**不開 PR、不自行 revert、不自行改程式碼（triage §8.3 越權）。**