# REQ-298：檔案路徑的權限規則

**狀態：** 已採用（PM，2026-12-23），OQ-1～OQ-3 已裁決。**任務：** D-148（階段 A）、SA-321（B）、SA-322（C）、SA-323（D），v0.11.0，不擋任何版本。階段 E 隨 `@` 引用功能一起做，不另立任務。
**相關：** REQ-153（權限模型）、REQ-289 FR-289-05（符號連結、受保護路徑）、D-134、D-135、D-140（Bash 路徑解析）、D-144（工具名稱的 `*`）、D-147（`fs` 讀取上限）。

# 功能描述
`Read(路徑)`、`Edit(路徑)` 規則比對的是「哪一個檔案」，不是模型寫的字串。同一個檔案不論用哪種寫法、哪個檔案工具存取，結果都相同。

# 分階段
| 階段 | 內容 | 前置 |
|---|---|---|
| **A（最小的第一張單，D-148）** | 路徑正規化、相對與 `//`、`~/` 規則、工具對應、保留既有 deny：FR-298-01～06 | PR #605、#612 |
| B（SA-321） | 符號連結：FR-298-07 | A、D-134 |
| C（SA-322） | `/` 起點與 `!` 例外、單一斜線的警告：FR-298-08、09、12 | A。需要知道每條規則來自哪個設定檔 |
| D（SA-323） | Bash 的檔案指令：FR-298-10 | A、D-134、D-140、D-135 |
| E | `@` 檔案引用：FR-298-11 | A。ommd 目前沒有 `@` 引用功能，隨該功能一起做 |

- 階段 A 單獨完成，就能關閉交接單兩張表的所有缺口。
- 階段 B 完成前，已存在的符號連結仍可繞過 deny；階段 D 完成前，`cat` 等 Bash 指令仍可讀到 deny 的檔案。changelog 須寫明這兩點。

# 現況（ommd）
實測結果見 handoff/D-148-path-rules-sa.md（PM，v0.8.0-rc.17、v0.10.0-rc.2）。讀碼：
- `permission_rules.rs` 的 `rule_matches()` 直接比對工具收到的字串，沒有正規化。`glob_match()` 的 `*` 可跨越 `/`。
- `loop_helpers.rs` 的 `main_tool_arg()` 只取 bash、write、edit、read 的參數，因此帶路徑的規則對 grep、glob、`fs` 一律不生效。
- 工具名稱必須相同才比對，沒有「`Edit` 適用 Write」的對應。
- allow 也有同樣問題：`src/../x` 這個字串符合 `Edit(src/**)`，實際檔案卻在 `src` 外。

# Claude Code 行為
**文件：** https://code.claude.com/docs/en/permissions 「Read and Edit」「Symlinks」「Redirections」。
**實測：** CC 2.1.355，2026-12-23，`-p`，隔離 HOME、本機 stub、斷網。下文 P 是工作目錄，O 是外部目錄，H 是家目錄。deny 以 bypassPermissions 測，並有不設規則的對照組。

## 路徑與規則寫法
| # | 項目 | 結果 | 依據 |
|---|---|---|---|
| C1 | 路徑寫法 | `secret.txt`、`./secret.txt`、絕對路徑、`sub/../secret.txt`、`P//secret.txt`、`~/…` 都視為同一個檔 | 實測 |
| C2 | deny `Read(secret.txt)`、`Read(./secret.txt)`、`Read(**/secret.txt)`、`Read(*secret.txt)` | 四者相同：擋 P 下任何深度，不擋 O、H | 文件、實測 |
| C3 | deny `Read(./*.txt)`、`Read(./**)`、`Read(**)` | P 下任何深度的 `.txt`；P 下全部；P 下全部。都不擋 O | 實測 |
| C4 | deny `Read(//絕對路徑)`、`Read(//**/secret.txt)`、`Read(~/secret.txt)` | 只擋該檔；擋任何位置；只擋 H 的檔 | 文件、實測 |
| C5 | `Read(/絕對路徑)`（單一斜線） | 對該檔不生效，沒有警告 | 文件、實測 |
| C6 | `/path` 的起點 | 專案、local、managed、命令列：P。使用者層：`~/.claude`。`--settings`：該檔所在目錄。都不含 `--add-dir` 目錄；`/src/**` 只比對起點下的 `src`，不比對 `sub/src` | 文件、實測（local、managed、附加目錄為 2.1.356） |
| C7 | 目錄 | `Read(sub)`、`Read(sub/)` 擋整個目錄 | 實測 |
| C8 | 單層目錄 `src/**` | deny、ask 比對任何深度；allow 只比對 `P/src` | 文件、實測 |
| C9 | 附加目錄 | deny 的相對規則也擋 `--add-dir` 目錄；allow 的相對規則不放行該目錄 | 文件（deny）、實測 |
| C10 | 規則含 `..` | 不生效，沒有警告 | 實測 |
| C11 | `?`、`[…]`、`{…}` | 前兩者是萬用字元；`{a,b}` 當成一般文字，並印警告 | 實測 |
| C12 | 大小寫 | 不分大小寫，Linux 也是：deny `Read(SECRET.TXT)` 擋 `secret.txt`，allow `Edit(X.TXT)` 放行 `x.txt` | 實測；文件沒寫 |
| C13 | 模型執行 `cd sub` 之後 | 起點不變 | 實測 |
| C14 | `!` 例外 | 排在後面的 `!ok.txt` 重新開放；排在前面、來自其他設定檔，或檔案位於整個被擋的目錄內，都無效。allow 清單的 `!` 同樣能排除。只能排除 `path`、`./path` 規則：[`/src/*.txt`, `!ok.txt`]、`!src/ok.txt`、`!/src/ok.txt` 都不重新開放，`//` 規則相同。`!/src/ok.txt` 以 P 為起點，放在使用者層也是 | 文件（deny、ask）、實測（後兩句為 2.1.356） |

