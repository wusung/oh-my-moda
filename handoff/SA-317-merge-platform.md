**Task ID:** SA-317
**PR:** #798 https://github.com/wusung/oh-my-moda/pull/798
**分支：** SA-317-swe-20262362
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-20262362
**Head：** b78ce9a1a4f6fa0c0f1fe2cc05382c7b42f9907e
**標題：** SA-317: managed 的 sandbox 逐鍵合併並鎖定專案層的放寬
**開立：** task_pr.py 2026-12-25 00:37:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-317
**分支：** SA-317-swe-20262362
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-317-swe-20262362

SA-317：managed 的 `sandbox` 逐鍵合併，並鎖定專案層的放寬（FR-073-09）；含 D-239 各層 `disallowedTools` 聯集。

**本次修正（回應 review FAIL，verify-fail）**
- 補 AC-073-48 缺口（`tests/sa317_sandbox_e2e.rs`，bwrap 實跑）：
  - managed `filesystem.denyWrite: [工作目錄/p]`：p 內寫入失敗、工作目錄其他位置可寫、HOME 寫入失敗（沙箱仍啟用）、讀 A 失敗。
  - managed `filesystem.denyRead: [B]`：A、B 皆讀不到，沙箱仍啟用。
  - managed `filesystem.allowWrite: [ext2]`：ext、ext2 可寫，ext3 不可寫，讀 A 失敗。
- 補 AC-073-09 端到端：未鎖定時 `enabled: false`、`excludedCommands`、`allowWrite` 三種放寬各自生效；對照組（無專案放寬、專案 `denyRead: []`）維持沙箱；`--settings` 與 managed 鎖定後三種放寬皆無效、專案新增 `denyRead` 仍生效；使用者層單獨 `false` 不鎖定；未信任資料夾（`OMMD_TRUST_WORKSPACE=0`，`-p`）放寬寫在 `settings.json` 與 `settings.local.json`，未鎖定同規則、鎖定後同規則。
- 程式碼未改動；前一輪實作（`layer_merge/sandbox.rs`）未變。
- 突變檢查：暫時關閉 `lock_active` 後，locked 與 untrusted 測試失敗；還原後通過。

**驗證（實跑）**
- `cargo check --workspace --tests` 通過。
- `cargo test -p oh-my-moda-cli --test sa317_sandbox_e2e`：8 passed, 0 failed（bwrap／socat 可用，未 SKIPPED）。
- `cargo test --workspace --no-fail-fast`：4518 passed, 0 failed, EXIT=0。
- `module_lint`：`oh-my-moda-agent/src/tool_render.rs` 行 124 內嵌測試區塊 >30 行，**既有問題**（與 main 相同，本分支未改該檔），不在本任務修正；已記錄，留給 lead 另開純搬移單。

**驗收條件對照（REQ-073 AC-073-48、AC-073-09）**
- AC-073-48：managed 各項（`allowUnsandboxedCommands`、`denyWrite`、`enabled`、`denyRead: []`、`denyRead` 雙檔、`allowWrite`）端到端已覆蓋；`excludedCommands`／`allowedDomains` 合併後兩項由單元測試覆蓋。
- AC-073-09：未鎖定、鎖定（`--settings`、managed）、使用者單獨 false、未信任資料夾，均已端到端覆蓋。

**仍未做（未列入 verify-fail 的阻塞條件，PR 內如實列出）**
- L7 互動模式未涵蓋（需要 PTY）。
- FR-073-09 的 `allowAllUnixSockets` 尚未實作，未加入鍵。
- 相對路徑依設定層解析（FR 條文）：現行 sandbox 路徑不在合併時解析，未改動。

**Commit**
```
git log --oneline main..HEAD
```
- `96eaabbd4` SA-317：逐鍵合併、鎖定、L1 端到端
- `e326f3f79` D-239：disallowedTools 聯集、L7 端到端
- `ca1382178` merge main
- `b78ce9a1a` SA-317：補 AC-073-48／AC-073-09 的端到端測試

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #798 9293c6206ddd137582b272de70a6109e300e86c2（pr_merge.py）
