# REQ-339：提交與 PR 歸屬、檢查點與 Bash 變更紀錄設定鍵

**狀態：** 草案（SA 2026-12-25，cc-changelog 巡檢 UPTODATE v2.1.358 後的總表缺口檢查）。**任務：** 待 PM 分派。
**相關：** REQ-074（checkpointing 與 `/rewind`）、REQ-051（安全模式，已保留 `attribution` 鍵）、REQ-011（設定層級與驗證）、REQ-010（hooks，PostToolUse Bash）、REQ-073（沙箱，Bash 寫入）、REQ-338（顯示偏好）。

# 功能描述
Claude Code 讓使用者控制三件事：（1）提交與 PR 文字中的歸屬內容（`attribution`，取代舊鍵 `includeCoAuthoredBy`）；（2）檢查點的開關（`fileCheckpointingEnabled`，與環境變數 `CLAUDE_CODE_DISABLE_FILE_CHECKPOINTING` 配合）；（3）Bash 執行後是否記錄 Git 倉庫的變更檔案（`bashEditDiffEnabled`）。另有 `prUrlTemplate` 改寫 PR 連結的主機。ommd 目前對這些鍵沒有任何讀取（原始碼無命中）。

# 歸屬
- REQ-074 寫了 `/rewind` 的行為，但沒有寫 `fileCheckpointingEnabled` 開關。本 REQ 只補開關與 Bash 變更紀錄，不改 REQ-074 的條文。
- `attribution`：REQ-051 在安全模式下保留此鍵，但沒有規定它在提交與 PR 中的作用。
- `includeCoAuthoredBy`：CC 2.0.62 起已棄用，仍讀取。

# 實測
〔未實測〕本輪只做文件比對。CC 行為以官方 settings-reference 為準（2026-12-25 擷取，`ommd-sandbox/sa-tmp/sa-396/doc/settings-reference.md`，對應 `## Git and attribution` 與 `### \`fileCheckpointingEnabled\`` 等段落）。

# 功能需求
- **FR-339-01（attribution 物件）：** `attribution` 為物件，子鍵 `commit`（字串）、`pr`（字串）、`sessionUrl`（布林）；或整體為 `false`（關閉三者）。`false` 需 CC v2.1.281+，ommd 以該版本為準。
  - `commit` 預設為 `Co-Authored-By: <模型名> <noreply@anthropic.com>`；設為空字串則不加。
  - `pr` 預設為 `🤖 Generated with [Claude Code](https://claude.com/claude-code)`；設為空字串則不加。
  - ommd 只對 ommd 自己產生的提交與 PR 套用本鍵（見 OQ-1）。
- **FR-339-02（優先序）：** 設定 `attribution.commit` 或 `attribution.pr` 後，`includeCoAuthoredBy` 被忽略；未設定的那一項仍用預設文字。
- **FR-339-03（棄用鍵）：** `includeCoAuthoredBy: false` 在未設 `attribution` 的檔案中仍生效，同時移除 commit trailer 與 PR 歸屬文字。`true` 等同未設定。
- **FR-339-04（使用者指示優先）：** 在 `attribution` 中設定的文字低於使用者自己的 CLAUDE.md 或 memory 規則，除非該行來自 managed 設定（照 CC 文件所述告知模型）。
- **FR-339-05（sessionUrl）：** `attribution.sessionUrl: false` 時，不加 claude.ai 會話連結。ommd 無 cloud 或 Remote Control 會話，預設不適用（見不在範圍）。
- **FR-339-06（fileCheckpointingEnabled）：** 布林，預設 `true`。`false` 時，互動式終端會話不建立檢查點，`/rewind` 無法還原檔案（與 REQ-074 的行為一致）。`CLAUDE_CODE_DISABLE_FILE_CHECKPOINTING` 可於單一會話關閉；兩者任一關閉即關閉，另一方不能重新開啟。
  - 寫入位置：`/config` 的「Rewind code (checkpoints)」切換會寫入使用者設定。ommd 的 `/config` 實作後，此項才適用（見 OQ-2）。
