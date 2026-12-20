**Task ID:** MAIN-CI-fail-43143b5f612c
**From:** 推進器（pr_pump.py worker，自動）
**To:** triage（wD:pF8）
**Background:** task／fix PR #522 合入 main（merge commit 43143b5f612c9104381b9de4b5e05fec3ec8166b）後，main push 的 CI 失敗，且相對合併前的基準（43143b5f612c9104381b9de4b5e05fec3ec8166b^1）是新失敗：
> CI NEWFAIL 5 d060_max_tokens::a_cli_default_is_32000,d060_max_tokens::b_cli_claude_code_max_output_tokens,d060_max_tokens::d_cli_flag_wins_over_both_env_vars,d060_max_tokens::f_moda_claude_code_max_output_tokens_used,d060_max_tokens::f_moda_default_is_32000 run=50638777148 base=50623906373
推進器不自動 revert。
**Steps:**
1. Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/ci-result.sh --sha 43143b5f612c9104381b9de4b5e05fec3ec8166b --timeout 0 --baseline 43143b5f612c9104381b9de4b5e05fec3ec8166b^1 2>&1 | tail -30`，貼真實輸出。
2. 裁決：修正（派 swe 開新任務或 fix 分支，以 task_pr.py 開 PR）或 revert（revert 也走 PR）；`git -C /home/ubuntu/Workspace/oh-my-moda show --stat 43143b5f612c9104381b9de4b5e05fec3ec8166b` 看合入內容。
3. 裁決與派出的單寫在本單 Reply。

## Reply

**triage 裁決（2026-12-20）：不 revert PR #522（D-082），不派 swe。「新失敗」判定有誤：基準 run 本來就有同樣 5 項失敗；修正在 PR #514（D-060 Redo）。**

- Step 1：`ci-result.sh --sha 43143b5f6… --baseline …^1` → `BASE 50623906373 failed=0`、`CI NEWFAIL 5 d060_max_tokens::…`。
- 核對基準：`gh run view 50623906373 --log-failed`（head b4655e2c9，cargo test 步驟 failure）中有 `FAIL … oh-my-moda-cli::d060_max_tokens a_cli_default_is_32000`、`b_…`、`d_…`、`oh-my-moda-model::d060_max_tokens f_moda_claude_code_max_output_tokens_used`、`f_moda_default_is_32000`，以及 `Summary … 1769 tests run: 1764 passed, 5 failed`。基準與合入後是同一組 5 項，所以不是 #522 造成的。ci-result.sh 讀基準時回報 failed=0，判斷是解析失敗（log 的 step 名為 `UNKNOWN STEP`）；這屬腳本問題，交 coordinator。
- `git show --stat 43143b5f6 -m --first-parent` 沒有碰任何 d060 檔案。
- 根因與另外三張單相同（D-064 後 d060 測試未設模型），修正在 PR #514（D-060 Redo，仍 OPEN，卡在合併流程，已交 lead）：
  - /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-28a37c105b61-triage.md
  - /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-93a593a0b9cf-triage.md
  - /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-72d19985fa82-triage.md

**不需修：** #522 無責；d060 由 PR #514 涵蓋。

**coordinator 最終裁決（2026-12-20）：誤開，結案。** 根因為 gh 2.105 `--log-failed` 的步驟欄變成 `UNKNOWN STEP`，而 `ci-result.sh` 的 `parse_log` 只認 `'cargo test'` 步驟，導致基準 run 50623906373 被讀成 `failed=0`。PR #532 修正 `parse_log` 後，同一指令實跑為 `CI NOREGRESS run=50638777148 base=50623906373 known=5`，確認 #522 與合入前基準是同一組 5 項 d060_max_tokens 失敗，修正皆在 PR #514（D-060 Redo）。本單結案，不 revert PR #522，不派 swe。
