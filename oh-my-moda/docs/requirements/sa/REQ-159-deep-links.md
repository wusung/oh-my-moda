# 功能描述

為 ommd 實作 deep link（`ommd://` 自訂 URL scheme）：作業系統層級點擊連結 → 於新終端視窗開啟 ommd 會話、於指定工作目錄、提示詞預填（不自動送出）。用途：runbook／告警／儀表板／README 中嵌入一鍵診斷入口。

**對標對象**：Claude Code 的 `claude-cli://` deep link。ommd 對齊的是功能與語意，**不是 scheme 字面**：OS URL scheme 是全域命名空間，後註冊者會覆蓋先註冊者；ommd 註冊 `claude-cli://` 會劫持 CC 的連結（反之亦然）。依 PM 裁決（2026-12-05，handoff/SA-159-pm-ruling.md (b)），ommd 一期起一律使用 `ommd://`，文件、REQ、handler 註解均須明示 ommd **不讀寫 `claude-cli://`**；若使用者機器同時裝有 CC，兩者互不干擾。

Claude Code 現況（官方文件）：使用者首次在互動會話「送出任一則訊息」時（或以 agent view 啟動 `claude agents` 於已信任資料夾），CLI 會向 OS 註冊 `claude-cli://` handler；之後任何應用點擊該 scheme 的 URL，OS 即啟動 Claude Code，開新終端視窗、切到指定目錄、把 `q` 參數內容預填進輸入框，顯示 `Prompt from an external link` 警示行，使用者按 Enter 才送出。

# 來源（官方文件逐字引用，2026-12-05 讀取）

來源：https://code.claude.com/docs/en/deep-links.md

> **引用說明**：以下為 Claude Code 官方文件原文，scheme 字面為 `claude-cli://`，逐字保留未改。ommd 對應實作一律以 `ommd://` 取代（參數語意、上限、註冊語意逐項對齊，僅 scheme 字面替換）。

> "A deep link is a `claude-cli://` URL that opens Claude Code in a new terminal window. The URL can carry a working directory and a prompt to pre-fill."

> "when you do either of these: Send anything to an interactive `claude` session, such as a message or `/help`. Starting one and sending nothing doesn't register the handler. / Start Claude Code in agent view, such as with `claude agents`, in a folder you've trusted"

> "Registration writes to user-level locations only:"
> | Platform | Handler location |
> | - | - |
> | macOS | `~/Applications/Claude Code URL Handler.app` |
> | Linux | `claude-code-url-handler.desktop` under `$XDG_DATA_HOME/applications`, defaulting to `~/.local/share/applications` |
> | Windows | `HKEY_CURRENT_USER\Software\Classes\claude-cli` |

> "On macOS, Claude Code remembers the terminal from your most recent interactive session and reuses it, supporting iTerm2, Ghostty, kitty, Alacritty, WezTerm, and Terminal.app. On Linux it honors the `$TERMINAL` environment variable, then `x-terminal-emulator`, then a list of common emulators. On Windows it prefers Windows Terminal, then PowerShell, then `cmd.exe`."

> "To prevent registration entirely, set `disableDeepLinkRegistration` to `\"disable\"` in `settings.json`. To enforce this across an organization so users cannot re-enable it, set it in managed settings instead. Claude Code's `disableDeepLinkRegistration` setting covers `claude-cli://` links only."

參數語意：

> "A deep link starts with `claude-cli://open`, followed by optional query parameters."

| Parameter | 語意（原文） |
| - | - |
| `q` | "Text to pre-fill in the prompt box. URL-encode the value. Use `%0A` for line breaks in multi-line prompts. Maximum 5,000 characters." |
| `cwd` | "Absolute path to use as the working directory. Network and UNC paths are rejected, and so are paths that contain `..` segments or invisible or bidirectional control characters." |
| `repo` | "A GitHub `owner/name` slug. Claude Code resolves it to a local clone it has seen before and starts there. If you have no matching clone, the session opens in your home directory instead." |

> "If you pass both, `cwd` takes precedence and `repo` is ignored, even if the `cwd` path does not exist."
> "`repo` opens the linked repository's clone or worktree where you most recently ran `claude`. Each time you run `claude` in a Git repository, Claude Code records that directory's path against the repository's GitHub `owner/name` slug. Claude Code tracks clones and worktrees separately."
> "The link does not change which branch is checked out. The session opens in whatever state that directory is currently in."
> "The welcome header shows which path it picked so you can confirm the right clone opened."

開啟後行為：

