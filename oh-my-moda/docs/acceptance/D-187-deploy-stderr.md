# 驗收實測 D-187-deploy-stderr（REQ：/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-fix-version-stderr-swe-20262463.md Acceptance Criteria；部署 ommd @ e88564be6；qa 實測 2026-12-28 10:46；腳本 oh-my-moda/tests/acceptance/D-187-deploy-stderr.sh）

沙盒：`/home/ubuntu/Workspace/ommd-sandbox/20261228-102725`；執行方式：`python3 -I scripts/py/moda_env.py bash tests/acceptance/D-187-deploy-stderr.sh <沙盒> ommd`；受測版本 `0.0.0-main.ge88564be6 (oh my jet)`。

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | 無 HOME 的 `--version`：stderr 為空、stdout 恰一行版號、exit 0 | `env -u HOME PATH="$PATH" ommd --version </dev/null` | stdout=`0.0.0-main.ge88564be6 (oh my jet)`；stderr 空白；exit 0 | ✅ |
| 2a | 有 HOME `--version`：stderr 為空、exit 0 | `ommd --version </dev/null` | stdout 一行版號；stderr 空白；exit 0 | ✅ |
| 2b | 有 HOME `--help`：stderr 為空、exit 0 | `ommd --help </dev/null` | stdout 含 `Usage:`；stderr 空白；exit 0 | ✅ |
| 3 | bwrap 合併輸出（deploy 條件 `--unshare-all` 無 HOME）只剩一行版號 | `bwrap --unshare-all --die-with-parent --ro-bind /usr /usr --ro-bind /lib /lib --ro-bind /lib64 /lib64 --ro-bind <bin> /ommd --tmpfs /tmp /ommd --version 2>&1 </dev/null` | 輸出僅 `0.0.0-main.ge88564be6 (oh my jet)` 一行 | ✅ |

## 不符合與疑點
- 無

QA 實測：PASS（待 PM 判定）
