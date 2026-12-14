**Task ID:** SA-221
**來源：** 任務分支 `SA-221-swe-20261352` 的 PR #141 review agent FAIL（head 099887f0d4575510bc47ca91b44c1329483526bf），PR https://github.com/wusung/oh-my-moda/pull/141
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-221｜實作缺陷｜`auth status` 未登入時回報 `method:"api-key"`，與 `loggedIn:false`、`source:"none"` 矛盾，違反 REQ-221 FR-221-06 規定的 `method` 值域（`api-key|oauth|device|none`，未登入應為 `"none"`）:`auth/credential.rs` `AuthSource::method()` 的 `None` 分支預設回傳 `ApiKey`，`auth/status.rs` 直接輸出。
> SA-221｜實作缺陷｜`auth login` TTY 模式未給 `--provider` 時不列出可選 provider、`moda` 排第一，直接靜默預設 `moda`，違反 REQ-221 FR-221-02。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-221` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
