**Task ID:** SA-333
**PR:** #938 https://github.com/wusung/oh-my-moda/pull/938
**分支：** SA-333-swe-20262565
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-333-swe-20262565
**Head：** 90b7ab60d5a2fc10d7ef12b5587636e3c69de0cc
**標題：** SA-333: git 唯讀命令免詢問（REQ-304 B）
**開立：** task_pr.py 2026-12-29 04:18:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-333：git 唯讀命令免詢問（REQ-304 B 階段）

- **Task ID：** SA-333
- **分支：** SA-333-swe-20262565
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-333-swe-20262565
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-333-swe-20262565.md
- **規格：** docs/requirements/sa/REQ-304-readonly-bash-commands.md（FR-304-12～16、19 的 B 項；AC-304-02、05、10、11、12、21）

### git log --oneline main..HEAD

```
90b7ab60d Merge branch 'main' into SA-333-swe-20262565
7d277543f SA-333: 實作筆記（步驟 7）
92c766626 SA-333: 使用指南補 git 唯讀命令（步驟 7）
213562c10 Revert "反證（暫時，之後 git revert）：shortlog -n 取值；diff/grep 的 -- 前任何版本都不算整個 repo"
46d25031b 反證（暫時，之後 git revert）：shortlog -n 取值；diff/grep 的 -- 前任何版本都不算整個 repo
49b4482b0 SA-333: d172 git status 斷言比對 On branch；修正 echo 註解（lead 審查 a38b9bea4）
a38b9bea4 SA-333: AC-304-12 移到 d172_readonly_modes（分類器計數）；AC-304-10 對照拿掉 echo >（lead 審查 d51f3bb89）
d51f3bb89 SA-333: sa333_ 斷言文字與訊息（lead 審查 b3b7c306f）
b3b7c306f SA-333: 修正 sa333_ 測試寫法（lead 審查 430c69cf1）
430c69cf1 SA-333: 權限模式與 GIT_OPTIONAL_LOCKS 的端對端測試（步驟 6 餘下）
010acf51e SA-333: git 唯讀的 CLI 端對端測試（步驟 6 部分）；移除 d172 的 git status 不執行斷言
c4ba90e8a SA-333: -- 之後的 -x 拒絕；cat-file、stash show 的 -- 之後拒絕（lead 窮舉結果）
56fbb3e7a SA-333: 窮舉測試失敗訊息改為單行 assertion（quick_test 才會保留）
0284268db SA-333: deny 絕對路徑修正；diff/grep 的 -- 前只有 HEAD 形式不算整個 repo（lead 審查 6ee6b5344）
6ee6b5344 SA-333: 窮舉測試改用真正的 git repo，兩片段組合，洩漏檢查（lead 審查 7e02c068e）
7e02c068e SA-333: git 子命令 × 片段窮舉測試（步驟 5）
2098c1c74 SA-333: Bash 子程序設定 GIT_OPTIONAL_LOCKS=0（步驟 4，FR-304-13）
cbe4f87ec SA-333: 補 lead 審查 3af27dca6 的 2 處誤放行與 3 個小項
3af27dca6 SA-333: 修正 git 誤放行（lead 審查 b149e6c9b 的 14 點）
b149e6c9b SA-333: 印出內容的 git 子命令與 Read 規則（步驟 3）
16d1dff42 SA-333: REFS 合併同列 Spec；for-each-ref 的 raw 格式暫時詢問
8cd223986 SA-333: 不印內容的 git 子命令（第 2 步其餘）
548fd7b4a SA-333: options 測試的 PATTERN Spec 宣告 -e 為取值選項
271d1c6bc SA-333: joined 旗標限定 git 的 =，修正 -- 位置隨樣式移除
de2e24a3b SA-333: 長選項值只收 --名稱=值，記錄 -- 位置
618dc6fe5 SA-333: git status 唯讀放行（第 2 步）
```

### 改了哪些檔與原因

- `crates/oh-my-moda-config/src/permission/readonly/git.rs`、`git/reads.rs`：git 子命令白名單；印出內容的形式依 `Read` 規則判定；`--` 之前的版本與路徑範圍（lead 審查多輪修正）。
- `crates/oh-my-moda-config/src/permission/readonly/options.rs`：`single`、`attached_required`、`joined`、`dashes`（`--` 位置，樣式移除時同步）。
- `crates/oh-my-moda-config/src/permission/readonly.rs`：`Place.block_reads`（REQ-172，由 `block::reads_blocked()` 填入）。
- `crates/oh-my-moda-agent/src/tool/bash/git_locks.rs`、`bash.rs`、`bash/spawn_background.rs`：前景與背景子程序設定 `GIT_OPTIONAL_LOCKS=0`（已有值不覆寫）。
- 測試：`readonly/tests/git.rs`、`git_reads.rs`、`options/tests.rs`；`tests/it/sa333_git_fuzz.rs`、`d172_support/git_repo.rs`（真實 repo 的窮舉）；CLI `sa333_readonly_git.rs`、`sa333_readonly_modes.rs`、`d172_readonly_modes.rs`。
- `docs/usage.md`（v0.12.0 起，尚未出版）、`docs/notes/swe/SA-333.md`。

### 驗收條件

- AC-304-02：唯讀的 git 命令不詢問即執行（`sa333_readonly_git.rs`，`d172` 的 git 段落）。
- AC-304-05：寫入與會寫檔的 git 選項詢問（窮舉 `sa333_git_fuzz.rs`）。
- AC-304-10：`acceptEdits` 下 `.git/config` 的寫入、編輯、`touch` 不自動核准（`sa333_readonly_modes.rs`；`echo >` 本來就要核准，不在對照內）。
- AC-304-11：`git status` 不詢問，`git commit -m x` 詢問（`sa333_readonly_git.rs`）。
- AC-304-12：`auto` 模式的 `git status` 不送分類器；`git commit` 送分類器（`d172_readonly_modes.rs`）。
- AC-304-21：deny、ask `Read(./.env)` 時，印出 `.env` 內容的 git 命令不執行；其他檔案照常執行（`sa333_readonly_git.rs`；規格條文 `git grep a -- src` 依 FR-304-19 改為詢問）。
- FR-304-13：`GIT_OPTIONAL_LOCKS=0`（前景、背景；已有值不覆寫）。

### 驗證

- `module_lint`：MODULE-LINT OK 1141。
- 合併後 head `90b7ab60d`：`oh-my-moda-config sa333_`（52375909112）、`--lib readonly`（52376177434，100/0）、`oh-my-moda-cli sa333_`（52376445089，8/0）、`oh-my-moda-cli d172_`（52376745214，21/0）、`oh-my-moda-agent --lib bash`（52377053959，76/0）。
- 反證：暫時 commit 放寬 `shortlog -n` 取值與 `rev_reaches` 後，`sa333_` 抓到 8 個誤放行（run 52375301692）；已 `git revert`（`213562c10`）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #938 c2b0fc2dac31f3a371212c8f616f9792ae772a56（pr_merge.py）
