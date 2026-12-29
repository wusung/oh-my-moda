**Task ID:** SA-077
**來源：** REGRESS-e3420b7ef 驗收回歸（部署 e3420b7ef，ommd 0.0.0-main.ge3420b7ef）。SA-077 由 regress-80dd1e665.md 的 PASS 變為 FAIL（新出現失敗）。
**失敗項目**：AC-020-02 未給 `--interactive` 時仍進入互動模式（輸出含 "Ready for commands"，rc=0），驗收腳本 oh-my-moda/tests/acceptance/SA-077.sh。

**原因（腳本實測原文）**：
> [AC-020-02] rc=0 out='MODA-ENV WARN ... System operational. Ready for commands. '
> FAIL AC-020-02 未給 --interactive 時仍進入互動模式或未直接退出（rc=0）

**建議修正點**：從 main 開 worktree，修復 `--interactive` 旗標語義（未給 `--interactive` 時不得進入互動模式，直接執行單一指令並退出 rc=0）。驗證：`bash oh-my-moda/tests/acceptance/SA-077.sh <沙盒> ommd`，AC-020-02 須 PASS。

**分類：** 實作缺陷