> "When the session opens, a warning line below the input box reads `Prompt from an external link` and stays visible until you send or clear the prompt. For prompts over 1,000 characters, the warning includes the character count and tells you to scroll and review the full text before pressing Enter… Permission rules, `CLAUDE.md`, and trust prompts for the selected directory apply the same way as for any other session."

安全與平台限制：

> "A GitHub README, issue, or wiki shows only its label with no clickable link… put the deep link in a code block so readers can see the URL and paste it into their browser's address bar."
> "If you are on Linux without a desktop environment, `xdg-open` may have nothing to dispatch to."
> "The `xdg-open` command is part of the `xdg-utils` package, which minimal server images, containers, and WSL distributions often leave out."
> "Registration happens when you send something, not when the session starts."

# 現況（ommd，2026-12-05 實測）

- crates 內無任何 `claude-cli://`／`ommd://`／deep link／URL scheme handler 註冊邏輯（`grep -ri 'claude-cli://\|deep.link\|disableDeepLinkRegistration' crates/ docs/` 無命中，README 總表無此列）。
- ommd 無「seen clones」登錄（`repo` slug→path 解析的前提）；ommd 無 URL scheme handler 註冊機制；無「link 開啟會話」入口。
- ommd 於 headless Linux／CI 為主要執行環境，桌面註冊（.desktop／XDG）與終端啟動路徑需獨立驗證；headless 無桌面環境為一等公民場景（見 FR-159-08b）。

# 使用者故事

作為把 ommd 用於事故應變／runbook 導覽的團隊，我希望在 wiki／告警／README 中放一個 `ommd://…` 連結，值班人員點一下就能在正確 repo、帶著預填的診斷 prompt 開啟 ommd 會話，而不必手抄指令與路徑。

# 功能需求 (FR)

## A. 連結格式與解析
- FR-159-01：支援 `ommd://open` 及選項參數 `q`／`cwd`／`repo`；未知 scheme／子路徑（非 `open`）一律拒絕並顯示錯誤，不得靜默忽略。
- FR-159-02：`q`：URL-decode 後填入輸入框（不自動送出）；長度上限 5,000 字元，超限拒絕並報錯、不啟動會話（PM 2027-01-01，照 CC）；`q` 亦須接受 `%0A` 換行。控制字元拒絕、零寬字元移除、`+` 視為空白、未知參數忽略、重複參數取第一個（照 CC 實測，見末節）。
- FR-159-03：`cwd`：必須絕對路徑；拒絕網路／UNC 路徑、含 `..` 路徑、含不可見或雙向控制字元（Unicode Cf 類）路徑；拒絕時不啟動會話並回報原因。
- FR-159-04：`repo`：GitHub `owner/name` slug；解析依據 FR-159-18／FR-159-19 的 seen-clones 登錄（取 last_used 最新且目錄仍存在的 entry）；查無時以家目錄開啟（CC 語意）並於歡迎標頭顯示實際路徑；分支不切換（開啟時目錄即當前狀態）。
- FR-159-05：`cwd` 與 `repo` 同時給時 `cwd` 優先（即使路徑不存在，`repo` 不生效，與 CC 一致）。
- FR-159-06：連結中不得執行任何 shell／shell 字元插值；`q` 僅作為文字預填，不構成命令注入面。

## B. 註冊（OS handler）
- FR-159-07：於使用者「互動會話首次送出任一訊息」（首個 user message 送出事件）時，及「agent view（`ommd agents` 等效）於已信任資料夾啟動時」，向 OS 註冊 `ommd://` handler；僅註冊不啟動不觸發（僅啟動互動會話而不發送訊息不註冊）。實作掛在 ommd 既有訊息送出路徑，不另開計時器。**agent view 觸發點隨 REQ-084 落地後接線；REQ-084 未落地前 agent view 路徑不註冊（不假裝支援）；REQ-084 落地後補接，不需另立 REQ。**
- FR-159-08：註冊位置（僅使用者層級位置；不得寫入系統級位置）：
  - Linux：`$XDG_DATA_HOME/applications/ommd-url-handler.desktop`（`$XDG_DATA_HOME` 未設時 `~/.local/share/applications/`）。
  - macOS `~/Applications/Claude Code URL Handler.app` 等效物、Windows `HKCU\Software\Classes\ommd`：**二期，另案裁決**；一期不實作、不驗收。一期 FR／AC 範圍僅 Linux。