- **FR-339-07（bashEditDiffEnabled）：** 布林，預設未設定。未設定時，自動模式與 `bypassPermissions` 下，Claude 經 Bash 編輯檔案時仍記錄變更（CC 行為）。
  - 只有使用者層、`--settings` 或 managed 的 `true` 有效；專案的 `.claude/settings.json` 與 `settings.local.json` 中的 `true` 無效。專案中的 `false` 仍會關閉，除非更高優先的檔案設為 `true`。
  - 環境變數 `CLAUDE_CODE_BASH_EDIT_DIFF` 優先於本鍵（單一會話）。
  - 記錄的變更清單會傳給 PostToolUse Bash hook（REQ-010）。清單可能包含非本命令所改的檔案（其他程式或同時間的 Bash 呼叫）。
- **FR-339-08（prUrlTemplate）：** 字串，URL 範本，可用 `{host}`、`{owner}`、`{repo}`、`{number}`、`{url}`。只套用於 ommd 自己渲染的 PR 連結（footer 徽章與工具結果摘要）；Claude 文字中寫的 `#123` 不改。不符合 `/pull/<number>` 形狀的 URL 不改。GitLab merge request 連結維持 GitLab URL。

# 非功能需求
- NFR-339-01（SA 建議值，待 PM 確認）：`bashEditDiffEnabled` 記錄變更的額外時間不得超過該 Bash 命令原本耗時的 5%（量測方法比照 REQ-073 NFR-073-01）。

# 驗收條件
- AC-339-01（FR-339-01）：`attribution.commit` 設為自訂字串、`pr` 設為空字串 → ommd 建立的提交含自訂 trailer、PR 文字不含歸屬行。
- AC-339-02（FR-339-02）：同時有 `includeCoAuthoredBy: false` 與 `attribution.commit` → commit 使用 `attribution.commit`，`includeCoAuthoredBy` 不生效。
- AC-339-03（FR-339-03）：只有 `includeCoAuthoredBy: false` → 提交與 PR 皆無歸屬行。
- AC-339-04（FR-339-06）：`fileCheckpointingEnabled: false` 的互動會話 → 編輯後 `/rewind` 無法還原該檔（對照 REQ-074 AC-074-01）。
- AC-339-05（FR-339-06）：`CLAUDE_CODE_DISABLE_FILE_CHECKPOINTING=1` 與設定 `true` 同時存在 → 檢查點關閉。
- AC-339-06（FR-339-07）：專案 `.claude/settings.json` 寫 `bashEditDiffEnabled: true`、使用者層未設 → 變更紀錄不啟用。使用者層寫 `true` → 啟用。
- AC-339-07（FR-339-08）：`prUrlTemplate` 設為 `https://reviews.example.com/{owner}/{repo}/pull/{number}`，PR 連結 `https://github.com/o/r/pull/12` → 渲染為 `https://reviews.example.com/o/r/pull/12`；Claude 文字中的 `#12` 不變。

# 相依與部署
- 依 REQ-011 的設定驗證；FR-339-01、03 依賴 ommd 的提交與 PR 建立路徑（見 OQ-1）。
- FR-339-06 依賴 `/config`（OQ-2）。

# 不在範圍
- `attributionProject`、`attributionProjectPolicy`：claude.ai Project 用量報告，需 claude.ai 帳號與 Enterprise 方案。ommd 使用 moda 端點，不適用（AGENTS 產品原則：moda 平台需要的例外）。
- `attribution.sessionUrl` 的實際連結：ommd 無 cloud 或 Remote Control 會話。鍵仍需接受，見 FR-339-05。
- REQ-074 已涵蓋的 `/rewind` 行為本體。

# 開放問題
- **OQ-1（適用範圍）：** ommd 目前是否有自動建立 Git 提交或 PR 的路徑（工具或 `task_pr.py` 之外）？若無，FR-339-01 與 03 的驗收改為「鍵被接受、不報錯」，歸屬文字的實作延後。由 PM 或 Lead 判定。
- **OQ-2（`/config` 依賴）：** `fileCheckpointingEnabled` 的 `/config` 切換是否在本 REQ 實作？SA 建議：本 REQ 只實作讀取與 `CLAUDE_CODE_DISABLE_FILE_CHECKPOINTING`，`/config` 切換另列。由 PM 裁決。
- **OQ-3（`includeCoAuthoredBy` 版本）：** 是否需讀取此棄用鍵？CC 仍讀取；SA 建議讀取，以免舊設定檔行為改變。由 PM 裁決。

# 變更紀錄
- 2026-12-25：新增草案（SA，cc-changelog 巡檢 UPTODATE v2.1.358 後的總表缺口）。