## 工具對應
| # | 規則 | 結果 | 依據 |
|---|---|---|---|
| C20 | deny `Edit(path)` | 擋 Write、Edit、NotebookEdit | 文件、實測 |
| C21 | deny `Read(path)` | 擋 Read；也擋 Write（含建立新檔）與 Edit，不含 NotebookEdit | 文件、實測 |
| C22 | deny `Read(path)` 與 Grep、Glob | 直接指定該檔或目錄 → 拒絕。搜尋上層目錄 → 結果不含被擋的檔案，沒有提示 | 文件（盡力套用）、實測 |
| C23 | `Write(path)`、`NotebookEdit(path)`、`Grep(path)`、`Glob(path)` | 任何清單都不生效。前兩者與 `Glob` 有啟動警告，`Grep` 未見警告 | 文件、實測 |
| C24 | 只寫工具名的 deny | 只移除該工具：deny `Edit` 時 Write 仍可用；deny `Read` 時 Grep、Glob、`cat` 仍會顯示內容，Write 則被擋。`Read(*)`、`Edit(*)` 與只寫工具名相同 | 實測 |
| C25 | allow | `Edit(path)` 放行 Write；只寫 `Edit` 或 `Edit(*)` 不放行 Write | 實測 |
| C26 | ask `Edit(src/**)` | Write 也要詢問，即使有 allow `Write` 或使用 bypassPermissions | 實測 |

## 符號連結
| # | 項目 | 結果 | 依據 |
|---|---|---|---|
| C30 | deny | 要求的路徑或實際檔案，任一符合就擋 | 文件、實測 |
| C31 | allow | 兩者都要符合。`Edit(src/**)` 不放行經 `src/out→O` 的寫入，加上 `Edit(//O/**)` 才放行 | 文件、實測 |
| C32 | 規則本身經過連結目錄 | `Read(//P/dlnk/**)` 也擋實際位置 O；相對寫法 `Read(dlnk/**)` 只擋連結路徑 | 文件、實測 |
| C33 | 連結迴圈 | 拒絕讀寫 | 文件、實測 |

## Bash 與 `@`
| # | 項目 | 結果 | 依據 |
|---|---|---|---|
| C40 | deny `Read`，擋下 | `cat`、`head`、`tail`、`sed -n`、`grep`、`awk`、`cut`、`diff`、`wc`、`cp` 的來源、`< 檔`、`timeout 5 cat`、`ls <目錄>`、`cd sub && cat …` | 文件（部分指令）、實測 |
| C41 | deny `Read`，擋不住 | `cat s*.txt`、`grep -r … .`、`python3 -c` 自行開檔 | 文件（後兩者）、實測 |
| C42 | deny `Edit`，擋下 | `>`、`>>`、`tee`、`sed -i`、`cp`／`mv` 的目的地、`touch`、`rm` | 文件（部分指令）、實測 |
| C43 | deny `Edit`，擋不住 | `truncate -s0` | 實測 |
| C44 | `@檔案` | 內容不送出；引用目錄時，清單不含被擋的名稱 | 文件；檔案為實測 |

# 功能需求（FR）
## 階段 A
- **FR-298-01 路徑正規化**：檔案工具的路徑與規則的路徑都先轉成絕對路徑再比對。（C1）
  - 展開 `~/`，處理 `.`、`..`、重複斜線與結尾斜線。相對路徑以工具實際使用的工作目錄為準。
  - 檔案不存在時同樣適用。
  - 權限判定與工具實際開啟的必須是同一個路徑。
  - 不分大小寫。（C12）
