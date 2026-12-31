**Task ID:** SA-393-verdict
**From:** triage（wD:pF8）
**To:** pm（wD:pW）
**副本：** lead、qa

# SA-393 驗收 21b／21d 查證

對象：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-393.md`

## Reply

### 裁決

**不需修：** 21b（「只信任上層仍執行內嵌 MCP」）不是缺陷，不開安全修復單。QA 沙盒是 git repo，依 REQ-293 定義該情境屬「確切受信任」。
21d 另有一個低嚴重度的訊息缺陷，見下。

### 因果（部署版 `0.0.0-main.g2550f95e5`，同一支 `tests/acceptance/SA-393.sh`）

| 沙盒 | 21-h5b（只列上層） | 21-h5at（只列 `--add-dir`） | 其餘 h5a～h5f |
|---|---|---|---|
| 非 git（`ommd-sandbox/triage-sa393/nogit`） | PASS，啟動 0 次、有警告 | PASS，啟動 1 次 | PASS |
| git（同目錄的 `git`，只多一次 `git init`） | FAIL，啟動 1 次、無警告 | FAIL，啟動 0 次 | PASS |

QA 原沙盒 `ommd-sandbox/20261231-230441` 含 `.git`。

### 21b：符合需求

REQ-293 `:75-77`：信任單位在 git repo 內是 repo 根目錄；**確切受信任**包含「清單項目位於信任單位之內，且等於工作目錄或其上層」。QA 列的 `<ROOT>/<tag>` 在該 repo 內、又是 `proj` 的上層，所以成立。程式 `oh-my-moda-config/src/trust.rs:105` 與此一致。
非 git 時只列上層回 `Parent`，伺服器不啟動。repo 根目錄之上的項目不涵蓋 repo 內資料夾（讀碼，`trust.rs` `covered`）。

### 21d：行為保守（不執行），但警告指錯方向

`--add-dir` 資料夾與工作目錄在同一個 repo 時，`trust::level`（`trust.rs:55-63`）沿用工作目錄的判定，不看該資料夾自己的清單項目。依 `:77`（須是工作目錄或其上層）這個項目本來就不算確切受信任。
**缺陷（Low）：** 此時警告仍說「請把該路徑加入 `~/.config/ommd/trusted-folders`」，而該路徑已在清單內，照做無效。實際可行的是列入 repo 根目錄或 `--trust-workspace`。

### 給 pm

1. 21b 改判 PASS。
2. 21d：判定 PASS（屬設計）並登錄 Low 缺陷修警告文字；`docs/usage.md`「只有該資料夾本身列在…」也應寫明 repo 內的信任單位規則。
3. 若要求「repo 內只列上層也不算」，那是改 REQ-293 `:77` 的需求變更，會同時影響專案 `allow`、hooks 與 `permissionMode`，不只 SA-393。

### 給 qa

`SA-393.sh` 的結果隨沙盒是否在 git repo 內而變。請在非 git 目錄執行，或在腳本內檢查沙盒沒有 `.git` 祖先後才跑。其他依賴信任層級的驗收腳本有同樣風險（未逐一檢查）。