- FR-159-08b（headless 註冊策略）：無桌面環境（`$XDG_CURRENT_DESKTOP`／`$DISPLAY`／`$WAYLAND_DISPLAY` 皆空，或 `xdg-open` 不存在）時，註冊為 **no-op＋單行 stderr 說明**（訊息含「headless 環境，deep link 未註冊」字樣），正常啟動會話，**不產生 `.desktop`**；「未註冊」不視為錯誤，不得中止會話。有桌面環境時依 FR-159-08 正常註冊。
- FR-159-09：handler 啟動終端模擬器：Linux 依 `$TERMINAL` → `x-terminal-emulator` → 常見模擬器列表順序。macOS 終端選擇（iTerm2／Ghostty／kitty／Alacritty／WezTerm／Terminal.app）與 Windows（Windows Terminal → PowerShell → `cmd.exe`）移二期。handler 解析邏輯須保留跨平台結構，避免二期重寫。
- FR-159-10：`disableDeepLinkRegistration: "disable"`（settings.json）時完全不註冊（含不覆寫既有 handler）；managed settings 可強制此值，且使用者無法以一般設定覆蓋。**此設定鍵不限平台，保留。**
- FR-159-11：註冊為覆寫式冪等操作；重複註冊不得產生殘留或損毀既有 `.desktop` 條目；handler 內容（`Exec=` 行）以 `std::env::current_exe()` 解析當前執行檔絕對路徑寫入（不假設 PATH），對齊「如實反映目前安裝路徑」；文件註明手動安裝於非 PATH 目錄亦可運作。執行檔解析須保留跨平台結構，供二期 macOS／Windows 沿用。

## C. 會話開啟行為
- FR-159-12：點擊連結 → OS 啟動 handler → 開新終端視窗跑 ommd，工作目錄依 FR-159-03/04/05 決定，prompt 預填 FR-159-02 解碼內容。
- FR-159-13：開啟的會話在輸入框**下方**常駐警示行 `Prompt from an external link`，直至使用者送出或清除；`q` 長度 >1,000 字元時附加字元數與「請向下捲動檢閱後再按 Enter」提示。
- FR-159-14：權限規則、`AGENTS.md`、信任提示（workspace trust）與一般互動會話完全一致；deep link 不構成任何授權提升（預填 ≠ 已同意）。
- FR-159-15：歡迎標頭顯示實際開啟的路徑（供使用者確認 repo 解析結果）。

## D. seen-clones 登錄（`repo` 解析前提）
- FR-159-18：登錄檔路徑 `$XDG_STATE_HOME/oh-my-moda/seen-clones.json`（`$XDG_STATE_HOME` 未設時預設 `~/.local/state/oh-my-moda/seen-clones.json`）。內容僅一層映射：`"<owner>/<name>" → [{ "path": "<絕對路徑>", "last_used": "<RFC 3339 時間戳>" }, ...]`，僅此三項，不含 remote URL 以外任何資訊。
- FR-159-19：寫入時機＝ommd 於 git 工作樹內啟動互動會話時，以 `git remote get-url origin` 解析 `owner/name` slug 後 upsert（新 path 附加一列；同 slug 同 path 更新 `last_used`）。**解析失敗（非 GitHub remote／無 origin／git 不可用）→ 不寫入、不報錯。** clone 與 worktree 分開記錄（不同路徑＝各自一列）。不與 CC 共用任何登錄檔（CC 格式未公開、並發寫入會互毀）；僅本機、不上傳、不含憑證。
- FR-159-20：`repo` 解析取 last_used 最新且目錄仍存在的 entry；皆不符 → 家目錄（FR-159-04）。登錄檔可整檔刪除（刪除後 `repo=` 一律落回家目錄，不影響其他功能）；ommd 不讀寫任何 CC 的 deep-link／seen-clones 狀態，亦不讀寫 `claude-cli://`。

## E. 未註冊與錯誤情境
- FR-159-16：Linux 無 `xdg-open`／無桌面環境時，handler 啟動失敗須以非零退出＋可讀錯誤訊息（含 `xdg-utils` 提示）結束，不得靜默吞掉。**「未註冊」本身不是錯誤**（headless 依 FR-159-08b 正常啟動，見 AC-159-10）。
- FR-159-17：OS 不支援自訂 URL scheme（或被政策封鎖）時，連結於渲染端失效；ommd 不負責繞過（文件註明 GitHub 不渲染 `ommd://`，須以 code block 呈現）。語意不變。

# 非功能需求 (NFR)

