**Task ID:** SA-188
**PR:** #1091 https://github.com/wusung/oh-my-moda/pull/1091
**分支：** SA-188-swe-20262762
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-188-swe-20262762
**Head：** 8b464469a52e93ea785eb09382abd20b151dad04
**標題：** 新增 NotebookEdit 工具
**開立：** task_pr.py 2026-12-31 18:36:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-188
**分支:** SA-188-swe-20262762

## 改動

新增內建工具 `NotebookEdit`（REQ-188）：取代、插入或刪除 `.ipynb` 的單一儲格，參數名稱與 Claude Code 相同。

- 權限與 Edit 相同：`acceptEdits` 直接修改工作目錄內的檔案，其他情況詢問；`Edit(路徑)` 規則適用。權限只看 `notebook_path`，忽略模型多帶的 `path`、`file_path`。
- 核准畫面顯示儲格的前後差異。
- hook 的 matcher 是 `NotebookEdit`，收到的 `notebook_path` 是絕對路徑。
- 先寫暫存檔再改名；符號連結與檔案權限保留。

## 既有測試的改動

`sa017_default_tools_*.txt` 與 `d084` 的 `ALL_TOOLS` 比對預設的完整工具清單，因新增工具而加上 `NotebookEdit`。

## 測試

Commit `8b464469a`：

- oh-my-moda-cli `sa188_`：9 項通過（run 52946945112）
- oh-my-moda-cli `d084_`：11 項通過（run 52947220423）
- oh-my-moda-cli `sa017_`：24 項通過（run 52947460221）
- oh-my-moda-cli `d095_`：16 項通過（run 52947731803）
- oh-my-moda-cli `sa355_`：59 項通過（run 52948069155）
- oh-my-moda-config `--lib`：1284 項通過（run 52948344630）
- oh-my-moda-hooks `--lib`：217 項通過（run 52948648408）
- oh-my-moda-agent `--lib`：1656 項通過（run 52948899229）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1091 754244569436f7e3c1e921146f3d7f3548034110（pr_merge.py）