- **PM 2026-12-31 更正（D-148 釐清；優先於下列條文與驗收條件中的 `fs` 敘述）：** `fs` 工具已由 D-182（PR #690）移除。所有 `fs` read／write／list 的要求與子項刪除；allow、deny、ask 中的 `fs` 規則不換算、不生效；`fs(path)` 仍依 FR-298-05 印警告。AC-298-22「與修改前相同」改以 REQ-153 C 節的模式矩陣判定。
- **FR-298-02 規則語法**：依 gitignore。`*` 不跨越 `/`，`**` 跨越；比對到目錄時包含其下所有內容；`?`、`[…]` 為萬用字元；括號與大括號是一般文字。（C2、C3、C7、C11）
  - `path`、`./path`：以會話的起始目錄為起點，執行中 `cd` 不改變。deny 與 ask 另以每個附加目錄為起點，allow 不會。（C9、C13）
  - `//path` 為絕對路徑，`~/path` 為家目錄。（C4）
  - 只有檔名時比對任何深度。單層目錄 `src/**`：deny、ask 比對任何深度，allow 只比對起始目錄下的 `src`。（C2、C8）
  - `Read(*)`、`Edit(*)` 等同只寫工具名。
- **FR-298-03 工具對應（帶路徑的規則）**：deny、ask、allow 都適用。（C20～C22、C25、C26）

  | 規則 | 適用 |
  |---|---|
  | `Edit(path)` | Write、Edit、NotebookEdit、`fs` 的 write |
  | `Read(path)` | Read、Grep、Glob、`fs` 的 read 與 list |
  | deny `Read(path)` 另外適用 | Write、Edit、`fs` 的 write |

  - Grep、Glob、`fs` list：目標本身被 deny → 拒絕。目標是上層目錄 → 結果略過被擋的檔案，包括檔名、內容與計數。被擋的檔案不得先讀出內容再過濾。
  - Glob 的目標取 pattern 開頭不含萬用字元的目錄。pattern 含 `..` 或絕對路徑時，結果逐一比對。
  - ask `Read(path)`：目標本身符合時詢問；搜尋上層目錄不詢問（照 CC 文件）。
- **FR-298-04 只寫工具名的規則**：照 C24，另外納入 ommd 專有的 `fs`（ommd 自訂）：
  - deny `Read` → `fs` 的 read、list 也拒絕。deny `Edit` 或 deny `Write` → `fs` 的 write 也拒絕。ask 相同。
  - allow `Read`、`Edit`、`Write` 不放行 `fs`。`fs` 只由 allow `fs` 或帶路徑的規則放行。
  - deny `fs` 照舊擋下 `fs` 的所有操作。
  - deny `Read` 不擋 Grep、Glob，與 CC 相同。使用文件須寫明：要保護檔案請寫 `Read(路徑)`。
- **FR-298-05 不比對路徑的寫法**：`Write(path)`、`NotebookEdit(path)`、`Grep(path)`、`Glob(path)`、`fs(path)`（`path` 不是 `*`）。
  - 啟動時印一行警告，含規則、設定檔與建議寫法：前兩者改用 `Edit(path)`，`Grep`、`Glob` 改用 `Read(path)`，`fs` 依用途改用 `Read` 或 `Edit`。`Grep` 也要警告，比 CC 多。
  - allow 不生效，改為照模式詢問或拒絕。deny、ask 依 FR-298-06。
- **FR-298-06 既有的 deny、ask 不得靜默失效**（ommd 自訂，PM 2026-12-23 核准）：
  - 只有 CC 不生效的寫法保留改版前的字串比對，並在啟動時警告，附上建議寫法。只適用 deny 與 ask，allow 一律用新的比對。
  - 保留的寫法：`Write(path)`、`NotebookEdit(path)`、`Grep(path)`、`Glob(path)`、`fs(path)`、單一斜線的絕對路徑、含 `..` 的規則。
    - `Grep(path)`、`Glob(path)`、`fs(path)` 改版前就不生效，沒有可保留的比對，只需警告。
    - 單一斜線的絕對路徑沿用舊比對時，`*` 仍可跨越 `/`。
    - 單一斜線的部分在階段 C 完成後改依 FR-298-12。
  - CC 有定義的寫法只用新的比對，例如 `Read(**)`、`Read(*secret.txt)`，因此不再擋工作目錄外的檔案。
  - 只靠舊比對命中時，拒絕訊息也附上建議寫法。
  - 階段 A 的 allow 若以單一斜線開頭，以正規化後的絕對路徑比對，維持現有用途；階段 C 改為 FR-298-08。

