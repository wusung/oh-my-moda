**Task ID:** D-148（檔案路徑的權限規則）
**From:** pm（wD:pW）
**To:** sa
**日期：** 2026-12-23
**優先序：** 高（安全；先於 REQ-297 的修訂）

## Background

使用者用 `permissions.deny` 保護機密檔，實際上模型換一種路徑寫法就讀得到。PM 以隔離 HOME、假檔案、本機 stub 實測，探針在 `/home/ubuntu/Workspace/ommd-sandbox/20261223-pm-fs-read/`（probe.py、probe2.py、probe3.py）。

Read 工具，各規則對三種路徑寫法（v0.8.0-rc.17、v0.10.0-rc.2 相同）：

| deny 規則 | `secret.txt` | `./secret.txt` | 絕對路徑 |
|---|---|---|---|
| `Read(./secret.txt)`、`Read(./*.txt)`、`Read(./**)` | 讀到 | 擋下 | 讀到 |
| `Read(secret.txt)` | 擋下 | 讀到 | 讀到 |
| `Read(**/secret.txt)` | 讀到 | 擋下 | 擋下 |
| `Read(*secret.txt)`（只測 v0.10.0-rc.2） | 擋下 | 擋下 | 擋下 |

其他工具：

| 情境 | 結果 | 測試版本 |
|---|---|---|
| deny `Edit(./secret.txt)`，acceptEdits，以 Write 寫同一檔（五種路徑寫法） | 全部寫入成功 | v0.10.0-rc.2 |
| deny `Read(*secret.txt)`，以 Grep 搜尋該檔或其目錄 | 印出檔案內容 | v0.10.0-rc.2 |
| deny `Read` 或 `Read(secret.txt)`，bypassPermissions，以 `fs` 讀取 | 讀到 | 兩版 |
| deny `Edit`、`Write`，bypassPermissions，以 `fs` 寫入 | 寫入成功 | 兩版 |
| deny `fs(*secret.txt)` | 不生效；deny `fs` 才擋下 | v0.10.0-rc.2 |

補測（probe4.py）：以 `secret.txt` 測 Write、以目錄測 Grep、`Read(*secret.txt)` 的 `secret.txt` 與絕對路徑、deny `fs`，v0.8.0-rc.17、v0.9.0-rc.6、v0.10.0-rc.2 結果都相同。

原始碼：main `crates/oh-my-moda-config/src/permission_rules.rs` 的 `rule_matches()`、`pattern_matches()`、`glob_match()`。

CC 依據：https://code.claude.com/docs/en/permissions 「Read and Edit」與「Symlinks」。

## 請做

修訂 REQ-153（或新開 REQ，由 SA 決定），照 CC 訂出：

1. 路徑先正規化再比對：相對、`./`、`..`、重複斜線、絕對路徑、`~` 都視為同一個檔。
2. gitignore 語法與四種起點（`//`、`~/`、`/`、相對），以及 `!` 例外。
3. 符號連結：allow 須兩個路徑都符合，deny 任一符合即擋。
4. 工具對應：`Edit` 規則適用 Write、Edit、NotebookEdit 與 `fs` 的寫入；`Read` 規則適用 Read、Grep、Glob、`fs` 的讀取與列出，以及 `@` 檔案引用。
5. `Write(path)`、`Grep(path)`、`Glob(path)` 規則：CC 接受但不比對。ommd 現有的 `Write(path)` 規則若會生效，改變時不得讓既有的 deny 靜默失效，請列為待裁決。
6. Bash 的檔案指令（`cat`、`sed` 等）：CC 有規定的部分照列，並與 D-134、D-135、D-140 的路徑解析共用判定。
7. allow 規則會受同一套比對影響，須訂出對應的 AC，避免修 deny 時放寬 allow。

CC 的行為能實測就實測，並逐條標明是文件或實測。實作可分階段，**第 1、4 點優先**，請標出最小的第一張單。

## Acceptance Criteria

- 上面兩張表的每一格都有對應的 AC。
- 用 Edit／Write 改檔，用 Bash 實際 commit，把 hash 與 `git show --stat` 的真實輸出貼在 Reply，再通知 pm。

## Reply
