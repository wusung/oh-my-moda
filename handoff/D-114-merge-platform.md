**Task ID:** D-114
**PR:** #898 https://github.com/wusung/oh-my-moda/pull/898
**分支：** D-114-swe-20262516
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-114-swe-20262516
**Head：** e3c9e28815a7fc82153daf757afeed83b2099148
**標題：** D-114: 完成資料夾信任機制三項缺陷修復
**開立：** task_pr.py 2026-12-27 13:01:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-114 修復三項驗收缺陷：

1. AC-293-01：`--dangerously-skip-permissions` 不得略過信任對話框。d114_dialog 測試新增該旗標參數，驗證空資料夾啟動互動模式時仍顯示「Trust this folder?」，預設為 No。

2. AC-293-23：`attach` 以目前資料夾重新判定信任，不以紀錄路徑優先。d114_background 新增 ac23_attach_after_rename_back_reasks：從 `other` attach 選 Yes，再把 `moved` 改回 `proj`，從 `proj` attach 時必須再次詢問；選 Enter（預設 No）後結束碼 1，trust.folder 保持 `other`。

3. FR-293-11：`repo_git.rs` `runs_programs` 不再使用 `restricted()`（該函式會加入 `-c core.fsmonitor=false` 等覆寫，導致 `runs_programs` 自身偵測到 `core.fsmonitor` 並誤判所有非 metadata 命令為 unsafe）。改為純 `git` 命令查詢 repo 設定。`PROGRAM_KEYS` 移除 `log.showSignature`（不執行程式）。

測試結果：
- cargo test -p oh-my-moda-agent --lib repo_git：10 pass，1 fail（file 協定環境問題，與基線相同，非本項造成）
- cargo test -p oh-my-moda-cli --test d114_background：10 pass
- cargo test -p oh-my-moda-cli --test d114_dialog：18 pass
- module_lint：MODULE-LINT OK 1106，baseline 未調高

提交：e3c9e2881
PR 內不含 handoff/；未改 backlog／changelog；未合併 PR；未 amend、rebase、force push。
TASKPR OPEN
