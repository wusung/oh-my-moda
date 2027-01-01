**Task ID:** SA-369（PR #1143）
**執行者：swe-20262775**

# 修正 PR #1143 的 `scripts-e2e` 失敗

`test_pr_policy.Paths.test_no_sys_path_insert_front` 失敗：`scripts/tests/test_provider_catalog.py:12` 用了 `sys.path.insert(0, …)`，專案規定只能 `sys.path.append(…)`，避免遮蔽標準函式庫。

1. 在 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-369-prA-swe-20262775` 把該行改為 `sys.path.append(str(ROOT / "scripts/py"))`。同檔的 `read_text()`、`write_text()` 補 `encoding="utf-8"`（review 意見）。
2. 執行 `python3 -I -m unittest discover -s scripts/tests -p 'test_provider_catalog.py'` 與 `python3 -I -m unittest discover -s scripts/tests -p 'test_pr_policy.py'`，都要通過。
3. commit（`SA-369:`，只加該檔），執行對應的放行腳本更新 PR。

## Reply

### lead 稽核（2027-01-01）

**Done：** 放行腳本完成（`SA369 DONE`），PR #1143 已更新（MERGEABLE、檢查無失敗）。
