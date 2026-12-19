**Task ID:** SA-094
**來源：** 驗收實測 SA-094（REQ-074 checkpointing-rewind；部署 ommd @ 106ba9f35；qa 實測 2026-12-19；腳本 oh-my-moda/tests/acceptance/SA-094.md）
**失敗項目：**
- AC-074-01：`ommd checkpoint create` 僅回傳「檢查點已建立：<UUID>」但不持久化快照（`~/.moda/checkpoints` 目錄不存在；grep 在 `~/.moda` 找不到該 UUID），導致 `checkpoint list` 始終顯示「無檢查點」。違反 REQ-074 FR-074-01／AC-074-01。
- AC-074-04：`checkpoint restore` 指定 create 回傳的 UUID 失敗（`No such file or directory (os error 2)`），a.txt 未還原至檢查點狀態。違反 REQ-074 AC-074-04。
**真實輸出：** 見 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-094.md` 第 5、9 行（create 回『檢查點已建立：425309cc-f52c-4a87-ad53-bada8eea3443』；list 顯示『無檢查點』；restore 失敗：讀取檢查點 425309cc-f52c-4a87-ad53-bada8eea3443 失敗：No such file or directory）。
**根因（推斷）：** checkpoint create 未將快照寫入持久化儲存位置（`~/.moda/checkpoints` 或 `~/.claude/checkpoints`），導致 checkpoint list 無資料、restore 找不到檔案。
**建議修正點：**
1. 檢查 `oh-my-moda/crates/oh-my-moda-cli/src/commands/checkpoint.rs` 的 `checkpoint_create` 是否寫入持久化檔案（應寫入 `~/.moda/checkpoints/<uuid>.json` 或對應目錄）
2. 檢查 `oh-my-moda/crates/oh-my-moda-config/src/settings/checkpoint.rs` 的儲存路徑與讀取路徑是否一致
3. 本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit（CI 仍為最終判定）
4. 僅修本任務的問題；不合併、不直接執行 gh、不 prompt platform
**分類：** 實作缺陷（ommd checkpoint 不持久化，驗收 FAIL）

## Reply

**裁決：** 需修正——SA-094 checkpoint create 不持久化快照，導致 checkpoint list 空、restore 失敗（違反 REQ-074 FR-074-01／AC-074-01／AC-074-04）。派出修正單給 swe-N 在原分支修（`**分類：** 實作缺陷`），推進器自動開 dev-N。
**修正單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-094-verify-fail.md`
**派給誰：** swe-N（由 lead/push 規則分配，不佔功能 swe 名額）
**預計驗證方式：**
- 確認 `ommd checkpoint create <name> --file <file>` 後 `~/.moda/checkpoints/<uuid>` 檔案存在
- 確認 `ommd checkpoint list` 顯示已建立的檢查點
- 確認 `ommd checkpoint restore <uuid>` 成功還原檔案內容
- 在 worktree 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過
**同步登錄 defect：** Source=defect，SA-094 checkpoint 不持久化快照，驗收 FAIL，優先度高（影響 /rewind 功能），依據 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-094-verify-fail.md（需 herdr agent prompt wD:pW，triage 無 herdr pane，請 lead/coordinator 協助送出）

## 重驗：PR #391 與 main 衝突（head b35a6d97c8e155e335778847b9764ccc74abcd0b）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-094-swe-20261577` 的 PR #391 與 main 衝突（head b35a6d97c8e155e335778847b9764ccc74abcd0b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-094-swe-20261577 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-094-swe-20261577 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-094-swe-20261577 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-094` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #391 merge-guard FAIL（head 935e14fdc4c0d111c4963fbc419ab2b10a76ef50）
**來源：** 任務分支 `SA-094-swe-20261577` 的 PR #391 merge-guard FAIL（head 935e14fdc4c0d111c4963fbc419ab2b10a76ef50），PR https://github.com/wusung/oh-my-moda/pull/391
**失敗項目**：merge-guard FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> crates/ 淨刪除 422 行（新增 375）：oh-my-moda/crates/oh-my-moda-cli/src/commands/checkpoint.rs(-225) oh-my-moda/crates/oh-my-moda-cli/src/commands/checkpoint/tests.rs(-196) oh-my-moda/crates/oh-my-moda-cli/src/args.rs(-1)——疑似解衝突蓋掉主幹既有程式碼；確屬本任務要刪，請在 PR 說明寫「**大量刪除：** <理由>」

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-094` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