## 階段 B
- **FR-298-07 符號連結**：檢查要求的路徑與解析後的實際路徑。
  - deny、ask：任一符合就生效。allow：兩者都符合才放行。（C30、C31）
  - `//`、`~/`、`/` 開頭的 deny、ask 規則若經過連結目錄，也套用到實際位置。（C32）
  - 懸空連結解析到它指向的位置；迴圈或無法解析時拒絕。（C33、REQ-289 FR-289-05 d）
  - 重用 D-134 的解析函式，不另寫一份。
  - Grep、Glob 的結果逐檔套用。

## 階段 C
- **FR-298-08 `/path` 的起點**：依規則來源決定。（C6）
  - 專案層、local 層、命令列與會話中新增的規則：起始目錄。
  - `--settings`：該檔所在目錄。使用者層：該設定檔所在目錄，即 `~/.ommd` 或 `~/.claude`（前者為 ommd 自訂）。`OMMD_SETTINGS_FILE` 比照 `--settings`。
  - managed：起始目錄（CC 2.1.356 實測，更正原本的「該設定檔所在目錄」）。
  - 只比對起點下的路徑，不套用到附加目錄；`/src/**` 不比對其他深度的 `src`。deny、ask、allow 相同。
- **FR-298-09 `!` 例外**：排除同一來源、同一清單中排在前面的相對規則所比對的檔案。限制依 C14。
  - 不能排除 `/`、`~/`、`//` 開頭的規則，也不能排除依舊比對命中的檔案（FR-298-06、12）。
  - `!` 後面接 `/`、`~/`、`//` 時，仍以起始目錄為起點。
  - 階段 C 完成前，`!` 規則不生效並印警告；完成後不再警告。
- **FR-298-12 單一斜線規則的警告與舊比對**（ommd 自訂；CC 沒有警告，也不保留）：階段 C 完成後，單一斜線是 CC 有定義的寫法，一律先依 FR-298-08 比對。只有「疑似絕對路徑」的規則另外處理。
  - **判準**：取規則開頭、第一個萬用字元（`*`、`?`、`[`）所在層之前的各層。分別從檔案系統根目錄與規則起點逐層查看，計算連續存在的層數。根目錄的層數較多，就是疑似絕對路徑；相同或較少則不是，下一項除外。
  - **managed、命令列、會話中新增的 deny 與 ask（PM 裁決 2026-12-23）**：根目錄至少有一層存在，就是疑似絕對路徑，不論起點有幾層。這些規則由組織或使用者寫，起點卻是 repo；若比較層數，repo 放一個同名目錄就能讓保護無聲失效。
    - 裁決原文只寫「層數相同」。SA 擴大到起點層數較多的情況：規則為 `/home/u/new.txt`，系統尚無此檔，而 repo 有 `home/u/new.txt` 時，起點多一層，同樣會失效。
    - 這三個來源的 allow 依一般判準。
  - 啟動時對每條規則判定一次，會話中不變；會話中新增的規則在新增時判定。只查檔案是否存在，查詢失敗視為不存在。

  | 規則 | 狀況 | 專案、local、使用者層、`--settings` | managed、命令列、會話中新增的 deny、ask |
  |---|---|---|---|
  | `/src/**` | 系統沒有 `/src` | 照 CC，不警告 | 相同 |
  | `/**`、`/*.txt`、`/**/secret.txt` | 第一層就是萬用字元，層數都是 0 | 照 CC，不警告 | 相同 |
  | `/lib/**` | 系統與專案都有 `lib` | 層數相同，照 CC，不警告 | **疑似，警告** |
  | `/lib/**` | 只有系統有 `/lib` | 疑似，警告 | 相同 |
  | `/home/u/p/secret.txt` | 起點沒有 `home/u/p` | 疑似，警告 | 相同 |

  - **疑似的 deny、ask**：除了 FR-298-08，也保留 FR-298-06 的舊比對，並在啟動時警告。
  - **疑似的 allow**：只依 FR-298-08，不保留舊比對，但仍警告，因為階段 A 可用的 `Edit(/home/u/p/**)` 會停止放行。
  - **警告內容**：規則、設定檔、實際起點，並說明要指絕對路徑時改用 `//…`。
  - **不是疑似的規則**：不警告，也不做舊比對；拒絕訊息不附改寫建議。
  - `/` 開頭且含 `..` 的規則仍依 FR-298-06 警告並保留舊比對。`Write`、`Grep` 等五種工具寫法仍依 FR-298-05。

