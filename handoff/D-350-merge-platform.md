**Task ID:** D-350
**PR:** #1188 https://github.com/wusung/oh-my-moda/pull/1188
**分支：** D-350-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788
**Head：** 3ad6eb63e0ce40eae4eb4137780e759280696c6a
**標題：** 輸出的讀端提早關閉時不再 panic
**開立：** task_pr.py 2027-01-01 15:48:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-350
**分支:** D-350-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-350-swe-20262921.md

本次修正與原因：PR #1188 與 main 衝突（退回原因：衝突，實作缺陷）。在 worktree 內 `git merge main` 解決衝突（tests/it/main.rs 的 `// sa384` 預留註解與 main 併入的 `mod sa384_plugin_mcp;`、`mod sa384_plugin_mcp_policy;` 在同一位置，以實際宣告為主、保留註解），筆記補 `## 2027-01-01 swe-20262921` 節（結果／根因／教訓），與修正同一個 commit（3ad6eb63e0）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788 log --oneline main..HEAD`：

```
3ad6eb63e0 D-350: 解決與 main 的合併衝突（tests/it/main.rs sa384 預留註解與實際 mod 宣告）
0453fc36a5 Merge branch 'main' into D-350-swe-20262788
f86ad1d0fe handoff: 自動提交 16 張交接單（pump 規則 11）
0b51f9690e lead: 更新 Done 稽核報告（2027-01-01 11:03）
d3c357732d handoff: 自動提交 10 張交接單（pump 規則 11）
2b035b0508 PR-1143 SA-369-prA: 收尾完成
```

改了哪些檔與原因：僅解決與 main 的合併衝突（tests/it/main.rs sa384 mod 宣告），不改動功能程式碼；筆記 docs/notes/swe/D-350.md 補本輪結果。

驗收條件（輸出的讀端提早關閉時不再 panic）：
- 輸出的讀端提早關閉時（例如 `ommd -p … | head -c 100`），ommd 不再 panic 並以 101 結束。
- 工作照常做完，結束碼與讀端沒有關閉時相同：成功為 0，端點錯誤仍為非 0。會話與 `Stop` hook 照常執行。
- 適用 `-p` 三種輸出格式、`--version` 與各子命令；stderr 的讀端關閉也一樣。
- 做法是新的零相依 crate `oh-my-moda-out`，以同名巨集覆蓋輸出巨集，只忽略 `BrokenPipe`，其他寫入錯誤維持原本行為。沒有改變 `SIGPIPE` 的處理方式。

本機／GitHub 驗證：
- oh-my-moda-cli `d350_`：7 項通過（QUICK PASS，run 53108716201）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
