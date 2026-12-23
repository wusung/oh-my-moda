**Task ID:** SA-323
**PR:** #721 https://github.com/wusung/oh-my-moda/pull/721
**分支：** SA-323-swe-20262330
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-323-swe-20262330
**Head：** 5c5c309056f42d94bd9cba511d082ee39592981f
**標題：** SA-323: Read／Edit 規則套用到 Bash 檔案指令
**開立：** task_pr.py 2026-12-23 18:32:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`Read(路徑)`、`Edit(路徑)` 的 deny 與 ask 規則，現在也套用到 Bash 的檔案指令與重新導向（REQ-298 FR-298-10，AC-298-50～52）。只增加拒絕與詢問，不增加放行。

## 改動
- 例：deny `Read(./secret.txt)` 後，`cat secret.txt`、`cd sub && cat ../secret.txt`、`cat < secret.txt` 都會被擋；deny `Edit(...)` 擋 `echo > 檔案`、`sed -i`、`cp`、`mv`、`rm` 等。
- 拒絕訊息附上規則來源與第一個命中的檔案。
- PreToolUse hook 的 `allow` 不能解除這些規則；hook 以 `updatedInput` 改寫命令時，以改寫後的命令判定（配合 D-196）。
- commit 21c5088b8 是純搬移：把 `protected/command.rs` 的走訪抽成 `protected/walk.rs`，行為不變。

## 請審查者留意
- deny `Read(路徑)` 也擋 Bash 寫入，比照 Write／Edit 的對應表；CC 對 Bash 的這一點沒有實測資料。
- 不檢查：`ln -s`、無法得知的變數、萬用字元（例 `cat secrets/*`）。限制已寫進 `docs/usage.md`。
- 效能：100 條規則、10 段命令的判定中位數 0.78～0.95 ms，`~/` 規則 1.26 ms，p95 1.1～1.7 ms；後兩者超過 NFR-298-03 的 1 ms（在機器負載約 34 時量測）。
- 未處理：核准工具（`--permission-prompt-tool`）改寫 Bash 命令後，不會重驗這些規則；`docs/usage.md` 現有的「仍會重驗 deny 規則」對 Bash 不成立。

## 測試（本機，併入 87c0323ef 後）
- `cargo check --workspace --tests` 通過。
- CLI 1681 項、其餘 crate 1844 項通過，0 失敗，7 ignored。
- 新增 `sa323_bash_file_rules`（10 項）、`sa323_hook_order`（5 項）、`sa323_subagent`（1 項）及單元測試。
- `MODULE-LINT OK 830`。
- main 之後合入的 SA-351 沒有文字衝突，未在本機合併測試。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #721 2c4fec9e65fdbdade01b293836c887b2e9bc537c（pr_merge.py）
