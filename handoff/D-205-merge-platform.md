**Task ID:** D-205
**PR:** #903 https://github.com/wusung/oh-my-moda/pull/903
**分支：** D-205-swe-20262530
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-20262530
**Head：** 801fcc835db69dffa4c766eb491dffaf1f167757
**標題：** Redo autocompact notice uses actual removed counts
**開立：** task_pr.py 2026-12-27 17:06:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-205（Redo：驗收失敗退回）

**分支:** D-205-swe-20262530
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-205-swe-20262530
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-205-swe-20262530.md

**退回原因（lead 讀碼，PR #900 已合入）：**
`autocompact_history` 以「壓縮前長度 − 壓縮後長度」計算移除則數。`compress_history` 把較舊的 N 則換成 1 條 `[context compressed]`，故：
1. 移除 N 則時提示寫 N−1 則，與同一次壓縮的標記不一致。
2. 只移除 1 則時差值為 0，完全沒有提示（驗收「都有提示且則數正確」不符）。
3. token 數同樣少算摘要標記本身的量。
既有單元測試 `autocompact_removed_count_and_tokens` 只斷言 `removed > 0`，且在測試內自行重算同一錯誤公式，未呼叫 `autocompact_history`，故漏檢。

**`git log --oneline main..HEAD`:**
801fcc835 D-205: Redo autocompact notice uses actual removed counts

**改了哪些檔與原因：**
- `oh-my-moda/crates/oh-my-moda-agent/src/autocompact.rs`：`compress_history` 回傳 `(Vec<Generation>, removed_count, removed_tokens)` 的實際移除則數與 token 總和；`apply_autocompact`/`apply_with_window` 同樣回傳 `(changed, removed, removed_tokens)`；`autocompact_history` 用實際數字印提示，不再用 before/after 長度差。移除行為本身未變。
- `oh-my-moda/crates/oh-my-moda-agent/src/autocompact/tests.rs`：將 `autocompact_removed_count_and_tokens` 改為呼叫 `apply_autocompact` 並斷言確切值；新增 `autocompact_removed_exact_multi`（移除 6 則、36 tokens）、`autocompact_removed_exact_one`（只壓縮 1 則時回傳 1 則、6 tokens）、`autocompact_removed_none_below_threshold`（無移除則數與 token 皆為 0）。
- `oh-my-moda/crates/oh-my-moda-cli/tests/resume.rs`：新增 D-205 整合測試 5 項：`--print` 恢復截斷確切則數/token、自動壓縮確切則數/token（12 則、96 tokens）、無移除時無提示且結束碼 0、互動 PTY 恢復截斷提示只出現一次且輸入列未破壞、互動 PTY 自動壓縮確切則數/token（6 則、48 tokens）。
- `docs/notes/swe/D-205.md`：追加 `## 2026-12-27 swe-20262530 Redo` 節（結果、根因、教訓）。

**驗收條件（對應退回原因）：**
1. 由壓縮函式回傳實際移除則數與 token 數，提示與標記用同一份數字，不用長度差。✓
2. 補 `autocompact_history` 測試：移除 1 則、多則、無移除；則數為確切值。✓（22 passed）
3. 補整合測試：互動（PTY）與 `-p` 各測恢復截斷與自動壓縮，則數為確切值；無移除時不提示；`-p` stdout 與結束碼不變。✓（22 passed）
4. 互動模式 PTY 畫面確認提示不破壞底部輸入列（`Goodbye!` 乾淨結束、兩回合皆得到回答）。✓
5. 不改移除行為；恢復截斷的文字與次數限制維持現狀。✓

**本機驗證：**
- `cargo check --workspace --tests`：通過
- `cargo test -p oh-my-moda-agent --lib`：769 passed（autocompact 22 passed、history_injection 3 passed）
- `cargo test -p oh-my-moda-cli --test resume`：22 passed
- `cargo test --workspace --no-fail-fast`：受 D-205 影響的 crates 全綠；唯有 `oh-my-moda-model` 的 `d106_default_retry`、`d115_redirect_key_guard` 兩個既有網路/TLS 環境測試失敗，與本任務無關（未動該 crate）。

不改移除行為；根本修正歸 SA-347（v0.12.0）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
