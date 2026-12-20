**Task ID:** D-070
**PR:** #509 https://github.com/wusung/oh-my-moda/pull/509
**分支：** D-070-swe-20261997
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-20261997
**Head：** 0a86747b897c6e061ec6fb411d35a7ab5577a511
**標題：** D-070: 明示 --permission-prompts auto 不走分類器、auto 模式警告與拒絕訊息如實
**開立：** task_pr.py 2026-12-20 22:56:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-070　**分支：** D-070-swe-20261997　**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-070-swe-20261997

## 本次修正（swe-20262053，退回原因：與 main 衝突，head 936685999）
- `git merge main`（98e4d5856，不 rebase）衝突兩處：
  - `agent/src/loop_.rs` 的 `use` 行：main 把 `stdin_echo_suspended` 改在 `loop_/prompt_answer.rs` 以完整路徑呼叫；本分支已把 `ClassifierDecision` 的比對搬進 `loop_/auto_gate.rs`。合併後 loop_.rs 兩個符號都不再使用，兩個匯入都拿掉，只留 `main_tool_arg` 與 `classifier_model_from_env`。
  - `scripts/module-baseline.json`：以 `module_lint.py --write-baseline` 取合併後的實測值，loop_.rs 1189（main 1196，下修）、loop_/tests.rs 971（與 main 相同）。
- 再合入 main 6dcc239cd（含 `classifier.rs`／`classifier/prompt.rs` 改動），無衝突；`auto_gate` 用的 `ClassifierDecision` 介面不變。
- 對合入後的 main，diff 只有 D-070 自己的 8 個檔。`MODULE-LINT OK 469`。筆記：`docs/notes/swe/D-070.md`（新增 `## 2026-12-20 swe-20262053`）。

```
0a86747b8 Merge branch 'main' into D-070-swe-20261997
a21def78d D-070: 合入 main（98e4d5856）解 loop_.rs use 行與 module-baseline.json 衝突（兩邊皆不再用的 stdin_echo_suspended／ClassifierDecision 匯入都拿掉；基準依實測 loop_.rs 1189）
936685999 D-070: 合入 main（8a1560d08）取得 #518 test_swe_facts_multi_wt 修正重跑 CI；build-test 13 項 no model configured 屬 main 既有失敗，本任務程式碼未改
7a5262a20 Merge branch 'main' into D-070-swe-20261997
bafe4e019 Merge branch 'main' into D-070-swe-20261997
7d77841da D-070: 合入 main（ae2eac83e）重跑 CI；scripts-e2e 失敗屬 main 027416557bdf 當時壞掉，本任務程式碼未改
07ac4a414 Merge branch 'main' into D-070-swe-20261997
99df6cde2 D-070: 合入 main 解 loop_.rs mod 宣告衝突（保留 accepted_program_gate 與 auto_gate，依字母序）
fc2876e6c D-070: 合入 main 解衝突；auto 模式說明改用 D-057 閘門版 apply_permission_mode，-p 旗標套用後才決定說明
b42e7ba57 D-070: 合入 main 解 setup.rs mod 宣告衝突；sa133 測試補 OMMD_MODEL（D-064 起無預設模型）
c4d756534 D-070: 明示 --permission-prompts auto 不走分類器、auto 模式警告與拒絕訊息如實
```

## 本機測試（合入 main 6dcc239cd 後）
- `cargo check --workspace --tests`：通過。
- `cargo test --workspace --no-fail-fast`：共 135 個 test result，1785 passed／5 failed。5 項都是 `d060_max_tokens`（cli 3、model 2），錯誤是 `no model configured`；這兩個測試檔與 main 相同，是 main 原本就有的失敗（D-064 拿掉預設模型後沒補 `OMMD_MODEL`），依範圍規則本任務不修，請 lead 另開單。
- D-070 相關測試全部通過：`loop_::auto_gate` 4/4、`setup::auto_mode_notice` 4/4、`sa133_unchecked_action` 7/7（含 d070_*）。
- 前一次全套跑（合入 98e4d5856 時）另有 sa201_paste_collapse 2 項、plugin install timed_out 1 項失敗，單獨重跑都通過（sa201 4/4、install 1/1），原因是並行負載下逾時；合入 6dcc239cd 後的全套跑沒有再出現。

## 問題
- `loop_.rs` 的 Auto 分支在 `decide()` 回 Allow 後一律呼叫分類器，不看 `prompts`。settings `defaultMode="auto"` 時，明示 `--permission-prompts auto` 仍被分類器拒絕（triage 實測 `classifier_request_deny`），與啟動警告「all tool calls are auto-approved」矛盾。
- 未明示時，分類器拒絕或不可用的 tool_result 沒寫原因與覆寫方式；啟動時也沒說明由分類器判定。

## 修法
- 新檔 `crates/oh-my-moda-agent/src/loop_/auto_gate.rs`：`prompts == Auto` 時直接放行（deny 規則、sandbox、安全閘、工作目錄圍欄仍優先拒絕）；其餘走分類器。拒絕／不可用時，tool_result 寫明原因與覆寫方式（`--permission-mode bypassPermissions`／`acceptEdits`，或 `--permission-prompts auto`）。
- 新檔 `crates/oh-my-moda-cli/src/setup/auto_mode_notice.rs`：閘門套用後 mode=Auto 且 prompts≠Auto 時，stderr 印一行 note（不含 auto-approved），每個行程最多一次。`-p`／app 入口在 `--permission-mode` 套用後（經 D-057 閘門版 `apply_permission_mode`）才決定說明。
- 不改分類器 prompt（SA-180），不 revert D-058。

## 驗收條件
- A：settings `defaultMode=auto` ＋ `--permission-prompts auto -p`：不呼叫分類器，工具執行成功（`d070_a_*`）。
- B：settings `defaultMode=auto` ＋ `-p`、未明示：stderr 有分類器說明；拒絕時 tool_result 含原因與覆寫方式（`d070_b_*`）。
- C：deny 規則在 `--permission-prompts auto` 下仍優先（`d070_c_*`）。

## 已知（不在本項）
- `-p` 預設的 `note: --print is non-interactive; tool calls denied by default` 在 auto 模式下會與分類器 note 同時出現，文字不夠精確；屬 D-006／D-057 範圍，未改。
- main 既有 5 項 `d060_max_tokens` `no model configured` 測試失敗（CI build-test 可能因此仍 FAIL），需另開單補 `OMMD_MODEL`，請 lead 裁決。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #509 8e49bbd4fc37f8a1baee12feb014b5bda402581e（pr_merge.py）
