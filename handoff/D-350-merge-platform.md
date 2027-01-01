**Task ID:** D-350
**PR:** #1188 https://github.com/wusung/oh-my-moda/pull/1188
**分支：** D-350-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788
**Head：** 527059894929cb8eb3a3075b4cb142dbe34e62ae
**標題：** 輸出的讀端提早關閉時不再 panic
**開立：** task_pr.py 2027-01-01 09:56:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-350
**分支:** D-350-swe-20262788
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-350-swe-20262788
**Head:** 5270598949（merge commit：6903cc993e + abb2ec2a2c/main）

## 本次修正與原因
PR #1188 與 main 衝突（head 6903cc993e，main abb2ec2a2c，main 多 255 個提交），GitHub 無法合併；退回原因「衝突」（實作缺陷）。
在 worktree 內執行 `git merge main`（不 rebase），解決 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 的兩處衝突（`d420_session_start_long`、`sa415_param_rules` 模組宣告 vs HEAD 的 `// d420`/`// sa415` 註解預留位置）；策略：保留 HEAD 註解，將 main 的實際 `mod` 宣告按字母序插入；`docs/usage.md` 已自動合併。
筆記：`docs/notes/swe/D-350.md` 尾追加 `## 2027-01-01 swe-20262853` 節（結果／根因／教訓）。修正與筆記同一個 commit：5270598949。

## main..HEAD
5270598949 D-350: 解決與 main 的合併衝突（tests/it/main.rs d420/sa415 模組宣告，docs/usage.md 自動合併）
6903cc993e Merge branch 'TESTLIST-anchors' into D-350-swe-20262788
b220ac1a2c Merge branch 'main' into D-350-swe-20262788
423e0a49e4 D-350: attach 與遠端控制用戶端在讀端關閉時結束
07e207d154 TESTLIST: 測試清單加分隔行，避免各任務相鄰插入而衝突
3fda3dabd6 D-350: deny.toml 補新 crate 的授權標示
351565e5be D-350: 輸出的讀端提早關閉時不 panic

## 驗收條件
- 與 main 無衝突，可合併（merge commit 已建立，兩個 parent）。
- oh-my-moda-cli d350_ 整合測試 7 項通過（QUICK PASS，GitHub run 53072111663）。
- D-350 驗收條件（merge-platform.md）：讀端提早關閉時不再 panic，結束碼與讀端沒有關閉時相同；適用 `-p` 三種格式、`--version` 與各子命令；stderr 讀端關閉也一樣；不改 `SIGPIPE` 處理方式。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
