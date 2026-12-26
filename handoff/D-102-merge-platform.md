**Task ID:** D-102
**PR:** #861 https://github.com/wusung/oh-my-moda/pull/861
**分支：** D-102-swe-20262489
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-102-swe-20262489
**Head：** da5e5d567ee3de60eba201e40537813b3d7ada07
**標題：** 頂層 /<外掛技能> 三種來源皆可觸發（Redo 驗收失敗修正）
**開立：** task_pr.py 2026-12-26 22:59:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-102
分支: D-102-swe-20262489
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-102-swe-20262489
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-102-swe-20262489.md
main..HEAD:
da5e5d567 D-102: Redo 驗收失敗修正（頂層 /<外掛技能> 三種來源皆可觸發）

改了哪些檔與原因：
- docs/notes/swe/D-102.md：補「2026-12-26 swe-20262489 Redo」一節，記錄 QA 退回項目（#1～#3 ❌）、根因（頂層分派不查 skill_manager）、教訓。代碼修正（slash_commands.rs 頂層分派以 skill_manager 共用與 /skill 同一查找路徑；interactive.rs top_level_skill_prompt 將技能內文送進同一回合；SlashCommandHandler::handle_command 同步主會話 skill_manager 至暫存 agent）已入樹於前述部署 commit，並已驗證與 main 的 slash_commands.rs、interactive.rs 位元組相同，此次僅補交接單規定的 Redo 筆記。

驗收條件（docs/acceptance/D-102.md）：
- #1／#2／#3：頂層 /<名稱> 在 --plugin-dir / --plugin-url / registry 三種來源皆能觸發外掛技能，stub 收到技能內文（原 ❌，現已修正並以 d102 測試覆蓋）。
- #3b 探針：不計分，已排除名稱寫法誤判（top_level_skill_prompt 測試）。
- #4：不存在命令 /qanosuch 仍回 "Unknown command"（測試 unknown_command_still_unknown_d102 維持）。
- /skill <名稱> 不退步（現有 7 測試含此路徑）。
- #5：cargo check --workspace --tests 無 error、無新增 warning。
- #6：cargo test --workspace --no-fail-fast 全通過（d102 7/7，完整工作區背景任務 exit 0）。
- #7：commit 訊息含 D-102（da5e5d567）。

**純文件：** 是（本分支相對 main 僅新增 Redo 筆記文件；頂層 /<外掛技能> 的程式碼修正已完整入主線 main，經 slash_commands.rs 與 interactive.rs 比對相同，d102 測試 7/7 與完整 cargo test 皆通過。）

依 handoff 步驟 5：TASKPR OPEN 後不合併、不移除 worktree、不直接執行 gh、不 prompt platform。

**已合入：** PR #861 a687d64f06fb81447bce8514997df148e48df07c（pr_merge.py）