## 階段 D
- **FR-298-10 Bash 的檔案指令**：`Read(path)`、`Edit(path)` 的 deny、ask 套用到可辨識的檔案指令與重新導向。
  - 至少涵蓋 C40、C42 的每一項。複合命令逐段判定，`cd` 之後的相對路徑以新目錄計算。
  - C41、C43 不要求擋下。使用文件須寫明這個限制，並指向 sandbox。
  - 斷詞、`cd` 處理與路徑解析重用 D-134、D-140、D-135 的共用函式。
  - **規則對應（PM 裁決 2026-12-23，D-223，CC 2.1.357 實測）：** 只寫入或刪除的目標（`>`、`>>`、`tee`、`touch`、`rm`，`cp`、`mv` 的目的地）只比對 `Edit(path)`，不受 `Read(path)` 限制；FR-298-03 表中「deny `Read(path)` 另外適用」只限檔案工具。`cp`、`mv` 的來源與 `sed -i` 的目標兩種規則都比對；其他讀取來源只比對 `Read(path)`。硬連結（`ln`）的來源比對 `Read(path)`，目的地比對 `Edit(path)`（ommd 自訂，CC 都不擋）。`ln -s` 不要求檢查（CC 相同）。
  - 本條只增加拒絕與詢問。`Edit(path)`、`Read(path)` 的 allow 不放行 Bash 命令；acceptEdits 的自動放行仍依 D-134、D-135、D-140。

## 階段 E
- **FR-298-11 `@` 引用**：被 deny `Read(path)` 比對到的檔案，內容不送出；引用目錄時清單略過被擋的名稱。貼上的圖片路徑同樣處理。（C44、文件）

# 非功能需求（NFR）
- NFR-298-01：比對只有一份實作，deny、ask、allow 與所有檔案工具共用。放在新模組，`permission_rules.rs` 不得變大。
- NFR-298-02：判定順序不變（deny ＞ ask ＞ allow，deny 在所有模式生效）。工作目錄圍欄（REQ-172）與受保護路徑不因 allow 規則放寬。
- NFR-298-03：可讀取檔案中繼資料以解析連結，不得讀檔案內容或使用網路。單次判定維持 1 ms 內（本機磁碟、100 條規則）。
- NFR-298-04：規則無法解析時：allow 不生效；deny、ask 印警告並依 FR-298-06 保留舊比對。
- NFR-298-05：拒絕訊息含命中的規則與設定檔（NFR-153-02），不含檔案內容。

# 驗收條件（AC）
**共同要求：** 隔離 HOME、假檔案、本機 stub，檢查 stub 收到的工具結果。每個 deny 案例都先在沒有規則時執行，確認讀得到或寫得進去。deny 案例使用 bypassPermissions，另有註明者除外。

「七種寫法」：`secret.txt`、`./secret.txt`、絕對路徑、`sub/../secret.txt`、`.//secret.txt`、`<P>//secret.txt`、`~/…`（P 放在 H 之下）。前五種與 PM 探針相同。

路徑參數中的 `<P>`、`<O>` 是完整絕對路徑；規則中的 `<P>`、`<O>` 不含開頭的斜線，所以 `//<P>/x` 是絕對路徑規則，`/<P>/x` 是單一斜線。

## 階段 A：交接單的兩張表
- **AC-298-01**（表一，Read 工具）：每格單獨執行，都要擋下。

  | deny 規則 | `secret.txt` | `./secret.txt` | 絕對路徑 |
  |---|---|---|---|
  | `Read(./secret.txt)` | 擋（現況讀到） | 擋 | 擋（現況讀到） |
  | `Read(./*.txt)` | 擋（現況讀到） | 擋 | 擋（現況讀到） |
  | `Read(./**)` | 擋（現況讀到） | 擋 | 擋（現況讀到） |
  | `Read(secret.txt)` | 擋 | 擋（現況讀到） | 擋（現況讀到） |
  | `Read(**/secret.txt)` | 擋（現況讀到） | 擋 | 擋 |
  | `Read(*secret.txt)` | 擋 | 擋 | 擋 |

- **AC-298-02**（表二第 1 列）：deny `Edit(./secret.txt)`，acceptEdits，以 Write 用七種寫法各寫一次 → 全部拒絕，檔案不變。Edit、`fs` write 各以三種寫法重做 → 相同。
- **AC-298-03**（表二第 2 列）：deny `Read(*secret.txt)`。Grep 指定該檔 → 拒絕。Grep 指定其目錄 → 結果沒有該檔的名稱、內容與計數，同目錄的 `ok.txt` 仍列出。
- **AC-298-04**（表二第 3 列）：deny `Read` 與 deny `Read(secret.txt)` 各一次，`fs` read → 拒絕。前者 `fs` list 也拒絕；後者 list 上層目錄時沒有 `secret.txt`。
- **AC-298-05**（表二第 4 列）：deny `Edit`、deny `Write` 各自單獨與兩者同時，`fs` write → 拒絕，檔案不變。
- **AC-298-06**（表二第 5 列）：deny `fs(*secret.txt)` → 啟動警告含建議寫法；改用建議的 `Read(*secret.txt)` → `fs` read 被擋。deny `fs` → 所有操作被擋。

