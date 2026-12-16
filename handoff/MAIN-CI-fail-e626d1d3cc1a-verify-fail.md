**Task ID:** MAIN-CI-fail-e626d1d3cc1a
**來源：** PR #207 合入 main（merge commit e626d1d3cc1a925a06cc956f032498ee27354e39）後，main push 的 CI 失敗，相對合併前基準（e626d1d3cc1a^1）是新失敗：CI FAIL 49761163744 job=lint。

**失敗項目：** `oh-my-moda/crates/oh-my-moda-cli/src/args.rs` 單檔行數 802 > FILE_MAX 800（AGENTS.md「程式碼結構：模組化」上限；scripts/py/module_lint.py 強制，CI lint job FAIL → main 門檻不通過）。

**真實輸出：**
```
$ python3 -I scripts/py/module_lint.py --report
file	oh-my-moda/crates/oh-my-moda-cli/src/args.rs	802	上限 800	超出 2
...
VIOLATION file oh-my-moda/crates/oh-my-moda-cli/src/args.rs 802 > 800
...
MODULE-LINT FAIL 1
```
`ci-result.sh --sha e626d1d3cc1a925a06cc956f032498ee27354e39 --timeout 0 --baseline e626d1d3cc1a925a06cc956f032498ee27354e39^1`：
```
JOB lint failure
CI FAIL 49761163744 job=lint
```

**原因歸屬：** `args.rs` 在合併前已為 802 行（`git show e626d1d3cc1a^1:.../args.rs | wc -l = 802`），合併提交未動該檔；基準檔 `scripts/module-baseline.json` 未列入 args.rs，屬新違規（不在基準內 → FAIL）。SA-078 PR #207 的變更集中於 `startup.rs`（74 行）與 `default.rs`（5 行），未改 args.rs；revert SA-078 不會降低 args.rs 行數，故 revert 非正確止血方式。

**建議修正點：** 派 swe 在新任務分支把 `oh-my-moda/crates/oh-my-moda-cli/src/args.rs` 拆成子模組（依 AGENTS.md「一個功能一個檔＋顯式清單一行一筆」），使 args.rs 行數 ≤ 800；拆出的子模組各自 ≤ 800 並登記至對應清單（依字母序插入，禁止附加檔尾）。本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過後 commit，再以 `python3 -I scripts/py/task_pr.py open <TaskID>` 開 task PR 重推。

**分類：** 實作缺陷
