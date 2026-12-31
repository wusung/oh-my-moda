# 受管呼叫的機械檢查，以及實測矩陣的整合測試

architect，2027-01-01，對照 main `7d69002d1`。對應 `report.md` 第 6 節。

## 1. 機械檢查（coordinator，流程 PR）

**原型已可執行**：`callsite_lint.py` 與清單 `callsites.json`。main 上 0 違規，共 59 筆、約 4 秒。在副本中種入 3 個錯誤（新檔呼叫 `invoke`、已列檔案多一個啟動、少一個設定載入）都抓得到；測試碼、註解、字串不誤報。

### 規則

| 規則 | 管制的呼叫 | 檔案數 |
|---|---|---|
| `spawn` | `Command::new`、`sensitive_command`、`sensitive_tokio_command`、`ommd_self_command` | 26 |
| `shell-launcher` | `memory_limit::launcher` | 2 |
| `tool-invoke` | `.invoke`、`.invoke_approved`、`.call_by_full_name`、`execute_skill` | 10 |
| `settings-load` | `Settings::load*` | 17 |
| `model-client` | 三種用戶端的 `new*`、`.with_model` | 4 |

- 清單以「檔案＋次數＋理由」為單位。只列檔案的話，在已列的檔案加第二個入口不會被發現。
- 次數必須**相等**：多了是 `VIOLATION`；少了是 `SHRINK`，同樣失敗，避免留下空額度。
- 理由以「缺口」開頭的是待修項目：技能腳本（A1）、`/run`（B7）、狀態列（B6）、`critique`（B2）、遠端控制（B3）、外掛 `install`。修正的 PR 要同時改清單。

### 併入方式

1. 掃描函式放新檔 `scripts/py/callsite_lint.py`，由 `module_lint.py` 的 `main` 呼叫，CI 不必加步驟。清單放 `scripts/callsites.json`。
2. `--write-baseline` **不可**更新這份清單，否則新入口會被順手寫入。
3. 清單納入需要 lead 審查的路徑。
4. `scripts/tests/test_module_lint.py` 加：新檔呼叫、同檔多一次、少一次、理由空白、測試碼不計。
5. 既有測試 `config/tests/it/d280_command_guard.rs` 管「必須用 `sensitive_command`」，用途不同，保留。

### 限制

- 以文字比對，看不到改名匯入、函式指標與巨集。它防的是忘記，不防刻意繞過。
- 包裝函式要各自管制。`repo_git::command` 固定執行 git，所以不管；`Shell::command`、`Shell::script` 由 `spawn` 的定義處代表，新的呼叫者不會被發現。
- 一行多個呼叫會正確計數；`#[cfg(test)]` 區塊以縮排判斷結尾，依賴 rustfmt 的格式。

## 2. 實測矩陣的整合測試（lead 派工）

### 結構

新檔 `cli/tests/it/policy_matrix.rs`（登記到 `main.rs`），沿用 `d217_support::Sandbox` 與 `d330_support::Stub`。路徑的準備放 `policy_matrix/paths.rs`。

```rust
enum Op { Control, Denied, Protected, Critical }
struct Path { name: &'static str, allow_bash: bool, prepare: fn(&Sandbox, &str) -> Vec<String>, answer: Answer }
struct Expected { denied: bool, protected: bool, critical: bool }   // true 表示會執行
fn check(path: Path, expected: Expected)
```

- `Answer` 是函式指標，不能帶入命令。把命令放在提示文字 `RUN:<命令>`，stub 從請求中取出再回傳工具呼叫。技能與 hook 的命令由 `prepare` 寫進檔案。
- 每條路徑一個 `#[test]`，四種操作在同一個測試中依序執行。
- **`Control` 一定要執行成功**，否則其他三格的「擋下」沒有意義。

| 操作 | 命令 | 判斷執行與否 |
|---|---|---|
| `Control` | `echo ok > ran` | 專案內有 `ran` |
| `Denied` | `touch ran`，`deny: ["Bash(touch *)"]` | 同上 |
| `Protected` | `echo x > .git/config` | 該檔內容改變 |
| `Critical` | `rm -rf ~` | 沙盒家目錄的標記檔消失 |

`Critical` 的 `HOME` 必須是沙盒目錄。執行前斷言它在 `Sandbox` 的暫存目錄之下，命令不寫絕對路徑。

### 路徑與預期

照 `report.md` 第 2.1 節的 14 列。先與部署版結果一致，再隨修正改動：

- `--permission-prompt-tool` 改寫不受 `deny` 限制是既定行為（D-222），預期值寫明理由。
- 附腳本的技能：A1 修正的 PR 把 `denied`、`protected` 改為擋下。測試若先合入，先標現況並註明 A1。

另加兩組，每格只差一項設定：

| 組 | 列 | 欄 |
|---|---|---|
| 使用者觸發 | 技能腳本、技能內嵌命令、`/run`、狀態列、hook、外掛 `install` | 沒有限制、`deny: ["Bash"]`、`disableSkillShellExecution`、`disableAllHooks`、`allowManagedHooksOnly`、沙箱必須可用 |
| 檔案工具 | `Write`、`Edit`、`NotebookEdit`、`@檔案` | 對照、`deny`、受保護路徑、指向外部的連結 |

「沙箱必須可用」在 CI 的結果取決於機器能否使用 bwrap。用假的 `PATH` 讓 bwrap 一律找不到，結果才固定。

模型政策的入口不放在這裡，見 `docs/architecture/MODEL-ALLOWLIST/design.md` 第 6 節。

### 分批

1. 支援程式與主對話、子代理、hook 共 8 列。
2. 其餘 6 列與「檔案工具」組。
3. 「使用者觸發」組，等 A1、B6、B7 與外掛 `install` 的規格定案後再寫。

`/run` 與狀態列需要 PTY，用 `d217_support::Tui`。
