**Task ID:** SA-346
**PR:** #1058 https://github.com/wusung/oh-my-moda/pull/1058
**分支：** SA-346-swe-20262717
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-346-swe-20262717
**Head：** 6ec95faf1d1bc67e2ce1c0a2b1aaab3cbfea4113
**標題：** PermissionRequest hook：代替使用者回答權限詢問
**開立：** task_pr.py 2026-12-31 12:07:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-346（REQ-309 FR-309-13、14、16；AC-309-09）
**分支：** SA-346-swe-20262717
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-346-swe-20262717.md、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-346-verify-fail.md

## 結果

ommd 即將詢問使用者，或 `-p` 因沒有人能回答而即將拒絕時，先執行 `PermissionRequest` hook。hook 可以核准、拒絕，或改寫參數後核准。

- 互動模式中詢問畫面與 hook 同時進行，先決定的生效。hook 先決定時關閉詢問畫面；使用者先回答時終止 hook。
- 任一個 `deny` 立即拒絕；否則全部完成後有 `allow` 就核准。
- `interrupt: true` 結束回合：不再請求模型，其餘工具不執行，`-p` 結束碼 1。
- 改寫後的參數會重新檢查規則與格式；符合 ask 規則時由使用者回答。
- 關鍵路徑刪除、每次都要確認的刪除或覆寫，只有使用者能核准，hook 的 `allow` 無效並警告。
- `updatedPermissions`（FR-309-15）留到下一張 PR，目前警告並忽略。

## 上次審查與 CI 失敗的原因

hook 的比對與輸入直接用 ommd 的工具名稱 `bash`，`matcher: "Bash"` 永遠不符合，造成 17 項整合測試失敗。已改用 `claude_tool_name` 換成 Claude Code 的名稱。

同時依 AC-309-09（2026-12-31 訂正）處理結束碼：exit 2 不算失敗，輸出的 `allow` 有效，`onFailure: "block"` 也不影響它；exit 1 等其他非 0 結束碼是失敗，設了 `onFailure: "block"` 時拒絕。

lint 失敗（函式超過 100 行）已修正。

之後的 CI（run 52889441127）有 5 項子代理測試因堆疊溢位中止：子代理在父代理的堆疊上執行，權限詢問的 future 內嵌在每次工具呼叫裡，每層多占一份。已改為放在堆上（`ask_permission`）。

## 位置

- 判定：`oh-my-moda-hooks/src/hook/permission_request.rs`
- 與詢問同時執行、改寫參數：`oh-my-moda-agent/src/loop_/permission_request.rs`
- 關閉單一詢問：`oh-my-moda-ui/src/stdin_gate/cancel.rs`
- 使用說明：`docs/usage.md`「代替使用者回答權限詢問：`PermissionRequest`」；筆記：`docs/notes/swe/SA-346.md`

## 測試

GitHub Actions（quick-test）：

| 範圍 | 結果 | commit | run |
|---|---|---|---|
| oh-my-moda-cli `sa346_` | 100 passed | 655b12941 | 52880016953 |
| oh-my-moda-hooks `--lib` | 204 passed | a165262ff | 52877536994 |
| oh-my-moda-agent `--lib` | 1468 passed | a165262ff | 52877738085 |
| oh-my-moda-ui `--lib` | 通過 | a165262ff | 52878025433 |
| oh-my-moda-cli `d196_` | 49 passed | a165262ff | 52878175438 |
| oh-my-moda-cli `d217_` | 13 passed | a165262ff | 52878476816 |
| oh-my-moda-cli `sa171_` | 7 passed | a165262ff | 52878756750 |
| oh-my-moda-cli `d201_` | 9 passed | a165262ff | 52879010214 |

`sa346_` 在 a165262ff 有 1 項失敗（run 52877156684）：測試把訊息中的工具名稱寫成 `bash`，實際是 `Bash`。655b12941 只改測試這一行。

上列測試在併入 main 之前執行。併入 main 並修正堆疊溢位之後，重跑：

Commit `3839ab8c1`：

- oh-my-moda-agent `subagent`：52 項通過（run 52893085297）
- oh-my-moda-agent `d293_`：1 項通過（run 52893347091）
- oh-my-moda-agent `d292_`：2 項通過（run 52893581445）
- oh-my-moda-cli `sa346_`：100 項通過（run 52893815601）

完整測試以本 PR 的 CI 為準。

**純文件：** 否
**大量刪除：** 否



再次併入 main（commit `6ec95faf1`）後重跑；前一次 CI 只有 `d144_readonly_bash::read_rules_restrict_commands_under_any_name` 失敗一次：

- oh-my-moda-agent `subagent`：52 項通過（run 52897574202）
- oh-my-moda-agent `d293_`：1 項通過（run 52897772085）
- oh-my-moda-agent `d292_`：2 項通過（run 52898014607）
- oh-my-moda-cli `d144_`：11 項通過（run 52898240544）
- oh-my-moda-cli `sa346_`：100 項通過（run 52898478276）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1058 2a17c8da722f521c208c67899ec648aa4a0d1ecc（pr_merge.py）