## 階段 A：其他
- AC-298-07（C1）：deny `Read(secret.txt)`，Read 以七種寫法讀取 → 全部拒絕。
- AC-298-08（C2～C4、C7）：deny `Read(secret.txt)` → 擋 `sub/deep/secret.txt`，不擋 O 與 H 的同名檔。`Read(//**/secret.txt)` → 三處都擋。`Read(~/secret.txt)` → 只擋 H。`Read(//<P>/secret.txt)` → 不擋 `sub/secret.txt`。`Read(sub)` → 擋 `sub/deep/secret.txt`。
- AC-298-09（C9、C13）：`--add-dir O`、deny `Read(secret.txt)` → O 的檔也擋。先執行 Bash `cd sub` 再讀 `<P>/secret.txt` → 仍擋。
- AC-298-10（C21）：deny `Read(new.txt)`（檔案不存在），以 Write、`fs` write 建立 → 拒絕，檔案沒有產生。
- AC-298-11（C22）：deny `Read(secrets/**)`。Glob `**/*.txt` → 不含 `secrets/` 的檔案。Glob `secrets/*`、Grep 指定 `secrets` → 拒絕。
- AC-298-12（C12）：deny `Read(SECRET.TXT)` → 擋 `secret.txt`。
- AC-298-13（C26）：ask `Edit(src/**)`，bypassPermissions、`-p`，Write `src/n.ts` → 拒絕並註明需要核准；Write `y.txt` → 成功。
- AC-298-14（FR-298-06）：下列 deny 在改版前擋得到的呼叫，改版後仍擋下，拒絕訊息含建議寫法：`Write(secret.txt)` 對 Write `secret.txt`；`Read(/<P>/secret.txt)` 對絕對路徑；`Read(../o/secret.txt)` 對相同字串；`Read(/<P>/*.txt)` 對 `<P>/sub/a.txt` 的絕對路徑。這四條規則啟動時都有警告。
  - 對照（C2、C3）：deny `Read(**)`、`Read(*secret.txt)` 各一次 → 不擋 O 的 `secret.txt`（絕對路徑），也沒有警告；P 內的 `secret.txt` 擋下。
- AC-298-15（FR-298-05）：五種寫法各放入 allow、ask、deny → 每條印一次警告，含規則、設定檔與建議寫法。

## 階段 A：allow 不得放寬
使用 default 模式與 `-p`，除非註明。「不放行」指檔案沒有產生。
- AC-298-16（C8）：allow `Edit(src/**)`。Write `src/a.ts` 以相對、`./`、絕對三種寫法 → 成功。`vendor/src/a.ts`、`src/../o2.ts`、`<P>/src/../../o/x` → 不放行。
- AC-298-17：allow `Edit(**)` → P 內成功；O、H 不放行。allow `Edit(x.txt)`、`--add-dir O` → O 的 `x.txt` 不放行。
- AC-298-18（C25）：allow `Edit` → Write 與 `fs` write 不放行。allow `Edit(src/**)` → `fs` write `src/a.ts` 成功。
- AC-298-19（FR-298-05）：allow `Write(src/**)` → Write `src/a.ts` 不放行，有警告。
- AC-298-20：allow `Edit(**)` 加 deny `Edit(secret.txt)` → Write `./secret.txt` 拒絕。
- AC-298-21（NFR-298-02）：allow `Edit(//**)`，寫入 `.git/hooks/p`、`~/.claude/settings.json` → 結果與未修改前的受保護路徑規則相同，不因本 REQ 放行；啟用工作目錄外禁止寫入時，O 仍拒絕。
- AC-298-22：沒有任何規則時，六種權限模式對 Read、Write、Edit、Grep、Glob、`fs` 的結果與修改前相同。

## 階段 B
- AC-298-30（C30）：`lnk.txt→secret.txt`，deny `Read(secret.txt)`：Read、Grep、`fs` 讀 `lnk.txt` → 拒絕。deny `Edit(secret.txt)`：Write、Edit、`fs` 寫 `lnk.txt` → 拒絕，目標不變。
- AC-298-31（C31）：`src/out→O`，allow `Edit(src/**)`，Write `src/out/x` → 不放行；加上 allow `Edit(//<O>/**)` → 規則符合，再依 REQ-289 FR-289-05 d 判定。
- AC-298-32（C32）：`dlnk→O`。deny `Read(//<P>/dlnk/**)` → O 的實際路徑也擋。deny `Read(//<O>/**)` → `dlnk/secret.txt` 也擋；Grep、Glob 搜尋 P 不列出 `dlnk` 內的檔案。
- AC-298-33（C33）：連結迴圈 → 讀寫都拒絕，會話繼續。懸空連結指向被 deny 的路徑 → Write 拒絕，目標沒有產生。

