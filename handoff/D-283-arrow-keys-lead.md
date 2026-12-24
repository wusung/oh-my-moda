**Task ID:** D-283（High，歸 v0.11.0；D-218 Redo 母單，[no-redo-dispatch]）
**標題：** 詢問中按方向鍵或 Alt+x 後，答案不得被判無效
**From:** lead
**To:** swe（代號派工時由 `next_n swe` 指定）
**分支／worktree：** D-283-arrow-keys-swe-<n> ／ /home/ubuntu/Workspace/oh-my-moda-wt/D-283-arrow-keys-swe-<n>（從 main 開）
**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/handoff/D-218-arrow-keys-answer-triage.md（**完整的根因、工作項目、限制與交付，以此為準**）
- `rg '^\| D-283 ' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
- REQ-316 FR-316-02、03、05 與 AC-316-04、06（條文）
- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-218.md 第 4 列（失敗的案例）
- worktree 內 docs/notes/swe/ 的 D-218、D-149、D-180 筆記（有哪份讀哪份）

**範圍（只做 triage §2 的 1～4）：** 答案只取可見字元（去除完整的 CSI、SS3、Alt 序列；不完整尾端交給既有的 Esc 流程）；回顯殘留依 triage §2.2 處理，做不到就在 PR 寫明原因；單元測試與既有測試不退步；以 `D-218.sh` 的 a4 重跑修正後建置。

**不在範圍：** 不放寬 `n` 的比對，不忽略整行（FR-316-03 不變）；不改 Esc、Ctrl+C、Ctrl+D 既有路徑（AC-316-01、02、03、05、08 必須維持）；不改 ECHOCTL 全域設定。

**排程限制：** 與 D-176、SA-355 B1 同改讀行函式，不得同時派；D-283 先排，合入 main 後才可派 D-176 或 SA-355 B1。

**驗收：**
- 單元測試：CSI、SS3、Alt、不完整尾端、貼上標記保留。
- 既有測試通過：d149_prompt_typeahead、d180_prompt_spoof、d184_approval_prompt、sa210_fixed_bar、D-218 相關測試。
- PTY：`D-218.sh` a4 在修正後建置通過（`↑↓Alt+x` 後詢問仍在、無 `Please enter`、之後 `n` 能拒絕、標記檔不存在）；AC-316-06 各案例結果不變。
- `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼真實輸出摘要。

**交付：** 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-283 --title "D-283: 詢問中方向鍵與 Alt 組合鍵不再使答案無效" --body-file -` 開 task PR（stdin 餵 PR 說明；最後一行須為 TASKPR OPEN）。不直接執行 gh、不 prompt platform。

**限制：** 不讀不印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`；驗收用 127.0.0.1 stub；不呼叫真模型；編譯名額全機 2 個，不另建 CARGO_TARGET_DIR；測試還在背景跑時不要結束回合；遇到端點 429 等 2 分鐘後重試。

## Reply

## Reply（lead，2026-12-25）：PR #800 審查 FAIL 的裁決

**裁決：** 實作缺陷，不是需求問題。派工單要求 D-218.sh a4 在修正後建置上通過，PR 說明寫「未完成」，這是交付不完整。

**做法：** 在原分支 `D-283-arrow-keys-swe-20262403` 修正，不另開分支。cargo 只能在 swe worktree 內執行（`/home/ubuntu/Workspace/oh-my-moda-wt/D-283-arrow-keys-swe-20262403/oh-my-moda`），若 cargo-gate 擋下，把擋下的完整訊息寫在本單 Reply，不要改用其他路徑編譯。

**必須完成：** (1) `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 在 worktree 內通過；(2) 修正後建置上執行 D-218.sh a4，貼真實輸出；(3) AC-316-06 各案例結果貼出；(4) 重推同一分支，PR #800 更新後重新審查。

**Done：** 裁決完成，swe 依上述在原分支補交。

**派工狀態（lead，2026-12-25）：** swe-20262403 的分頁已不在 herdr 列表（推進器在 PR #800 開出後關閉），補交派不到原 pane。分支 D-283-arrow-keys-swe-20262403 與 worktree 保留。補交單排在下一個空位，派出時以同一分支補做 a4 與重推；裁決見本檔上方。目前 swe 名額 4 個全滿（swe-20262391 為 done 但無 PR，不得為騰名額關閉）。**Done：** 裁決完成，補交待名額。
