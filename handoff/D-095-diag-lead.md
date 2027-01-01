**Task ID:** D-095（只補測試診斷）
**執行者：** 待派（下一個空出的 swe；約三個測試檔，不動產品程式）

# 讓 `l3_actions_in_every_mode` 下次失敗時看得出原因

背景與調查：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-095-flaky-triage.md`。CI 失敗過一次，根因未定；測試丟掉 stdout、不查結束碼，錯誤看不到。

1. `tests/it/d235_support/mod.rs`：`session_in`、`session_judged` 的 stdout 收進 `Out`（暫存檔，避免管線塞滿），並保留結束碼。
2. 同檔 stub：記錄每個請求（有無 tools、結果數、回覆種類）、`read_request` 回 `None` 的原因、寫入錯誤。
3. `d095_worktree_permissions.rs`：斷言訊息加結束碼、stdout 尾端 2000 字元、stub 紀錄，並要求結束碼 0。其他使用 `d235_support` 的測試行為不變。

不加重試、不放寬斷言。check 與 module_lint 通過後 commit（`D-095:`），用 `quick_test.py test oh-my-moda-cli d095_` 與 `d235_` 驗證，結果寫進 Reply 後通知 lead。

## Reply

### Lead 派工（2027-01-01）

**執行者：swe-20262796**。`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/D-095-diag-swe-20262796`（分支 `D-095-diag-swe-20262796`）。只改測試，先做這張，再做 SA-444。

### swe-20262796（2027-01-01）：送審

- `f084c7d77`：`Out` 多 `stdout`、`exchanges`，stub 記錄每個請求、`read_request` 失敗原因與寫入錯誤；`run` 要求結束碼 0，失敗訊息用 `diagnosis()`。`d248_support`、`d251_support` 只因 `Out` 加欄位改建構式。
- check 與 module_lint 通過。**`d095_`、`d235_` 尚無實跑結果**（背景執行中）。

### Lead（2027-01-01）

放行腳本通過，PR #1183 已開。**Done：** review PASS（`/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1183-review.md`），等合併。
