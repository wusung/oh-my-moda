**Task ID:** MAIN-CI-fail-39782aaff0a6
**來源:** triage（wD:pF8），依 handoff/TRIAGE-procedure.md 派工
**狀態:** Pending（待 swe 修正）

## 背景

main 最新已完成的 push run（run 52882380705，commit 39782aaff0a65645d05278e57bfd1429f28f237a）CI 失敗，build-test job failure，cargo test 編譯失敗：

```
error[E0063]: missing field `agent_provider` in initializer of `cli_session_store::SessionRecord`
  --> crates/oh-my-moda-agent/src/loop_/compact_carry/tests.rs:54:32
54 |         serde_json::to_string(&SessionRecord {
   |                                ^^^^^^^^^^^^^ missing `agent_provider`
error: could not compile `oh-my-moda-agent` (lib test) due to 1 previous error
```

`cargo build` 成功，僅 `cargo test` 編譯失敗。這不是偶發測試，是產品缺陷。

## 根因

commit `473b14ed1`（SA-365: 3d 會話恢復時供應商已移除則報錯）給 `SessionRecord` 結構體加入 `agent_provider: Option<String>` 欄位（`crates/oh-my-moda-agent/src/cli_session_store.rs:49`），並正確更新了 `cli_session_store.rs`、`session_helpers.rs`、`todo.rs`、`history/session_record.rs`、`session/list/tests.rs` 等初始化處（皆補 `agent_provider: None`），但**漏掉更新** `crates/oh-my-moda-agent/src/loop_/compact_carry/tests.rs:54` 中的 `SessionRecord` 初始化。

## 修正點

在 `crates/oh-my-moda-agent/src/loop_/compact_carry/tests.rs` 的 `SessionRecord` 初始化中補 `agent_provider: None`（與 `agent_prompt: None` 同層，字母序或欄位定義序插入）。

## 驗收方式

1. `cargo check -p oh-my-moda-agent --tests` 編譯通過
2. `cargo test -p oh-my-moda-agent compact_carry` 通過
3. 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent --lib` 在 GitHub 跑到 QUICK PASS
4. main CI build-test 恢復綠燈

## 派工

依 TRIAGE-procedure.md §3 與規則 10，由推進器 `swe-fix-start.sh` 從 origin/main 開 swe（或交肇事角色 SA-365 在原分支修正）。修正分支命名 `MAIN-CI-fail-39782aaff0a6-swe-<n>`。不得在主 tree 直接 commit（git-guard）。

## 分類

實作缺陷（編譯錯誤，非測試不穩定）。

---

**Co-Authored-By:** Claude Code <noreply@anthropic.com>