- NFR-159-01：安全：URL 內容（`cwd`/`repo`/`q`）永遠不執行、不拼接進 shell；handler 以 execvp 類直接 exec，不經 shell 解析。
- NFR-159-02：隱私：註冊僅寫使用者層級檔案；seen-clones.json 僅本機、不上傳、不含憑證、可整檔刪除（FR-159-20）；不傳送任何資料到網路；`q` 不落盤（僅記憶體傳遞）。
- NFR-159-03：可測試：解析／驗證／註冊內容產生／seen-clones upsert 皆為純函式，可單元測試；handler 啟動路徑以 mock OS 命令測試。
- NFR-159-04：相容：與 REQ-011（settings）、REQ-153（權限）、REQ-084（agent view）、REQ-154（渲染層警示行）對齊；不引入與現有 settings 解析衝突的新鍵（僅新增 `disableDeepLinkRegistration`）。
- NFR-159-05：紅線（PM 裁決不可退讓）：`q` 永不執行、不拼 shell、不落盤；註冊僅使用者層級；FR-159-01 未知 scheme／子路徑拒絕、FR-159-14 預填≠授權語意不得放寬。

# 驗收條件（可測試）

- AC-159-01：`ommd://open?q=hello%20world` 於 handler 註冊後點擊 → 新終端視窗、工作目錄＝家目錄、輸入框預填 `hello world`、顯示 `Prompt from an external link`、未自動送出。
- AC-159-02：`cwd=/abs/path` 生效；`cwd` 含 `..`／UNC／不可見字元時拒絕並報錯；`cwd`＋`repo` 同給時採 `cwd`。
- AC-159-03：`repo=owner/name` 且此前在某 clone 執行過 ommd（seen-clones.json 已有記錄）→ 開啟該 clone（clone 與 worktree 分開記錄）；未知 slug → 開家目錄且歡迎標頭顯示實際路徑。
- AC-159-04：`q` 5,001 字元拒絕並報錯、不啟動會話；5,000 正常；`%0A` 產生換行；非法 UTF-8／不合法 % 序列 → 拒絕並報錯（不啟動會話）。
- AC-159-05：互動會話送出首則訊息後 handler 檔案出現（Linux 比對 `$XDG_DATA_HOME/applications/ommd-url-handler.desktop`）；僅啟動未送出不註冊；`disableDeepLinkRegistration="disable"` 時不註冊。
- AC-159-06：`repo` 不改變分支（開啟後 `git -C <dir> branch --show-current` 與連結前一致）。
- AC-159-07：警示行於送出或清除 prompt 後消失；權限提示／AGENTS.md／trust 提示行為與一般會話一致（以測試專案驗證）。
- AC-159-08：`ommd://bogus` 與未知子路徑 → 明確錯誤、不啟動會話、非零退出。
- AC-159-09：Linux 無 `$TERMINAL` 且無 `x-terminal-emulator` 時依常見模擬器列表嘗試；全數失敗 → 非零退出＋錯誤訊息（含 xdg-utils 提示）。
- AC-159-10（headless）：無 `$XDG_CURRENT_DESKTOP`／`$DISPLAY`／`$WAYLAND_DISPLAY`（或無 `xdg-open`）環境啟動互動會話並送出訊息 → 不產生 `.desktop`、stderr 有一行說明（含「headless 環境，deep link 未註冊」字樣）、會話正常、退出正常。
- AC-159-11（seen-clones 寫入）：於 GitHub clone 內啟動互動會話並送出訊息 → `seen-clones.json` 出現該 `owner/name → [{path, last_used}]` 記錄；於非 GitHub remote／無 origin 的 git 工作樹啟動 → 登錄檔不變、無錯誤；整檔刪除 `seen-clones.json` 後會話正常、`repo=` 落回家目錄。
- AC-159-12（seen-clones 解析）：同一 slug 兩個 clone（不同路徑，含一個 git worktree）→ 各自成列；`repo=` 解析取 last_used 最新且目錄仍存在者；最新 entry 的目錄已不存在時退回次新且存在者；皆不存在 → 家目錄。

# 開放問題（2026-12-05 PM 裁決，handoff/SA-159-pm-ruling.md，全數結案）

