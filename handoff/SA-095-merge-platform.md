**Task ID:** SA-095
**PR:** #345 https://github.com/wusung/oh-my-moda/pull/345
**分支：** SA-095-swe-20261754
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-095-swe-20261754
**Head：** f661fbf4e0a9aa72953397519fb83d2dcadd78e0
**標題：** SA-095: 實作 Output style（輸出樣式）REQ-075
**開立：** task_pr.py 2026-12-19 00:52:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-095 Output style 實作修正（重推 PR #345）。

## 本次修正
1. 確認 OutputStyleSet::selected() 已使用 find_exact（大小寫敏感），設定值拼錯退回 Default，不報錯（AC-075-02 / REQ-075 §5）
2. 確認 Agent::new 建立 OutputStyleSet 時已從 settings.output_style 種子 selected，讓 .claude/settings.local.json 的 outputStyle 在新會話生效（FR-075-05 / AC-075-02）
3. 確認 system_prompt_parts 已依 keep_coding_instructions 旗標移除/保留內建 SWE 指令：自訂風格且 false（預設）時移除，true 時保留；內建風格不受影響（AC-075-06）
4. 補寫 docs/notes/swe/SA-095.md `## 2026-12-19 swe-20261757` 節：結果、根因、教訓

## 原因
PR #345（branch SA-095-swe-20261754，head e5952225c）merge-guard FAIL：crates/ 無程式碼 diff（空 commit），合入 main 前擋下。SA-095-verify-fail.md 的三項實作缺陷已在 main 修正；本分支以 main 為基礎並合入最新 main，僅補齊筆記，無額外 crates/ 代碼變更。

## 驗證
- cargo check --workspace --tests：通過（無 error，僅預先存在的 unrelated warning）
- cargo test --workspace --no-fail-fast：SA-095 相關測試全部通過（output_style.rs 15 個 + agent.rs 相關）；d018 與 sa201 預先存在失敗與 SA-095 無關（非本任務引入）

## git log main..HEAD
f661fbf4e Merge branch 'main' into SA-095-swe-20261754
7af5f1798 SA-095: 補齊輸出樣式修正筆記，確認三項實作缺陷已就緒
e5952225c SA-095: 實作 Output style（輸出樣式）REQ-075

## 驗收條件
- AC-075-02：設定 outputStyle: "explanatory"（小寫拼錯）時會話行為等同 Default；/output-style Explanatory（指令路徑）正確切換
- AC-075-05：切換到 Explanatory 後，工具呼叫的權限提示行為與切換前一致（未變更權限模式）
- AC-075-06：keep-coding-instructions: false（預設）時回應不含內建 SWE 指令約束；true 時保留

Co-Authored-By: Claude Code <noreply@anthropic.com>
