**Task ID:** D-196
**PR:** #718 https://github.com/wusung/oh-my-moda/pull/718
**分支：** D-196-swe-20262326
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-196-swe-20262326
**Head：** f900e6a89f94bb61631efabebdc2726508862a92
**標題：** D-196: PreToolUse hook 決策與 updatedInput 生效
**開立：** task_pr.py 2026-12-23 17:59:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
PreToolUse hook 改在權限判定之前執行，`allow`、`ask`、頂層 `approve`／`block` 與 `updatedInput` 開始生效（REQ-004 FR-004-07～10）。以前 hook 在核准之後才執行，只有 `deny` 有作用。

## 改動
- 一次工具呼叫只執行一次 hook，之後的規則、詢問與執行都用改寫後的參數。`run` 與 `run_streaming` 共用同一份結果。
- 所有符合的 hook 都執行完才合併，取最嚴格的決策。
- `allow` 不能略過 deny／ask 規則、危險命令拒絕、工作目錄與 worktree 限制、sandbox、受保護路徑、plan 模式，也不能在設定檔解析失敗時放行。
- `updatedInput` 依工具 schema 驗證，不合格就不執行。新增相依套件 `jsonschema`（關閉預設功能）。
- 格式寬鬆的 `deny` 仍擋下，並警告 Claude Code 不採用。

## 行為變更（changelog）
- hook 也會對之後被拒絕的呼叫執行；工具不存在時不執行。
- `ask` 會詢問；沒有人能回答時擋下。
- 核准工具改寫參數後不重跑 hook，deny 規則仍重驗。

## 測試
- 併入 main 後：`cargo check --workspace --tests` 通過；hooks、config、agent 三個 crate 1,628 項與 cli 相關 26 個測試檔 224 項通過；module_lint 通過。
- 併入 main 前的完整 workspace 測試有 3 項失敗：1 項因新順序調整測試設定，1 項是 stub 用了不存在的工具名稱，1 項重跑通過（研判為負載）。併入後沒有在本機跑完完整測試，請以 CI 為準。

## 審查時請注意
- `defer` 尚無效果，合併時暫排在 `ask` 之後，與 FR-004-10 的順序不同；否則會蓋掉另一個 hook 的 `ask`。SA-169 實作時對調。
- 既有斷言的變更與對應條文列在交接單 `handoff/D-196-swe-20262326.md` 的 Reply。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #718 854ef126c4379c75da261a694e8d2c2f968ae9b6（pr_merge.py）
