# 功能描述

為 ommd 實作 Claude Code 的 deep link（`claude-cli://` 自訂 URL scheme）：作業系統層級點擊連結 → 於新終端視窗開啟 ommd 會話、於指定工作目錄、提示詞預填（不自動送出）。用途：runbook／告警／儀表板／README 中嵌入一鍵診斷入口。

Claude Code 現況（官方文件）：使用者首次在互動會話「送出任一則訊息」時（或以 agent view 啟動 `claude agents` 於已信任資料夾），CLI 會向 OS 註冊 `claude-cli://` handler；之後任何應用點擊該 scheme 的 URL，OS 即啟動 Claude Code，開新終端視窗、切到指定目錄、把 `q` 參數內容預填進輸入框，顯示 `Prompt from an external link` 警示行，使用者按 Enter 才送出。

# 來源（官方文件逐字引用，2026-12-05 讀取）

來源：https://code.claude.com/docs/en/deep-links.md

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

- crates 內無任何 `claude-cli://`／deep link／URL scheme handler 註冊邏輯（`grep -ri 'claude-cli://\|deep.link\|disableDeepLinkRegistration' crates/ docs/` 無命中，README 總表無此列）。
- ommd 無「seen clones」登錄（`repo` slug→path 解析的前提）；ommd 無 URL scheme handler 註冊機制；無「link 開啟會話」入口。
- ommd 於 headless Linux／CI 為主要執行環境，桌面註冊（.desktop／XDG）與終端啟動路徑需獨立驗證。

# 使用者故事

作為把 ommd 用於事故應變／runbook 導覽的團隊，我希望在 wiki／告警／README 中放一個 `claude-cli://…` 連結，值班人員點一下就能在正確 repo、帶著預填的診斷 prompt 開啟 ommd 會話，而不必手抄指令與路徑。

# 功能需求 (FR)

## A. 連結格式與解析
- FR-159-01：支援 `claude-cli://open` 及選項參數 `q`／`cwd`／`repo`；未知 scheme／子路徑（非 `open`）一律拒絕並顯示錯誤，不得靜默忽略。
- FR-159-02：`q`：URL-decode 後填入輸入框（不自動送出）；長度上限 5,000 字元，超限截斷並於警示行註明；`q` 亦須接受 `%0A` 換行。
- FR-159-03：`cwd`：必須絕對路徑；拒絕網路／UNC 路徑、含 `..` 路徑、含不可見或雙向控制字元（Unicode Cf 類）路徑；拒絕時不啟動會話並回報原因。
- FR-159-04：`repo`：GitHub `owner/name` slug；解析為「曾執行過 `ommd` 的 clone／worktree 最近路徑」；查無時以家目錄開啟（CC 語意）並於歡迎標頭顯示實際路徑；分支不切換（開啟時目錄即當前狀態）。
- FR-159-05：`cwd` 與 `repo` 同時給時 `cwd` 優先（即使路徑不存在，`repo` 不生效，與 CC 一致）。
- FR-159-06：連結中不得執行任何 shell／shell 字元插值；`q` 僅作為文字預填，不構成命令注入面。

## B. 註冊（OS handler）
- FR-159-07：於使用者「互動會話首次送出任一訊息」時，及「agent view（`ommd agents` 等效）於已信任資料夾啟動時」，向 OS 註冊 `claude-cli://` handler；僅註冊不啟動不觸發（僅啟動互動會話而不發送訊息不註冊）。
- FR-159-08：註冊位置：Linux → `$XDG_DATA_HOME/applications/claude-code-url-handler.desktop`（`$XDG_DATA_HOME` 未設時 `~/.local/share/applications/`）；macOS → `~/Applications/Claude Code URL Handler.app`；Windows → `HKCU\Software\Classes\claude-cli`。僅使用者層級位置；不得寫入系統級位置。
- FR-159-09：handler 啟動終端模擬器：macOS 沿用最近互動會話的終端（支援 iTerm2／Ghostty／kitty／Alacritty／WezTerm／Terminal.app）；Linux 依 `$TERMINAL` → `x-terminal-emulator` → 常見模擬器列表順序；Windows 依 Windows Terminal → PowerShell → `cmd.exe`。
- FR-159-10：`disableDeepLinkRegistration: "disable"`（settings.json）時完全不註冊（含不覆寫既有 handler）；managed settings 可強制此值，且使用者無法以一般設定覆蓋。
- FR-159-11：註冊為覆寫式冪等操作；重複註冊不得產生殘留或損毀既有 `.desktop`／registry 條目；handler 內容（Exec 行）需如實反映目前安裝的 ommd 執行檔路徑。

## C. 會話開啟行為
- FR-159-12：點擊連結 → OS 啟動 handler → 開新終端視窗跑 ommd，工作目錄依 FR-159-03/04/05 決定，prompt 預填 FR-159-02 解碼內容。
- FR-159-13：開啟的會話底部輸入框上方常駐警示行 `Prompt from an external link`，直至使用者送出或清除；`q` 長度 >1,000 字元時附加字元數與「請向下捲動檢閱後再按 Enter」提示。
- FR-159-14：權限規則、`CLAUDE.md`、信任提示（workspace trust）與一般互動會話完全一致；deep link 不構成任何授權提升（預填 ≠ 已同意）。
- FR-159-15：歡迎標頭顯示實際開啟的路徑（供使用者確認 repo 解析結果）。

