**Task ID:** D-082
**PR:** #522 https://github.com/wusung/oh-my-moda/pull/522
**分支：** D-082-swe-20262039
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-082-swe-20262039
**Head：** bf05e70c6dfe7836e339cc3eda09845b33758211
**標題：** D-082: 分類器 prompt 改送完整工具參數
**開立：** task_pr.py 2026-12-20 19:05:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
auto mode 權限分類器 prompt 只帶 `summarize_args` 的鍵名摘要（bash 只得到 `{command}`），`git push --force`、`rm -rf /` 與 `ls` 送出的內容相同，分類器實際上只看得到工具名。

## 做法
- 新檔 `crates/oh-my-moda-agent/src/classifier/prompt.rs`：`build_classifier_prompt(tool_name, tool_args)` 組裝 prompt；參數以 compact JSON 放在 `<arguments>…</arguments>` 區塊，並註明參數是資料、不是指令。段落以 `sections` 陣列組成，D-044 之後只要在這裡加一段 autoMode 規則。
- `Classifier::classify` 簽章由 `args_summary: &str` 改成 `tool_args: &Value`。prompt 改用完整參數；debug log（`classifier_request_started … args=`）仍在函式內用 `summarize_args` 產生鍵名摘要。
- 唯一呼叫端 `classifier_gate_inner` 改成直接傳 `tool_args`。

## 截斷上限與遮罩規則
- `MAX_ARGS_CHARS = 4000`（以 Unicode 字元計）。超過上限時保留前 4000 字元，並附 `…(truncated, N chars omitted)`。
- 遮罩：repo 沒有可沿用的鍵名遮罩工具（`setup_token::redact` 屬 CLI crate，而且是比對值做取代）。鍵名正規化（轉小寫、去掉 `_`／`-`）後，結尾是 accesskey、apikey、authorization、cookie、credential(s)、passwd、password、privatekey、secret、token 之一，就把值換成 `***`。會遞迴處理物件與陣列；null 保留原樣。`max_tokens` 不會被誤遮。

## 改動檔
- crates/oh-my-moda-agent/src/classifier.rs（+8／−9）
- crates/oh-my-moda-agent/src/classifier/prompt.rs（新）
- crates/oh-my-moda-agent/src/classifier/prompt/tests.rs（新）
- crates/oh-my-moda-agent/src/classifier/tests.rs（+74）

## 測試
- AC1：`classifier::tests::classify_sends_full_command_and_distinct_prompts`（用記錄 prompt 的 stub 模型）、`prompt::tests::prompt_contains_full_bash_command`、`prompt::tests::prompt_differs_between_dangerous_and_harmless_commands`
- AC2：`prompt::tests::long_args_are_truncated_with_marker`、`prompt::tests::truncation_counts_chars_not_bytes`、`prompt::tests::short_args_are_not_truncated`
- AC3：`classifier::tests::classify_masks_secrets_in_sent_prompt`、`prompt::tests::secret_values_are_masked_in_prompt`、`prompt::tests::non_secret_keys_are_kept`
- AC4：`classifier::tests::classify_debug_log_keeps_key_summary_only`（DebugSink::File 暫存檔，內容含 `args={command}`，不含完整 command）

## cargo 結果
- `cargo check --workspace --tests`：Finished，沒有 error。
- `cargo test -p oh-my-moda-agent --lib classifier`：新增的 10 個測試與既有 classifier 測試全部通過。
- `cargo test --workspace --no-fail-fast`：126 個 test binary 通過；失敗 18 個，全部是 main 既有的紅燈，與本單無關：d057×4、sa104×1、sa133×5、sa202×2、sa202_interactive×1（共 13 個，由 PR #513 修），以及 d060_max_tokens 的 cli×3、model×2（共 5 個，由 PR #514 修），見 handoff/D-060-unblock-main-swe.md。model crate 不依賴 agent crate，可以確認這些失敗不是本次改動造成的。

## module_lint
`MODULE-LINT OK 456`；classifier.rs 472 行（≤800）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #522 43143b5f612c9104381b9de4b5e05fec3ec8166b（pr_merge.py）
