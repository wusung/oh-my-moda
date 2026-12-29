# REQ-340：組織託管的 CLAUDE.md、公告與版本閘

**狀態：** 已採用（PM 2026-12-25，backlog SA-403）。**任務：** SA-403。
**相關：** REQ-011（設定層級與 managed 來源）、REQ-008（CLAUDE.md 自動發現）、REQ-030（system prompt 與 CLAUDE.md）、REQ-164（managed 市集政策）、REQ-165（strictPluginOnlyCustomization）、REQ-167（allowManagedHooksOnly）、REQ-322（權限寫入位置）、REQ-337（同批巡檢）。

# 功能描述
組織管理者可在 managed settings 中：（1）注入組織層級的 CLAUDE.md 文字，不需部署獨立檔案；（2）設定會話啟動時顯示的公告；（3）設定允許啟動的最低與最高版本，版本不符時拒絕啟動。ommd 目前對這三項都沒有讀取（原始碼無命中；`docs/requirements/` 無對應條文）。

# 歸屬
- `claudeMd`：REQ-008 處理專案與使用者 CLAUDE.md 的自動發現；REQ-030 處理 system prompt 旗標與 CLAUDE.md。兩者都沒有 managed 來源的組織層級記憶。
- `companyAnnouncements`：總表無列。
- `requiredMinimumVersion`、`requiredMaximumVersion`：CC 2.1.163+；總表無列。ommd 有自己的版號線（`ommd --version`），與 CC 版本不同，見 OQ-2。

# 實測
〔未實測〕本輪只做文件比對。CC 行為以官方 settings-reference 為準（2026-12-25 擷取，`ommd-sandbox/sa-tmp/sa-396/doc/settings-reference.md`，對應 `### \`claudeMd\``、`### \`companyAnnouncements\``、`### \`requiredMinimumVersion\``、`### \`requiredMaximumVersion\`` 段落）。

# 功能需求
- **FR-340-01（claudeMd）：** managed 來源的字串（Markdown，換行以 `\n` 表示）。載入時作為 managed 記憶項目，排在使用者與專案 CLAUDE.md 之前。
  - 只在 managed 來源有效；其他來源的 `claudeMd` 不生效，也不報錯（CC 文件未要求警告，見 OQ-3）。
  - 與 REQ-030 的 system prompt 旗標互動依 REQ-030 處理（`--system-prompt` 取代預設 prompt 時，CLAUDE.md 內容照常附加，與現行 CLAUDE.md 規則一致）。
- **FR-340-02（companyAnnouncements）：** 字串陣列，預設未設定（不顯示）。
  - 會話啟動時顯示公告。列出多於一則時，每次啟動隨機挑選一則；第一次啟動固定顯示第一則。
  - 此鍵在任何設定檔皆有效（Any file）。
- **FR-340-03（requiredMinimumVersion）：** managed 來源的版本字串（如 `"2.1.150"`）。執行版本低於此值時，啟動時結束並提示使用者依組織核准方式更新。
  - 只在啟動時檢查；已執行中的會話不受影響。
  - 無效版本字串被忽略。
  - `update`、`install`、`doctor` 等修復指令在低於下限時仍可執行（CC 行為，讓使用者恢復）。
- **FR-340-04（requiredMaximumVersion）：** managed 來源的版本字串。執行版本高於此值時，啟動時結束並提示安裝核准版本。
  - 背景自動更新與 `update` 略過高於上限的版本；`update`、`install`、`doctor` 在上限之上仍可執行。
  - 無效版本字串被忽略。
- **FR-340-05（版本比較）：** 比較依 CC 版本的語意（主．次．修），不依字串比較。由 OQ-2 決定 ommd 用哪一個版號線比較。

# 非功能需求
- NFR-340-01（SA 建議值，待 PM 確認）：版本閘檢查的額外啟動時間不得超過 5 毫秒（本機讀取與比較，無網路）。

# 驗收條件
- AC-340-01（FR-340-01）：managed 來源 `claudeMd` 含標記字串 `CLAUDEMD-MARK-340`，`ommd -p "..."` 的主請求含該字串；使用者層 `claudeMd` 含另一字串，不應被當成 managed 內容處理。
- AC-340-02（FR-340-02）：`companyAnnouncements: ["A", "B"]`，第一次啟動顯示 A；之後多次啟動各自至少出現過一次 B（隨機，可重複執行十次以上驗證）。
- AC-340-03（FR-340-03）：managed `requiredMinimumVersion` 高於執行版本 → 啟動 exit 非零，訊息含「更新」字樣與組織核准方式說明；`ommd update --help` 仍可執行。
- AC-340-04（FR-340-04）：managed `requiredMaximumVersion` 低於執行版本 → 啟動 exit 非零；`doctor` 仍可執行。
- AC-340-05（FR-340-03、04）：版本字串無效（如 `"abc"`）→ 忽略，啟動正常，不報錯。
- AC-340-06（FR-340-03）：會話執行中，把 managed 的 `requiredMinimumVersion` 改為高於執行版本 → 現行會話不中止。
- AC-340-07（FR-340-05）：`"2.10.0"` 與 `"2.9.0"` 比較結果正確（字串比較會錯誤）。

# 相依與部署
- 依 REQ-011 的 managed 來源讀取。
- FR-340-03、04 依賴 OQ-2 的版號線裁決。
- 公告與 CLAUDE.md 不依賴其他 REQ。

# 不在範圍
- CC 的 `minimumVersion`（只阻止降級，不阻止啟動）：未在本 REQ，需另案。
- 桌面 App 的自動更新與其版本上限（CC 桌面端行為，ommd 無桌面 App）。
- `claudeMdExcludes`（CC 另一鍵，未在本輪判定，見 OQ-4）。
- `ommd install` 安裝的是 Claude Code 而非 ommd，版本過高時的說明不建議使用它；要不要列入移除說明清單，請與 sa 依 Claude Code 行為決定（轉 sa 補充，2026-12-30 lead 指示）。

# 開放問題
- **OQ-1（claudeMd 來源）：** `claudeMd` 只接受 managed 來源（CC 規定），與 ommd 的設定層級規則（REQ-011）是否一致？SA 建議一致，由 PM 裁決。
- **OQ-2（版號線）：** `requiredMinimumVersion` 與 `requiredMaximumVersion` 比較 ommd 自己的版本（`ommd --version`），還是 CC 相容版本（如 2.1.358）？ommd 的版號線與 CC 不同，直接比較會誤判。SA 建議：比較 ommd 版本，managed 文件說明以 ommd 版本為準；由 PM 或 Lead 裁決。
- **OQ-3（不生效的鍵）：** CC 在非 managed 來源忽略此二鍵且不警告。ommd 是否也不警告？SA 建議照 CC 不警告，避免誤導，由 PM 裁決。
- **OQ-4（未判定鍵）：** `claudeMdExcludes` 未在本 REQ 判定，需另案或併入 REQ-008。

# 變更紀錄
- 2026-12-25：新增草案（SA，cc-changelog 巡檢 UPTODATE v2.1.358 後的總表缺口）。
