**Task ID:** SA-210
**PR:** #219 https://github.com/wusung/oh-my-moda/pull/219
**分支：** SA-210-swe-20261510
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261510
**Head：** 95c5a8a8fd808ce5ea468bf3df8c4817425b8cc9
**標題：** SA-210 Interactive layout alignment (fixed bottom bar)
**開立：** task_pr.py 2026-12-16 20:46:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
Branch: SA-210-swe-20261510
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20261510/oh-my-moda
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-20261510.md

git log --oneline main..HEAD:
95c5a8a8 SA-210: 互動佈局固定底部區（❯ 輸入列、● 助手回應、分隔線與狀態列）

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/render.rs：新增固定底部區渲染（fixed_bottom_divider、fixed_bottom_status、input_prompt、assistant_block）。輸入列用 `❯ `；助手回應以 `● ` 開頭且不印獨立 `assistant` 行（FR-207-02/07）；non-TTY 純答案不加裝飾（FR-154-12）。
- crates/oh-my-moda-cli/src/interactive.rs：互動迴圈改用固定底部區（上分隔線＋❯ 提示符＋狀態線 `⏵⏵ (shift+tab to cycle) esc to interrupt N agents`），移除 prompt_and_footer/clear_footer，assistant block 改用 assistant_block。
- docs/notes/swe/SA-210.md：swe 筆記（結果、根因、教訓）。

驗收條件（REQ-207 AC-207-01 ~ AC-207-13）：啟動歡迎畫面、對話區佈局、輸入區佈局、底部列佈局、工作中進度指示、完成後耗時摘要、建議清單行為、對話區捲動、提示符顯示、現有測試相容、工作中輸入框持續顯示、思考狀態下的鍵盤行為、工具標頭顯示。
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：全綠（703 passed, 0 failed）
