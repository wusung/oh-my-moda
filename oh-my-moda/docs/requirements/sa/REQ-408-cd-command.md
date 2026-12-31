# REQ-408：`/cd` 與 `Cd(<path>)` 權限規則（SA-421）

SA 2026-12-31。依據：https://code.claude.com/docs/en/permissions#cd 、`#move-the-session-to-another-directory`、commands。實測 CC 2.1.358（TUI 與 `-p`，隔離 HOME、loopback stub）：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-421/out/cc.txt`、`cc2.txt`。

## 現況
ommd 沒有 `/cd`（列在 `crates/oh-my-moda-agent/src/slash_commands/registry/unsupported.rs`）。REQ-117 FR-117-04 寫「併入日後的 `/cd` 需求」，由本 REQ 承接。

## 功能需求
- FR-408-01：`/cd <path>` 把會話主要工作目錄移到 `<path>`，保留對話。支援相對路徑與 `~`。
- FR-408-02：訊息：成功 `Moved to <絕對路徑>`；無引數 `Usage: /cd <path>`；不存在 `Couldn't find a directory at <絕對路徑>.`；是檔案 `<路徑> isn't a directory. Did you mean <上層>?`；已在該處 `Already in <路徑>.`；拒絕信任 `Staying in <原目錄>`。
- FR-408-03（信任）：目標尚未信任時詢問（`Moving to a new directory`），列出該目錄設定會啟用的 allow 規則等（內容照 REQ-117、REQ-293）；預設選項 `No, stay put`，`Esc` 同拒絕；接受後記住信任。拒絕時目錄與設定不變。
- FR-408-04（移動後）：模型收到工作目錄已改變的通知（新舊路徑）；載入新目錄的指示檔（舊指示仍在對話歷史）；之後的 `Bash`、`!`、相對路徑工具以新目錄執行；套用新目錄的 settings、hooks、MCP、技能〔後四項文，未實測〕；觸發 `CwdChanged` 是否適用 `/cd` 見 OQ-408-2。
- FR-408-05：`-p`／SDK 印 `/cd isn't available in this environment.`，結束碼 0。
- FR-408-06（規則）：`Cd` 不是模型工具，只管使用者的 `/cd`。
  - 裸 `Cd` deny：停用，訊息 `Can't move to <路徑> — /cd is turned off by the Cd rule in <來源>. Update the rule in /permissions to move between directories again.`
  - `Cd(<樣式>)` deny：`Can't move to <路徑> — it's excluded by the Cd(<樣式>) rule in <來源>. Pick a directory outside that rule, or update it in /permissions.`；目標的每一種寫法（含各層符號連結）都檢查。deny 勝過 allow。
  - 有任何 `Cd` allow 規則即為允許清單：不符者 `Can't move to <路徑> — /cd is limited to directories matching <樣式>. Pick a matching directory, or add a Cd rule in /permissions.`；符合但未信任仍要詢問。
- FR-408-07（樣式）：`//`、`~/`、`/` 錨點同 `Read`／`Edit` 規則（單一 `/` 相對於設定來源，不是檔案系統根）；比對整個目錄路徑（非 gitignore 式）；`*` 一段、`**` 多段；結尾 `/**` 也匹配該根目錄。

## 驗收條件
- AC-408-01：`/cd` 到已信任目錄 → `Moved to`，下一個請求含新目錄的指示檔與目錄變更通知，`Bash` `pwd` 為新目錄。對照：不下 `/cd` → 皆為原目錄。
- AC-408-02：FR-408-02 的每種錯誤訊息各一例，目錄不變。
- AC-408-03：未信任目錄：`Esc` 或選 `No` → 不移動、不寫信任；選 `Yes` → 移動且寫信任。
- AC-408-04：裸 `Cd` deny、`Cd(//…)` deny（含經符號連結指向該目錄）→ 拒絕；拿掉規則 → 移動。
- AC-408-05：allow 清單外拒絕、清單內移動、`Cd(//x/**)` 允許 `x` 本身；同一目錄同時 deny 與 allow → 拒絕。
- AC-408-06：`ommd -p "/cd /tmp"` → FR-408-05 訊息，沒有模型請求〔請求次數 CC 未核對〕。

## 相依與範圍
- 相依：REQ-293（信任）、REQ-117（列名）。SA-432（`Bash` 保留 `cd`）是另一件事：`Bash` 內的 `cd` 不改會話主要目錄。
- 範圍外：路徑建議與 `Tab` 補全（可列後續）、`--resume` 依新目錄找會話（併 session 需求）。

## 待決事項
- OQ-408-1：`--resume` 能否從新目錄找到移動過的會話是否同批。預設：同批（文件有寫）。
- OQ-408-2：`/cd` 是否觸發 `CwdChanged` hook（FR-309-30 寫的是 shell 命令改變目錄）。CC 未實測；預設：不觸發。

**PM 裁決（2026-12-31）：** OQ-408-1、2 照預設。FR-408-06 補充：allow 清單必須以解析符號連結後的真實路徑比對，清單內的連結指向清單外時拒絕（安全；CC 未實測）。

**PM 裁決（2027-01-01）：** (1) 核准以重新啟動並接回同一會話切換；會話內「不再詢問」、`/goal`、網路同意遺失，寫入使用說明（與 CC 的差異，屬實作限制）。(2) 共享專案層的 `Cd` allow 規則不採計（安全），拒絕訊息寫明原因。

## 規模與優先
M；Low。
