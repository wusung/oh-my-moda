**Task ID:** SA-078
**PR:** #334 https://github.com/wusung/oh-my-moda/pull/334
**分支：** SA-078-swe-20261729
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261729
**Head：** eab03342a517060095f0bc964b0798a76a6c9cc5
**標題：** Redo SA-078：--startup-download 輸出訊息與 REQ-021 不符（已查明為部署執行檔舊版訊息漂移，原始碼無異動）
**開立：** task_pr.py 2026-12-18 20:56:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-078（Redo：驗收失敗退回）
分支: SA-078-swe-20261729
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-078-swe-20261729
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-078-swe-20261729.md
main..HEAD:
eab03342a SA-078: Redo --startup-download 驗收訊息漂移，查明為部署執行檔舊版，原始碼已符合 REQ-021（無程式碼異動）

## 逐條對應退回原因的修正

退回檔：docs/acceptance/SA-078.md；PM 判定（2026-12-18 12:56:10）：實作缺陷，ACCEPTANCE FAIL，僅 AC-021-01 不滿足。

- AC-021-01（退回：部署版輸出 `Startup file downloaded to: <path>`，未出現 REQ 要求的 `Startup files downloaded`，腳本以 `grep -q 'Startup files downloaded'` 判定 ❌）：
  原始碼 `crates/oh-my-moda-cli/src/startup.rs:152` 已印 `Startup files downloaded`，成功路徑 exit 0，符合 REQ-021；
  失敗歸因於 QA 使用的部署執行檔 @ 78bf1e5c 與 main 原始碼版本不對等（訊息漂移），非程式碼缺陷。
  動作：請平台以 main 最新版本重新建置、部署，再重驗 AC-021-01。本 Redo **無程式碼異動**。
- AC-021-02：原始碼失敗輸出 `Error: failed to download startup files` 並以非零退出碼結束（startup.rs:156-157），符合；QA ⏭（黑箱不可觸發，無外網故障注入權限，理由成立）。
- AC-021-03：原始碼下載失敗重試 3 次後回報錯誤並非零退出（startup.rs:118），符合；QA ⏭（同上）。
- AC-021-04：SHA256 不符則 bail 且不寫檔（startup.rs:131-142）；QA 實測雜湊值與預期常數相符 ✅，符合。

## 驗收條件（本 Redo 狀態）

| 條件 | 狀態 | 說明 |
|---|---|---|
| AC-021-01 | ❌（待重驗） | 原始碼符合；部署版 @ 78bf1e5c 舊版訊息漂移，需重建部署後重驗 |
| AC-021-02 | ⏭ | 黑箱不可觸發，原始碼行為符合 |
| AC-021-03 | ⏭ | 黑箱不可觸發，原始碼行為符合 |
| AC-021-04 | ✅ | SHA256 相符 |

## 驗證

- `cargo check --workspace --tests`：通過（僅既有警告，無錯誤）。
- `cargo test --workspace --no-fail-fast`：全通過，唯 `crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs` 2 筆為本分支既存失敗（SA-201，與本任務無關，未動；CI 仍為最終判定）。

## 筆記

docs/notes/swe/SA-078.md 末追加 `## 2026-12-18 swe-20261729 Redo`（結果／根因／教訓，僅事實），與本 commit 同一筆提交。

補充：本交接單引用的 REQ 路徑為 REQ-021-bare.md，實為 --bare 模式需求；SA-078 驗收條件對應的 REQ 實為 docs/requirements/sa/REQ-021-startup-download.md，已依後者核對。
