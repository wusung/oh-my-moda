**Task ID:** D-313
**PR:** #955 https://github.com/wusung/oh-my-moda/pull/955
**分支：** D-313-swe-20262586
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-313-swe-20262586
**Head：** 321d5c705d73456ec3fb93ddb0e6f407dd1bb012
**標題：** D-313: 子代理使用主會話當下的權限模式
**開立：** task_pr.py 2026-12-29 10:46:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-313（High，安全）
**分支：** `D-313-swe-20262586`
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-313-swe-20262586`
**交接單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-313-swe-20262595.md`

## 本次修正（PR 檢查沒過：與 main 衝突）

- 退回原因：PR #955 與 main 衝突（`handoff/D-313-verify-fail.md`）。
- 根因：分支開出後 main 已合入 PR #953（SA-355）；兩邊都改了 `tool/agent.rs` 的子代理建立段與 `tests/it/main.rs` 的清單。
- 處理：`git merge main`（未 rebase），解衝突：
  - `tool/agent.rs`：`invoke` 採 `new_subagent`；`new_subagent` 改走 `new_agent`，保留 SA-355 的 `session_rules`，同時沿用父 `plan_mode` 並移除 EnterPlanMode／ExitPlanMode。
  - `tests/it/main.rs`：`d313_subagent_mode` 與 `d315_mcp_denied_message` 兩行都保留（字母序）。
  - `docs/notes/swe/SA-355.md`：子代理模式改為與主會話共用（D-313）。
- 功能範圍未變；退回檔只列衝突，無其他未做項目。

## 驗收條件

- (a)、(c) 修正前失敗、修正後通過；(b) 前後都通過。（修正前的失敗：run 52421740125、52422101169）
- 兩條建立路徑、巢狀子代理都有測試。
- 子代理無法改變父會話的權限模式（無 EnterPlanMode／ExitPlanMode，含 `--tools` 明列）。

## 測試（GitHub，合併後 head 321d5c705）

- `oh-my-moda-cli d313_`：7 passed（run 52435033559）
- `oh-my-moda-cli sa355_`：22 passed（run 52435232641）
- `oh-my-moda-agent --lib subagent`：32 passed（run 52435473255）
- 先前驗證（產品碼未變）：`sa348_` 53 passed（run 52427821359）、`sa203_` 4 passed（run 52428074408）、`plan_mode` 2 passed（run 52428970671）
- `sa035_`、`sa348_`：由完整 CI 驗證

## git log --oneline main..HEAD

```
321d5c705 D-313: 解衝突（merge main，含 PR #953 SA-355）；子代理沿用父 plan_mode 與 session_rules
5aae6f987 D-313: 筆記更新（(d)(e) 單元測試與最終 run 編號）
853ac1fd9 D-313: 單元測試改用 agent/tests.rs 的共用 HOME_LOCK
7192dbec8 D-313: 單元測試 (d) 執行中切換、(e) build_exec_agent 沿用模式
1a86a9796 D-313: 文件與筆記：子代理沿用父會話當下的權限模式
9b1a0afee D-313: 還原 (c) 診斷碼；(c) 拒絕改送 \x04（與 (f) 相同）
39009247a D-313: 診斷 (c) n 之後的輸出（暫時，之後移除）
8602f1cdf D-313: (c) 以 prompt.unfolded() 斷言 Plan mode 詢問（提示折行）
e17d09259 D-313: (c) 改為 Plan mode 詢問後送 n，不斷言 not executed: plan mode
7f5d7895f D-313: 還原 (c) 診斷碼；(c) 改為詢問後核准仍不寫入；補 (f) 巢狀、(g) 明列 tools、(h) 斷言子代理收到提示
70d79d666 D-313: 診斷 (c) 卡住的輸出（暫時，之後移除）
e1ae35de4 D-313: 測試 (g) 子代理無計畫模式工具、(h) 子代理斜線提示不改父模式
7d38a2993 D-313: 子代理建立抽成 AgentTool::new_subagent，修 module_lint invoke 101 > 100
987e09b13 D-313: subagent 沿用父會話當下的權限模式
3d2460953 D-313: 重現測試修正－(c) 取第 3 個請求並檢查 plan 拒絕訊息；(a) 確認詢問指向子代理的 Write
810f53d66 D-313: 重現測試－會話中切換權限模式後子代理仍用啟動時模式
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #955 4884f44ed71d3813478ae458ce728b8bd89c4af7（pr_merge.py）
