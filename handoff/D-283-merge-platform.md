**Task ID:** D-283
**PR:** #800 https://github.com/wusung/oh-my-moda/pull/800
**分支：** D-283-arrow-keys-swe-20262403
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-283-arrow-keys-swe-20262403
**Head：** 7f7edef093cddc22d23019ecc04e8985adcd86d5
**標題：** D-283: 詢問中方向鍵與 Alt 組合鍵不再使答案無效
**開立：** task_pr.py 2026-12-24 23:43:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要

詢問中按方向鍵、功能鍵或 Alt 組合鍵，終端送出的 ESC 序列原樣進入答案，使之後的 `n` 被判為無效（REQ-316 FR-316-02／03、AC-316-04；D-218 驗收第 4 列）。

- `stdin_gate/answer.rs`（新）：`strip_sequences` 去除完整 CSI、SS3、Alt 組合（ESC＋可列印位元組）。
- 不完整的尾端 ESC 原樣保留，交給既有 `escape_pressed` 流程；Esc、Ctrl+C、Ctrl+D 路徑未改。
- 括號貼上 `ESC [200~`…`ESC [201~` 區段原樣保留，貼上內容處理不變。
- `prompt.rs::ask_line`：比對前套用去除；回傳值仍以原始位元組數判斷 EOF。
- `tests/terminal.rs`（D-149）：斷言改為新行為（序列不留在答案內）。

## 回顯殘留（triage §2.2）

未清除 `^[[A` 類回顯。原因：Enter 已換行，回顯位於已送出的列上，清除需上移游標跨行；且清除方式需動 ECHOCTL，屬 lead 範圍，本 PR 不改。殘留不影響答案判定。

## 驗證

- `cargo check --workspace --tests`：通過（exit 0）。
- `cargo test --workspace --no-fail-fast`：exit 0，4491 passed、0 failed、10 ignored、324 suites；含 d149_prompt_typeahead、d180_prompt_spoof、d184_approval_prompt、d184_file_change_prompt、d218_prompt_escape、sa210_fixed_bar、sa210_turn_status。
- `oh-my-moda-ui` stdin_gate 單元測試：answer 模組 7 項（CSI、SS3、Alt、不完整尾端、Esc 相鄰、貼上標記、一般答案）通過；PTY 子行程測試 `escape_during_the_prompt_interrupts_and_sequences_do_not` 通過。

## 未完成

- **PTY 驗收 `tests/acceptance/D-218.sh` a4 未在修正後建置上執行。** 本機 `cargo build -p oh-my-moda-cli --bin ommd` 被 cargo-gate 擋下（本機只放行 check／test；出版用 CI release-bin artifact）。需由 CI 產出的執行檔或 lead 裁決後補跑。
- 未執行 AC-316-06 其餘案例重跑（同上原因）。

## 文件

- `docs/notes/swe/` 內無 D-218、D-149、D-180 筆記（已檢查），未據以實作。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