## D. 未註冊與錯誤情境
- FR-159-16：Linux 無 `xdg-open`／無桌面環境時，handler 啟動失敗須以非零退出＋可讀錯誤訊息（含 `xdg-utils` 提示）結束，不得靜默吞掉。
- FR-159-17：OS 不支援自訂 URL scheme（或被政策封鎖）時，連結於渲染端失效；ommd 不負責繞過（文件註明 GitHub 不渲染 `claude-cli://`，須以 code block 呈現）。

# 非功能需求 (NFR)

- NFR-159-01：安全：URL 內容（`cwd`/`repo`/`q`）永遠不執行、不拼接進 shell；handler 以 execvp 類直接 exec，不經 shell 解析。
- NFR-159-02：隱私：註冊僅寫使用者層級檔案；不傳送任何資料到網路；`q` 不落盤（僅記憶體傳遞）。
- NFR-159-03：可測試：解析／驗證／註冊內容產生皆為純函式，可單元測試；handler 啟動路徑以 mock OS 命令測試。
- NFR-159-04：相容：與 REQ-011（settings）、REQ-153（權限）、REQ-084（agent view）、REQ-154（渲染層警示行）對齊；不引入與現有 settings 解析衝突的新鍵（僅新增 `disableDeepLinkRegistration`）。

# 驗收條件（可測試）

- AC-159-01：`claude-cli://open?q=hello%20world` 於 handler 註冊後點擊 → 新終端視窗、工作目錄＝家目錄、輸入框預填 `hello world`、顯示 `Prompt from an external link`、未自動送出。
- AC-159-02：`cwd=/abs/path` 生效；`cwd` 含 `..`／UNC／不可見字元時拒絕並報錯；`cwd`＋`repo` 同給時採 `cwd`。
- AC-159-03：`repo=owner/name` 且此前在某 clone 執行過 ommd → 開啟該 clone（clone 與 worktree 分開記錄）；未知 slug → 開家目錄且歡迎標頭顯示實際路徑。
- AC-159-04：`q` 5,001 字元被截斷＋警示註明；5,000 正常；`%0A` 產生換行；非法 UTF-8／不合法 % 序列 → 拒絕並報錯（不啟動會話）。
- AC-159-05：互動會話送出首則訊息後 handler 檔案出現（Linux 比對 `$XDG_DATA_HOME/applications/claude-code-url-handler.desktop`）；僅啟動未送出不註冊；`disableDeepLinkRegistration="disable"` 時不註冊。
- AC-159-06：`repo` 不改變分支（開啟後 `git -C <dir> branch --show-current` 與連結前一致）。
- AC-159-07：警示行於送出或清除 prompt 後消失；權限提示／CLAUDE.md／trust 提示行為與一般會話一致（以測試專案驗證）。
- AC-159-08：`claude-cli://bogus` 與未知子路徑 → 明確錯誤、不啟動會話、非零退出。
- AC-159-09：Linux 無 `$TERMINAL` 且無 `x-terminal-emulator` 時依常見模擬器列表嘗試；全數失敗 → 非零退出＋錯誤訊息（含 xdg-utils 提示）。

# 開放問題

- OQ-1：ommd 是否註冊 `claude-cli://`（與 CC 共用 scheme，接管點擊；風險：兩邊安裝並存時後註冊者覆蓋）或另立 `ommd://`（與 CC 並存、link 寫法不同）？涉及產品路線裁決。
- OQ-2：ommd 是否有「seen clones」登錄（`repo` 解析的前提）？若無，是否新增（路徑＋slug＋時間戳，僅本機）？
- OQ-3：註冊時機「互動會話首次送出」在 ommd 對應的具體訊號點（首個 user message 送出事件？）；以及 ommd 的 agent view 觸發點。
- OQ-4：headless Linux／無 DE 環境（ommd 主要執行環境）的策略：註冊為 no-op＋文件說明，或嘗試 `.desktop` 仍生成？
- OQ-5：handler 執行檔名：ommd 安裝後 binary 名為 `ommd`（`~/.cargo/bin/ommd`）；`.desktop` 的 Exec 行寫法與 PATH 假設。
- OQ-6：5,000 字元上限與 macOS `.app` 打包範圍（ommd 為 cargo 安裝，無 .app bundle，macOS 註冊僅能用 inline .desktop 等效或 AppleScript 方案？）——macOS 路徑可能需裁切或延期。
- OQ-7：與 REQ-124（link 選擇／複製？若已有類似需求）及 REQ-139 等的邊界確認。
- OQ-8：Windows 支援範圍（ommd 主要在 Linux 開發驗證；Windows handler 是否本期範圍）。

# 依賴

- REQ-011（settings 解析；`disableDeepLinkRegistration`）、REQ-153（權限／trust 提示一致性）、REQ-084（agent view 觸發點）、REQ-154（警示行渲染）、REQ-031（若需記錄註冊事件到 telemetry——預設不需要）

# 里程碑

**M3**（實驗性／對齊 Claude Code CLI 表面）。前置：PM 裁決 OQ-1（scheme）與 OQ-2（seen-clones 登錄）、OQ-4/6（平台範圍）；未裁決前不得實作。
