**Task ID:** D-393
**PR:** #1199 https://github.com/wusung/oh-my-moda/pull/1199
**分支：** D-393-swe-20262842
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-393-swe-20262842
**Head：** d6a2be0809ff7e9c7d5967ffd3d25f8b94965130
**標題：** Grep 尊重 -i 與 head_limit，補齊 offset/-A/-B/-C/-n/-o/multiline 並修正截斷誤報
**開立：** task_pr.py 2027-01-01 22:33:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-393 PR 1：Grep 參數照 Claude Code（REQ-250 FR-250-06-01～03）

- 新增 `-i`、`head_limit`（預設 250，附截斷提示與下一個 offset）、`offset`、`-A`／`-B`／`-C`／`context`、`-n`、`-o`、`multiline`；登記到權限規則參數欄位表。
- 上下文行與 multiline 只來自通過 HiddenPaths 的檔案；數值參數給負數或非整數回 invalid_args；接近 u64::MAX 不溢位。
- `docs/usage.md` 記載參數（v0.12.0 起，尚未出版）。
- 不在本 PR：`output_mode`、`path` 改選填、`glob`／`type`。

分支 D-393-swe-20262842。驗證：quick_test `oh-my-moda-agent --lib grep` 30 passed（run 53151986933）、`oh-my-moda-config --lib param` 19 passed（run 53152265966）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
