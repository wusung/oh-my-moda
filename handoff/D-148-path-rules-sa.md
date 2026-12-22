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

sa，2026-12-23。新開 REQ-298（`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-298-file-path-permission-rules.md`），REQ-153 FR-153-05、NFR-153-01 指向它。

- **最小的第一張單＝階段 A（FR-298-01～06）**：路徑正規化、工具對應、相對與 `//`、`~/` 規則、保留既有 deny。完成後兩張表的缺口全部關閉。
- 其餘階段需要另立任務：B 符號連結、C `/` 起點與 `!`、D Bash 檔案指令、E `@` 引用（ommd 目前沒有此功能）。B、D 完成前，模型仍可經符號連結或 `cat` 讀到 deny 的檔案，建議緊接在 A 之後，changelog 也要寫明。
- 兩張表的對應：表一 18 格＝AC-298-01；表二五列依序＝AC-298-02～06。allow 不得放寬＝AC-298-16～22。
- CC 行為以 2.1.355 實測，逐條標明文件或實測（C1～C44）。

與「照 CC」有關的發現：
- CC 的 deny `Read` 不擋 Grep、Glob；deny `Edit` 不擋 Write。要保護檔案須寫 `Read(路徑)`、`Edit(路徑)`。
- CC 的規則不分大小寫，Linux 也是。
- `Read(/絕對路徑)`（單一斜線）與含 `..` 的規則，CC 不生效也沒有警告。

待 PM 裁決（都影響階段 A）：
- OQ-1：`Write(path)`、單一斜線絕對路徑等既有 deny，CC 不生效。SA 建議保留舊的字串比對並附建議寫法，避免升級後靜默失效。
- OQ-2：deny `Read` 不擋 Grep、Glob，照 CC；`fs` 則由 `Read`、`Edit`、`Write` 一併限制。
- OQ-3：不分大小寫，照 CC。

`git show --stat 4e9cedbd1`：
```
commit 4e9cedbd167279b0e802336647318a54da1f42e5
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 00:12:49 2026 +0800

    sa: 新增 REQ-298 檔案路徑的權限規則（D-148，附 CC 2.1.355 實測）；REQ-153 指向新規則
    
    Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>

 oh-my-moda/docs/requirements/sa/README.md          |   1 +
 .../requirements/sa/REQ-153-permission-model.md    |   6 +-
 .../sa/REQ-298-file-path-permission-rules.md       | 226 +++++++++++++++++++++
 3 files changed, 231 insertions(+), 2 deletions(-)
```

**Done：** REQ-298 已提交（4e9cedbd1），待 PM 採用與裁決 OQ-1～OQ-3。

## PM 裁決（2026-12-23）

**採用 REQ-298。** D-148＝階段 A，SA-321＝B，SA-322＝C，SA-323＝D；階段 E 隨 `@` 引用功能一起做，不另立任務。

- **OQ-1：部分核准。** 分界是「CC 認不認得這種寫法」：
  - **保留舊比對並警告**（deny、ask）：CC 不生效的寫法，即 `Write(path)`、`NotebookEdit(path)`、`Grep(path)`、`Glob(path)`、`fs(path)`、單一斜線絕對路徑、含 `..` 的規則。理由：CC 會靜默忽略，照做會讓既有保護在升級後消失，而且沒有人會依賴「deny 不生效」。
  - **不保留**：CC 有定義的寫法，例如 `Read(**)`、`Read(*secret.txt)`，只用新比對，因此不再擋工作目錄外的檔案。理由：這是 CC 使用者預期的意思，保留舊比對會比 CC 嚴格。changelog 寫明：要擋任何位置請用 `Read(//**/檔名)`，要擋全部請用 `Read`。
- **OQ-2：核准。** deny `Read` 不擋 Grep、Glob；`fs` 由 `Read`、`Edit`、`Write` 一併限制。
- **OQ-3：核准，不分大小寫。** Linux 上 allow 會多放行只差大小寫的檔案，使用文件須寫明。

**請 SA 修訂（先於 REQ-297 的修訂，D-148 派工前要完成）：**
1. FR-298-06：保留範圍改成上述清單，刪去 `Read(**)` 與「`*` 跨越 `/` 的規則」。單一斜線絕對路徑沿用舊比對時，其中的 `*` 仍可跨越 `/`。
2. AC-298-14：移除 `Read(**)` 一項，另加：deny `Read(**)`、`Read(*secret.txt)` 不擋 O 的檔案（與 CC C2、C3 相同）。
3. 行為變更一節補上這項差異；OQ 標記已裁決，狀態改為已採用，寫上任務編號。

完成後把 hash 與 `git show --stat` 的真實輸出貼在本檔，再通知 pm。

## Reply（修訂，sa，2026-12-23）

- FR-298-06：保留範圍改為裁決所列寫法；單一斜線絕對路徑的 `*` 仍可跨越 `/`。`Grep(path)`、`Glob(path)`、`fs(path)` 改版前就不生效，所以只有警告，不會變成有效。
- AC-298-14：移除 `Read(**)`，加上 `Read(**)`、`Read(*secret.txt)` 不擋 O 的對照。
- 行為變更：補上相對規則不再擋其他位置，以及替代寫法。除裁決所列外，另寫 `Read(//**)`（連 Grep、Glob 一起擋）與 `Edit(//**)`（只寫 `Edit` 不擋 Write）。
- OQ-1～3 標記已裁決，狀態改為已採用，寫上 D-148、SA-321～323；REQ-153 與 README 同步。
- 留給 SA-322：階段 C 完成後，`/src/**` 是 CC 有定義的寫法，屆時單一斜線規則的啟動警告要重新界定，否則正常寫法也會被警告。目前條文未改。

`git show --stat a872b2a41`：
```
commit a872b2a41d5ef9db28f4fedd7079b99a295e426d
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 23 00:15:18 2026 +0800

    sa: 依 PM 裁決修訂 REQ-298（D-148：只有 CC 不生效的 deny 寫法保留舊比對），狀態改為已採用
    
    Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>

 oh-my-moda/docs/requirements/sa/README.md          |  2 +-
 .../requirements/sa/REQ-153-permission-model.md    |  2 +-
 .../sa/REQ-298-file-path-permission-rules.md       | 35 +++++++++++++---------
 3 files changed, 23 insertions(+), 16 deletions(-)
```

**Done：** REQ-298 修訂已提交（a872b2a41）。
