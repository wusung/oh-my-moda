**Task ID:** SA-390
**PR:** #1049 https://github.com/wusung/oh-my-moda/pull/1049
**分支：** SA-390-swe-20262707
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-390-swe-20262707
**Head：** ce41e6c7d09dbd33a21abca63657fade6a524a97
**標題：** 代理定義檔的 skills、omitClaudeMd、initialPrompt 生效
**開立：** task_pr.py 2026-12-31 01:39:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-390：代理定義檔的 `skills`、`omitClaudeMd`、`initialPrompt` 生效（REQ-332）。

行為變更：
- `skills`：作為子代理執行時，啟動前載入這些技能的全文，接在委派內容之後，最多 32 個。
- 找不到、設定了 `disable-model-invocation`、已停用、被 `Skill` deny 規則擋下的技能會略過並警告，代理照常啟動。
- 技能的內嵌命令沒有獲准或執行失敗時，代理不啟動，`Agent` 工具回傳原因。
- `omitClaudeMd: true`：子代理只載入 managed 層的指示檔。
- `initialPrompt`：以 `--agent` 作為主會話執行時，放在第一則使用者訊息之前；恢復會話時不再送出。
- 內建的 `explorer`、`plan` 子代理不載入指示檔。

與 Claude Code 的差異：被 `Skill` deny 規則擋下的技能不會預載入。

測試（GitHub Actions）：
- oh-my-moda-agent `--lib` 1388 項通過（run 52779389910，commit `a95fcb750`；之後只改 CLI 的測試與文件）
- 以下為 oh-my-moda-cli，commit `39c496e6d`（併入 main 之前）：
  - `sa390_` 13 項通過（run 52785687579）
  - `sa381_` 28 項通過（run 52786156675）
  - `sa340_` 29 項通過（run 52786548091）
  - `sa035_` 55 項通過（run 52787123656）
  - `sa331_` 12 項通過（run 52787626349）
  - `sa182_` 23 項通過（run 52788148580）
  - `d103_` 29 項通過（run 52788626771）
  - `agent_prompt` 21 項通過（run 52789146885）

併入 main 時解了 `tool/agent/listing/tests.rs` 一處衝突（兩邊新增的欄位都保留）。合併後的完整測試由本 PR 的 CI 執行。

對 head `f666fd9a9` 審查意見的查證（程式未改，只併入 main）：
- 「`load_into` 移除了 `write_claude_md`」：該呼叫仍在 `agent/claude_md_load.rs` 第 22 行。`omit_claude_md_leaves_only_managed_instructions` 在該 head 的 CI 通過。
- 「`run_delegated(exec_agent, …)` 缺少 `&`，無法編譯」：這裡的 `exec_agent` 是函式參數，型別本來就是參考（呼叫端傳 `&mut exec_agent`）。該 head 的 build-test 通過，7729 項測試全部通過。

`docs/usage.md` 已更新。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1049 92ea8168166049e20c17fee5f798a4608d0365cf（pr_merge.py）