## 階段 C
階段 C 的案例使用根目錄不存在的名稱（例 `/src`、`/secret.txt`），執行前先確認；另有註明者除外。
- AC-298-40（C6、FR-298-08）：同一條 `Read(/secret.txt)` 分別放在專案、local、managed、`--disallowedTools` → 只擋 `<P>/secret.txt`，不擋 `sub/secret.txt`、managed 設定檔目錄的檔，以及 `--add-dir O` 的 `O/secret.txt`。放在使用者層 → 只擋該設定檔目錄的檔，`~/.ommd`、`~/.claude` 各測一次。放在 `--settings` 檔 → 只擋該檔目錄的檔。每次都沒有警告。
  - deny `Read(/src/**)` → 擋 `<P>/src/a.txt`，不擋 `<P>/sub/src/a.txt`。deny `Read(/**)` → 擋 P 下全部，不擋 O。兩者都沒有警告。
- AC-298-41：allow `Edit(/src/**)`：放在專案層 → 放行 `<P>/src`，不放行 `<P>/sub/src`。放在使用者層 → 不放行 `<P>/src`。兩者都沒有警告。
  - allow `Edit(/<P>/**)`（專案層）→ Write `<P>/a.txt` 不放行，啟動警告建議 `Edit(//<P>/**)`；改用建議寫法 → 放行，沒有警告。
- AC-298-42（C14）：[`Read(*.txt)`, `Read(!ok.txt)`] → `ok.txt` 可讀，其他擋下。順序對調、`!` 放在另一個設定檔、[`Read(secrets/**)`, `Read(!secrets/public/**)`] → 都不重新開放。allow [`Edit(*.txt)`, `Edit(!x.txt)`] → `x.txt` 不放行。以上都沒有「尚不支援」的警告。
  - `/` 規則不能被排除：[`Read(/src/*.txt)`, `Read(!ok.txt)`]，以及後者改為 `!src/ok.txt`、`!/src/ok.txt` → `src/ok.txt` 都仍擋下。
  - `!` 的起點：[`Read(*.txt)`, `Read(!/src/ok.txt)`] 放在專案層與使用者層各一次 → `<P>/src/ok.txt` 可讀，其他擋下。
- AC-298-43（FR-298-12，deny 與 ask）：專案層 deny，P 內沒有同名的上層目錄。
  - `Read(/<O>/secret.txt)`、`Read(/<O>/*.txt)` → 以絕對路徑讀 `<O>/secret.txt` 擋下；後者也擋 `<O>/sub/a.txt`。啟動時各警告一次，含起點與 `//` 寫法；拒絕訊息含建議寫法。ask 相同，`-p` 拒絕。
  - 改用 `Read(//<O>/secret.txt)` → 擋下，沒有警告。
  - [`Read(/<O>/*.txt)`, `Read(!secret.txt)`] → `<O>/secret.txt` 仍擋下。
  - AC-298-14 的四條規則結果不變。
  - 同名目錄：P 內建立與 `/<O>` 相同的完整目錄，規則 `Read(/<O>/**)`：
    - 放在 managed、`--disallowedTools`、會話中新增（`/permissions`，只限本次會話）各一次 → 系統上的 `<O>/secret.txt` 與 P 內同名目錄的檔案都擋下，並有警告。managed 的 ask 相同，`-p` 拒絕。
    - P 內的同名路徑再多一層（規則 `Read(/<O>/new/x.txt)`，系統只有 `<O>`，P 內有完整路徑），放在 managed → 仍警告；之後在系統上建立 `<O>/new/x.txt` → 擋下。
    - 放在專案層、local 層各一次 → 不擋系統上的檔案，只擋 P 內的，沒有警告。
  - ommd 若沒有會話中新增規則的功能，該案例記為不適用並寫明理由。
- AC-298-44（FR-298-12，判準）：以可注入根目錄的單元測試驗證。以下為專案層。`/lib/**`：只有根目錄有 `lib` → 警告並保留舊比對；兩邊都有 → 不警告，根目錄的 `/lib/x` 不擋；只有起點有、兩邊都沒有 → 不警告。`/a/b/c`：根目錄有 `a/b`、起點只有 `a` → 警告。判定後才建立目錄 → 同一會話的結果不變。
  - managed、命令列、會話中新增的 deny 與 ask：`/lib/**` 兩邊都有 → 警告並保留舊比對；`/a/b`：根目錄只有 `a`、起點有 `a/b` → 警告並保留舊比對；只有起點有、兩邊都沒有、`/**` → 不警告。
  - 同三個來源的 allow `Edit(/lib/**)` 兩邊都有 → 不警告，只放行起點下的 `lib`。