- OQ-1（紅線）→ **結案：一期使用 `ommd://`，不註冊 `claude-cli://`**（scheme 為全域命名空間，註冊即劫持；ommd 對齊功能與語意、非 scheme 字面）。文件／REQ／handler 註解須明示 ommd 不讀寫 `claude-cli://`。
- OQ-2（紅線）→ **結案：新增本機 seen-clones 登錄**（FR-159-18～20）：路徑 `$XDG_STATE_HOME/oh-my-moda/seen-clones.json`；僅本機、不上傳、可整檔刪除；不與 CC 共用；僅本檔案新增，不觸碰 CC 任何狀態。
- OQ-3 → **結案**：觸發點＝「互動會話首個 user message 送出事件」，掛在 ommd 既有訊息送出路徑，不另開計時器；agent view 觸發點隨 REQ-084 落地接線，未落地前不註冊。
- OQ-4（紅線）→ **結案：無桌面環境註冊為 no-op＋單行 stderr 說明，不報錯、不產生 `.desktop`**（FR-159-08b；AC-159-10）。
- OQ-5 → **結案**：handler `Exec=` 以 `std::env::current_exe()` 解析當前執行檔絕對路徑（FR-159-11），不假設 PATH；文件註明非 PATH 目錄安裝亦可運作。
- OQ-6（紅線）→ **結案：一期裁切 macOS／Windows，僅 Linux**；macOS `.app`／AppleScript／Windows HKCU → 二期另案裁決；`disableDeepLinkRegistration` 與 handler 執行檔解析（FR-159-11）保留跨平台結構。
- OQ-7 → **結案**：deep link 為 OS 層 scheme handler，與 REQ-124（終端內連結選擇／複製）及 REQ-139 無語意重疊；實作發現重疊時回報 PM，不預裁。
- OQ-8 → **結案**（隨 OQ-6）：Windows 一期不做；二期隨平台裁決。

# 依賴

- REQ-011（settings 解析；`disableDeepLinkRegistration`）、REQ-153（權限／trust 提示一致性）、REQ-084（agent view 觸發點，二期銜接）、REQ-154（警示行渲染）、REQ-031（若需記錄註冊事件到 telemetry——預設不需要）

# 里程碑

**M3**（實驗性／對齊 Claude Code 表面）。PM 裁決（2026-12-05，SA-159）：條件式核准立項，backlog SA-159（Pending、Medium、Work Stream=lead）。一期範圍＝Linux：`ommd://` handler 註冊＋`.desktop`＋會話開啟行為＋警示行＋`disableDeepLinkRegistration`＋headless no-op 註冊＋seen-clones 登錄；macOS／Windows 為二期，另案裁決。一期驗收以 Linux 為準，macOS／Windows 驗收項不列入一期 DoD。派工前置：本修訂（scheme／平台範圍／headless／seen-clones）合入後方可派工。

## CC 2.1.358 實測（sa 2027-01-01；`docs/architecture/SA-159-cc/`）

OS 呼叫 `claude --handle-uri <uri>`（多餘參數拒絕），CC 開終端執行 `claude --deep-link-origin --deep-link-cwd-b64=… --prefill-b64=…`。以假終端程式攔截參數，再於 TUI 量預填。

URI 解析：

| 輸入 | 結果 |
|---|---|
| `+` | 視為空白（`%2B` 為 `+`） |
| 未知參數 | 忽略 |
| 重複 `q`、`cwd` | 取第一個 |
| `cwd` 不存在、是檔案 | 仍開啟，終端工作目錄退回 `/` |
| `cwd` 相對路徑 | `Deep link error`，結束碼 1 |
| `q` 5,001 字元 | **拒絕**（`exceeds 5000 characters`），不截斷（與 FR-159-02 不同） |
| 控制字元 | 拒絕（`disallowed control characters`） |
| 零寬字元 U+200B | 移除 |

預填與警示：

| 項目 | 結果 |
|---|---|
| 警示行 | 輸入框**下方**：`⚠ Prompt from an external link · review before pressing Enter`；超過 1,000 字元：`(1,503 chars) · scroll to review it all before pressing Enter` |
| 部分編輯 | 警示行保留；送出後消失 |
| `/clear` | 按 `Enter` **直接執行**斜線命令 |
| `!touch X` | 不進 bash 模式，當一般文字送模型，命令未執行 |
| `@secret.txt`（句中或句尾） | 一次 `Enter` 即展開，檔案內容送模型 |
| 多行 `q` | 原樣多行 |

`disableDeepLinkRegistration`：

| 情境 | 結果 |
|---|---|
| 已註冊後設 `"disable"` | `.desktop` **不移除** |
| `"disable"` | 不註冊 |
| 布林 `true` | 不註冊，畫面沒有警告 |
| 字串 `"off"` | 照樣註冊，啟動顯示 `Invalid value. Expected one of: "disable"` |

**PM 裁決（2027-01-01）：** 超限拒絕照 CC（FR-159-02 已改）。`/`、`@` 預填的行為照 CC（照常執行、展開，不自動送出；權限與 deny 規則照常，FR-159-14）。**採 lead 定案：** 預填以 `/` 開頭或含 `@` 時，警示行另寫明會執行的命令或會附上的檔案。此為安全理由的偏離（CC 只有通用警示）：外部連結的內容可能讓使用者未察覺就執行命令或送出檔案。`!` 開頭不進 bash 模式。NFR-159-05「`q` 永不執行」指不自動送出、不經 shell；使用者按 `Enter` 執行斜線命令不在此限。

