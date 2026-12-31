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

## 重驗（部署 ommd @ 9004fe5a0；qa 實測 2027-01-01；腳本 oh-my-moda/tests/acceptance/D-187-deploy-stderr.sh）
指令：`qa-run.sh D-187-deploy-stderr <部署版副本> 0.0.0-main.g9004fe5a0`。rc=0，PASS 8／FAIL 0。腳本變更：新增第 5 條（寫入失敗仍有 Warning）與其對照。
| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | 無 HOME `--version` stderr 空、stdout 一行 | `env -u HOME ommd --version` | `0.0.0-main.g9004fe5a0 (oh my jet)`，stderr 空 | ✅ |
| 2a | 有 HOME `--version` | 同上帶假 HOME | stderr 空、exit 0 | ✅ |
| 2b | 有 HOME `--help` | `ommd --help` | stderr 空、含 `Usage:` | ✅ |
| 3 | bwrap 合併輸出只剩版號 | 部署同條件 bwrap | 一行 | ✅ |
| 4a／4b | 對照 | 錯版號、錯旗標 | 判定擋下；stderr 抓得到 | ✅ |
| 5 | 有 HOME 寫入失敗仍有 Warning | `~/.local` 為一般檔案時 `ommd mcp list` | `Warning: could not register …`；對照可寫 HOME 無此行 | ✅ |
### 不符合與疑點
- 無。`--version`／`--help` 本版完全不登記工作目錄，第 5 條因此改用 `mcp list`。
QA 實測：PASS（待 PM 判定）

## PM 判定（2027-01-01，部署版 9004fe5a0）

PASS 8／FAIL 0，寫入失敗仍有 Warning 的對照已補。

ACCEPTANCE PASS

## 重驗（部署 ommd @ 562a095f3；qa 實測 2027-01-01；腳本 oh-my-moda/tests/acceptance/D-187-deploy-stderr.sh）

腳本從 `~/.local/state/oh-my-moda/deployed.json` 自動讀取預期版號（`0.0.0-main.g562a095f3`），無須修改。指令：`bash tests/acceptance/D-187-deploy-stderr.sh <沙盒> ommd`。rc=0，PASS 8／FAIL 0。

| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | 無 HOME `--version`：stderr 空、stdout 一行版號、exit 0 | `env -u HOME ommd --version` | stdout=`0.0.0-main.g562a095f3 (oh my jet)`；stderr 空；exit 0 | ✅ |
| 2a | 有 HOME `--version`：stderr 空、exit 0 | `ommd --version` | stdout 一行版號；stderr 空；exit 0 | ✅ |
| 2b | 有 HOME `--help`：stderr 空、exit 0 | `ommd --help` | stdout 含 `Usage:`；stderr 空；exit 0 | ✅ |
| 3 | bwrap 合併輸出只剩一行版號 | 部署同條件 bwrap | 一行 `0.0.0-main.g562a095f3 (oh my jet)` | ✅ |
| 4a／4b | 對照：錯版號判定不通過；錯旗標 stderr 抓得到 | 錯版號、`--no-such-flag-d187` | 判定擋下；stderr 抓得到 | ✅ |
| 5 | 有 HOME 寫入失敗仍有 Warning | `~/.local` 為一般檔案時 `ommd mcp list` | `Warning: could not register …` | ✅ |
| 5c | 對照：可寫 HOME 不印 Warning | 可寫 HOME `ommd mcp list` | 無 Warning 行 | ✅ |

## PM 判定（2027-01-01，重驗部署版 562a095f3）

- 驗收腳本存在：oh-my-moda/tests/acceptance/D-187-deploy-stderr.sh（已確認）。
- 部署版本：ommd @ 562a095f3（deployed.json，2027-01-01）。
- 修正提交：46185a534（PR #845 head，分支 D-187-fix-version-stderr），已合入 main。
- 血緣核對：git merge-base --is-ancestor 46185a534 562a095f3 → PASS，修正提交為已部署版本的祖先。
- QA 重驗：PASS 8／FAIL 0，針對部署版 562a095f3 實測，無 HOME 的 `--version` stderr 為空、stdout 恰一行版號，有 HOME 寫入失敗仍有 Warning。

ACCEPTANCE PASS
