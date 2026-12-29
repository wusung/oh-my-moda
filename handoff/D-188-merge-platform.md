**Task ID:** D-188
**PR:** #987 https://github.com/wusung/oh-my-moda/pull/987
**分支：** D-188-swe-20262626
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-188-swe-20262626
**Head：** 64ba4b42177316d3db7f4fc20a8da45bdba33806
**標題：** Interrupt hook 與 Claude Code 對齊
**開立：** task_pr.py 2026-12-29 23:56:33（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-188

- `Interrupt` hook 的觸發時機、matcher 與輸入欄位對齊 Claude Code；結束中與停止背景工作時不執行。
- **不相容變更**：升級對照表見 `docs/usage.md`。
- 尚未包含：hook 執行期間送出下一句（FR-109-13），另開 PR。

測試（GitHub Actions）：cli `d188_` 9、`sa118_` 11、`sa348_` 60、`d187_` 26、`d217_` 13、`d106_` 6、單元測試 `turn_interrupt`；hooks 單元測試 132；config 單元測試 `interrupt_matcher` 4，全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