## 階段 D
- AC-298-50（C40）：deny `Read(secret.txt)`、`Read(secrets/**)`，C40 每個指令各一次，`cat` 另以七種寫法 → 全部拒絕。`cat ok.txt` 成功。
- AC-298-51（C42）：deny `Edit(secret.txt)`，C42 每個指令各一次 → 全部拒絕，檔案不變。
- AC-298-53（D-223）：deny `Read(secret.txt)`，bypassPermissions：`echo x > secret.txt`、`>>`、`tee`、`cp other.txt secret.txt`、`rm secret.txt` 都執行；`sed -i`、`mv secret.txt new.txt`、`cp secret.txt new.txt` 都拒絕。deny `Edit(secret.txt)`：`cp secret.txt new.txt` 拒絕。
- AC-298-52：allow `Read(**)`、`Edit(**)`，default 模式 → Bash `python3 x.py` 與 `touch a` 的結果和沒有規則時相同。

## 階段 E
- AC-298-60（C44）：deny `Read(secret.txt)`，提示含 `@secret.txt`、`@./secret.txt`、絕對路徑 → 請求不含檔案內容。`@目錄` 的清單不含 `secret.txt`。沒有規則時包含，作對照。

# 已裁決（PM，2026-12-23，handoff/D-148-path-rules-sa.md）
- **OQ-1：部分核准。** CC 不生效的寫法保留舊比對並警告；CC 有定義的寫法一律照 CC（FR-298-06）。
- **OQ-2：核准。** deny `Read` 不擋 Grep、Glob；`fs` 由 `Read`、`Edit`、`Write` 一併限制（FR-298-04）。
- **OQ-3：核准。** 規則不分大小寫，使用文件須寫明 Linux 上的影響（FR-298-01）。

# 行為變更（須寫進 changelog）
- `Read(路徑)`、`Edit(路徑)` 的 deny 與 ask 適用同一檔案的所有寫法，以及 Write、Grep、Glob、`fs`。
- allow `Edit(路徑)` 也放行 Write；allow `Write(路徑)` 不再生效，請改用 `Edit(路徑)`。
- allow 的 `*` 不再跨越 `/`；只有檔名的規則比對任何深度。
- deny、ask 的 `Read(**)`、`Read(*secret.txt)` 等相對規則只涵蓋起始目錄與附加目錄，**不再擋其他位置的檔案**。要擋任何位置的某個檔名，請用 `Read(//**/檔名)`；要停用 Read 工具，請用 `Read`（不擋 Grep、Glob）；連 Grep、Glob 一起擋，請用 `Read(//**)`。`Edit` 的相對規則同樣改變；要擋任何位置的編輯，請用 `Edit(//**)`，因為只寫 `Edit` 不擋 Write。
- `Write(path)`、單一斜線絕對路徑、含 `..` 的 deny 與 ask 照舊生效，但啟動時會警告並建議新寫法。
- 階段 C：`/path` 改以規則來源的目錄為起點，不再是絕對路徑。allow `Edit(/home/u/p/**)` 停止放行，請改用 `Edit(//home/u/p/**)`。deny、ask 只有疑似絕對路徑時保留舊比對並警告；系統與專案有同名目錄時（例 `/etc/**`），專案層與 local 層的規則只擋專案內的目錄，也不警告，要擋系統目錄請用 `Read(//etc/**)`（使用文件也須寫明）；managed、命令列與會話中新增的規則兩邊都擋，並警告。
- 規則不分大小寫。在 Linux 上，allow `Edit(X.txt)` 也會放行 `x.txt`（使用文件也須寫明）。

# 建議里程碑
開放線 v0.11.0。階段 A 為 High／L，B 為 High／M，C 為 P2／M，D 為 High／M，E 隨 `@` 引用功能。B、D 仍可讓模型讀到 deny 的檔案，建議緊接在 A 之後。

# 變更紀錄
- 2026-12-23：初版（SA，依 handoff/D-148-path-rules-sa.md）。
- 2026-12-23：PM 採用。依 OQ-1 裁決縮小 FR-298-06 的保留範圍，修訂 AC-298-14 與行為變更；OQ-1～3 標記已裁決；補上任務編號。
- 2026-12-23：依 PM 派工修訂階段 C（SA-322）：新增 FR-298-12（單一斜線規則的警告與舊比對）、AC-298-43、44；AC-298-40～42 同步。依 CC 2.1.356 補測更正 managed 的起點，並補上附加目錄與 `!` 的限制。
- 2026-12-23：PM 採用 e12460d46，並裁決 managed、命令列、會話中新增的 deny 與 ask 在同名目錄時仍保留舊比對；補入 FR-298-12、AC-298-43、44 與行為變更。
