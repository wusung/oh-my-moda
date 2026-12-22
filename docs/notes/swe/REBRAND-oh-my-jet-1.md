# REBRAND-oh-my-jet-1 swe 筆記

## 2026-12-15 swe-20261392

**結果**：PR #155 因分支 head 與 main 衝突（head fdce6fcb，main 已前進至 29442bd5），GitHub 無法合併，推進器退回；退回原因：衝突，見 /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-verify-fail.md 原文。

**根因**：main 在本分支建立後併入 SA-255（a82c8861），重寫 `oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs`（歡迎框邏輯移入 `welcome.rs`，標題已用 `PRODUCT_NAME = "oh my jet"`），本任務同一檔同一區域改了歡迎框標題，兩者在 `interactive.rs` 衝突；`docs/changelog.md` 亦可能重疊。

**教訓**：重推前先確認 main 是否前進；同一檔的並行任務須以 `git merge main` 解衝突，並以 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 驗證後再重推，不得假設舊 head 仍可直接合併。

## 2026-12-15 swe-20261394

**結果**：merge-guard FAIL：`crates/` 無程式碼改動，純文件任務須在 PR 說明寫「**純文件：** 是」（見 /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-verify-fail.md）；分支衝突已於前輪以 `git merge main` 解決（HEAD 19f94deb），本輪未再動程式碼。

**根因**：前一輪已把 `interactive.rs` 與 main 合併並提交，但未以 task_pr.py 重推更新 PR #155 說明；merge-guard 依 PR 說明判斷純文件任務，缺「**純文件：** 是」標記而擋下。

**教訓**：重推時須同時以 task_pr.py 寫入完整 PR 說明（含純文件標記、驗收條件與 `git log --oneline main..HEAD`），不只 commit；本地 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆須先跑通（本輪 642 passed / 0 failed）。

## 2026-12-15 swe-20261444

**結果**：PR #155 退回兩項：(1) 分支 head cd861a4b 與 main 衝突，GitHub 無法合併；(2) merge-guard FAIL，`crates/` 無程式碼改動，純文件任務須在 PR 說明寫「**純文件：** 是」。見 /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-verify-fail.md。

**根因**：前一輪以 `git merge main` 解衝突並提交 19f94deb，但未以 task_pr.py 重推更新 PR 說明；main 隨後前進，cd861a4b 再次與 main 衝突（歡迎框與 changelog 等同一區域的並行改動）。

**教訓**：重推前必須再次以 `git merge main` 確認本地可合併，並以 task_pr.py 一併寫入完整 PR 說明（含純文件標記、驗收條件與 `git log --oneline main..HEAD`）；重推前必須本地跑通 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`。

## 2026-12-16 swe-20261454

**結果**：PR #155 review 已 PASS，但因 `docs/changelog.md` 為出版文件（只由 PM 寫），被判 user-merge 卡住並退回；退回原文見 /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-verify-fail.md（出版文件，task PR 不得碰）。

**根因**：前一輪在 `docs/changelog.md` 寫入 v0.7.0 商標重新命名條目，屬出版文件，任務分支不得改動；changelog 文字應由 PM 出版時處理。

**教訓**：重推前先 `git checkout main -- docs/changelog.md` 還原出版文件至 main 版，確保 task PR 不碰出版文件；再以 `git merge main` 確認本地可合併、本地跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過後 commit、重推。

## 2026-12-21 swe-20262146 Redo

**結果**：驗收 FAIL，條件 #3～#6 未通過，見 docs/acceptance/REBRAND-oh-my-jet-1.md（2026-12-20）；#3 `--version` 印 `oh-my-moda-cli 0.8.0-rc.8`（無 oh my jet），#4 `--help` 全文無產品名，#6 根目錄 docs/usage.md 標題未以 oh my jet 為產品名，#5 changelog／Release 標題屬流程面（lead 轉 coordinator，task PR 不碰 docs/changelog.md）。

**根因**：PR #155 僅帶 docs/notes/swe/REBRAND-oh-my-jet-1.md，無程式碼改動；商標重新命名未實作於 `--version`、`--help`、`docs/usage.md`（歡迎框已由 SA-255 welcome.rs `PRODUCT_NAME = "oh my jet"` 完成，不在此單重複）。

**教訓**：Redo 只做 PM 裁決的 (a) 產品端商標：`--version` 印 `<版號> (oh my jet)`、`--help` 補含 oh my jet 的 about 段、根目錄 docs/usage.md 標題／開頭以 oh my jet 為產品名；不碰 crate 名、執行檔名 ommd、docs/changelog.md；commit 前本地 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 必須通過。
