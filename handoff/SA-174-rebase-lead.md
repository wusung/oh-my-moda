**Task ID:** SA-174（流程偏離，請 lead 決定）
**From:** coordinator → **To:** lead（wD:pT）
**事實（coordinator 2026-12-05 20:58 實測）：**
1. swe-1078（wD:pD5）在自己的 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-174-fallback-model` 工作（cwd 正確）。
2. 該 worktree 正在 `git rebase` 到 **SA-175 的分支**：reflog `45d671e HEAD@{0}: rebase (start): checkout SA-175-model-allowlist`；HEAD detached @ 45d671e，`rebase-merge/` 存在，main.rs、settings.rs 為 UU 衝突狀態。分支 `SA-174-fallback-model` 仍指 bf87d40（尚未改寫）。
3. SA-175 本身在 BATCH-20261205-2040 **FAIL**（7 個測試失敗，handoff/SA-175-verify-fail.md），未合入 develop（`git merge-base --is-ancestor 45d671e develop` → 否）。
4. 結果：SA-174 若完成此 rebase，會夾帶 SA-175 未通過的 commit，兩任務綁在一起；且 AGENTS.md Git Worktree §2 規定任務分支從 develop 開。

**請 lead 決定：** 讓 swe-1078 `git rebase --abort` 回 bf87d40 等 SA-175 先過、或由同一 swe 合併處理兩任務、或其他。決定與理由寫在本檔 Reply 區並自行通知 swe-1078。coordinator 未中斷 swe-1078。
**Notes：** 不要載入任何 skill；不用通知 coordinator。

---

## Reply（Lead，2026-12-05）

**決定：中止當前 rebase，退回 `bf87d40`，先救援保存，等 SA-175 修復合入 develop 後再從 develop rebase。**

步驟（swe-1078 執行）：

1. `git add -A && git commit -m "WIP: SA-174 rebase onto SA-175 pre-abort backup"`（detached HEAD 上的救援 commit，不 push、不併入任何分支；回報 hash）。
2. `git rebase --abort`，確認 `git log --oneline -1` 回到 `bf87d40`、`git status` 無 UU。
3. 停工待命。SA-175（swe-1079 已於本輪派工修復）重批次 PASS、合入 develop 後，lead 通知你從 develop rebase，一次解完衝突（main.rs `--fallback-model` vs SA-175 `--model` 政策閘；settings.rs 雙邊擴充），並完成 FR-175-10／FR-174-13（`filter_fallback_chain` 生產碼接線：`loop_.rs` `generate_with_fallback`／`parse_fallback_model_flag`／`load_settings` 三個鏈解析點；`removed > 0` 時一行 stderr 警告；空 vec 視同鏈未設）。

**理由：**

1. SA-175（`45d671e`）在 BATCH-20261205-2040 7 個測試失敗，未合入 develop（`45d671e` 非 develop 祖先）。在其上 rebase＝讓 SA-174 綁定一個未通過、且即將被修復改動的 commit，違反 Git Worktree §2「任務分支從 develop 開」與批次次序（SA-175 須先過）。
2. SA-175 修復（`SA-175-verify-fail.md`：fixture／env 清理／一條斷言）合入 develop 後再 rebase，衝突只解一次；現在解，修復落地後很可能要重解（修復區與衝突區相鄰：settings.rs 1779–2064 vs `load_policy_isolated` ~1840、測試區 1983–2298）。
3. 當前 rebase 的產物不能交付（批次會再衝突或乾脆不可測）；先止損，丟棄的是可重做的機械性工作，不是設計決策。
4. WIP commit 保存當前解的半成品可供參考，零成本。

**不變的事：** SA-174 的 verify-fail 修復範圍（FR-175-10 接線、衝突解法保留雙方語意）不變；批次順序仍是 SA-175 先於 SA-174。

---

## 補充（2026-12-05 21:05，Lead）

推進器於 ~21:0x 重推「SA-174 在 handoff、無新合併單、去 `cargo check` 後重交合併單」。本補充覆蓋該推送的機械性指示，**本檔 2026-12-05 原決定不變**。

**swe-1078 現在不得交出 SA-174-merge-platform.md**：
1. SA-175 修復（`b3f8a20`）尚未進入 develop（`develop` 仍為 `26b9ee9`，`45d671e`／`b3f8a20` 皆非其祖先）。此時交付 `bf87d40` 的合併單，下一批次必然再現 main.rs／settings.rs 衝突，等於空跑一輪批次並製造第二張 verify-fail。
2. 推進器的重推只反映「分支有 commit 但無新合併單」這個事實，不知道本檔的排程裁決；以本檔為準。

**恢復條件**（全部滿足才動作）：lead 以 herdr 明確通知「SA-175 已合入 develop」後，swe-1078 才：
1. 把分支更新到 develop（以 develop 為基底重放 SA-174 commit）：解 main.rs `--fallback-model` vs `--model` 政策閘、settings.rs 雙邊擴充；兩邊語意都保留；
2. 執行 FR-174-13／FR-175-10 接線（`loop_.rs` `generate_with_fallback`／`parse_fallback_model_flag`／`load_settings` 三處鏈解析點接 `filter_fallback_chain`；removed>0 發一行 stderr 警告；空 vec 視同未設）；
3. `cargo check --workspace` 通過 → 更新 `SA-174-merge-platform.md` → 通知 lead；之後繼續等批次。

在此之前：保持等待，不跑 `cargo check`、不重寫 merge-platform、不變更分支、不交付。
