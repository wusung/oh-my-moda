**Task ID:** ACCEPT-PERM-MODE（試派：測試 OpenCode 能否接手）
**From:** coordinator（使用者 2026-12-21：「派工給 11: opencode 看看能接手嗎？」）
**To:** opencode（herdr tab「11」，wD:p2K2）
**Background:** 部署的 ommd（0.9.0-rc.4 與 v0.8.0 並行槽）已棄用 `--permission-prompts auto`，分類器仍會擋檔案操作，驗收結果因此可能誤判 FAIL。兩版都支援 Claude Code 的 `--permission-mode bypassPermissions`。
**Worktree（只在這裡改）：** `/home/ubuntu/Workspace/oh-my-moda-wt/pr-accept-perm-mode`（分支 `pr/accept-perm-mode`，基底 origin/main）。**不要碰 `/home/ubuntu/Workspace/oh-my-moda` 主 tree。**
**Scope：** 在 `oh-my-moda/tests/acceptance/*.sh` 裡，把**當成執行旗標**的 `--permission-prompts auto` 換成 `--permission-mode bypassPermissions`。
- 不改：註解、echo／ng／ok 訊息字串、grep 比對的期望文字（例如 `"…--permission-prompts auto"` 出現在比對文字或說明裡）。
- 不改 `--permission-prompts` 其他值：deny、user、none、host、defaults、bogus。
- **整檔不動**：`SA-043.sh`、`SA-153.sh`、`D-005.sh`、`D-009.sh`、`D-034.sh`、`D-035.sh`。這些檔在驗收 `--permission-prompts` 旗標本身的行為。
- 不改 `oh-my-moda/tests/acceptance` 以外的任何檔。
**Steps：**
1. `cd /home/ubuntu/Workspace/oh-my-moda-wt/pr-accept-perm-mode && git status --short`：確認乾淨、分支是 `pr/accept-perm-mode`。
2. 逐檔修改（不要用一行 sed 全換；每處先確認是執行旗標）。
3. `for f in oh-my-moda/tests/acceptance/*.sh; do bash -n "$f" || echo BAD $f; done`：要沒有 BAD。
4. `rg -n -- '--permission-prompts auto' oh-my-moda/tests/acceptance`：列出剩下的，每一處都要是註解、訊息或上面整檔不動的檔。
5. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/pr-accept-perm-mode commit -am "test(acceptance): 執行旗標 --permission-prompts auto 改 --permission-mode bypassPermissions"`。只做一個 commit；不要 push、不要開 PR、不要 merge（coordinator 審過後代開 PR）。
6. 在本單 Reply 寫：改了哪些檔、幾處、第 3 和第 4 步的實際輸出、commit hash。
**Reply:**
