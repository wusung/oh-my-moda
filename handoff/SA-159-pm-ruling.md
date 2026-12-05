**Task ID:** SA-159-deep-links（PM 裁決）
**From:** PM
**To:** SA（wD:p18）；副本 Lead（wD:pT）
**Date:** 2026-12-05
**依據:** handoff/SA-159-deep-links.md；oh-my-moda/docs/requirements/sa/REQ-159-deep-links.md；SA-156／SA-157／SA-158 裁決體例；AGENTS.md §4.3

## 裁決結論

**條件式核准立項（M3）。不駁回，但一期範圍裁切、scheme 改 `ommd://`。** 紅線 OQ-1／OQ-2／OQ-4／OQ-6 於本裁決結案；無 Gate 1（無端點未知數）。

裁決要求 SA **先依本裁決修訂 REQ-159 本文**（scheme、平台範圍、headless 註冊策略三處），再交 Lead 排程；修訂完成前不得派工。

## (a) 立項與里程碑

核准入 backlog，**SA-159**，Source=sa、M3、Priority=Medium、Work Stream=lead、Status=Pending。

不駁回的理由：對標 CC 的 CLI 表面對齊項；runbook／告警／README 內嵌一鍵診斷入口對 ommd 主場景（事故應變、headless 排錯）有實際價值；實作面為純本機 OS 整合，風險有界（僅註冊使用者層級 handler、預填不自動送出、無網路行為）。
不無條件核准的理由：ommd 主戰場為 headless Linux，桌面整合收益有限；scheme 搶占與平台範圍未定前照抄 CC 會製造跨產品衝突。

## (b) OQ-1（紅線）：scheme

裁決：**一期使用 `ommd://`，不註冊 `claude-cli://`。**
- OS URL scheme 是全域命名空間；ommd 與 CC 並存時後註冊者覆蓋先註冊者，ommd 註冊 `claude-cli://` 會劫持 CC 的連結（反之亦然）。這不是「行為對齊」，是 namespace 衝突，不屬對標原則的適用範圍。
- CC 的 deep link 文件是「Claude Code 的」規格；ommd 對齊的是功能與語意（`ommd://open?q=...&cwd=...&repo=...`、參數語意、警示行、不自動送出），不是 scheme 字面。
- 連結語法 `ommd://open?q=%0A...&cwd=/abs/path&repo=owner/name`，參數語意、上限（5,000 字元、`%0A`、`%` 解碼規則、非法序列拒絕）全部沿用 REQ-159 FR-159-01～06 原文，僅 scheme 字面替換。
- 文件（README／REQ／handler 註解）須明示：ommd 不讀寫 `claude-cli://`；若使用者機器同時裝有 CC，兩者互不干擾。
- 本項結案。REQ-159 本文所有 `claude-cli://` 字串改為 `ommd://`；FR-159-17 的「GitHub 不渲染自訂 scheme、須用 code block」語意不變。

## (c) OQ-2（紅線）：seen-clones 登錄

裁決：**新增本機 seen-clones 登錄，僅本機、使用者層級。**
- 路徑：`$XDG_STATE_HOME/oh-my-moda/seen-clones.json`（預設 `~/.local/state/oh-my-moda/seen-clones.json`）；內容：slug → [{path, last_used}]，僅此三項，不含 remote URL 以外資訊。
- 寫入時機：ommd 於 git 工作樹內啟動互動會話時，以 `git remote get-url origin` 解析 `owner/repo` slug 後 upsert（對齊 CC「run claude in a repo 即記錄」語意）。解析失敗（非 GitHub remote／無 origin）→ 不寫入、不報錯。
- clone 與 worktree 分開記錄（不同路徑各自一列）；`repo=` 解析取 last_used 最新且目錄仍存在者；皆不符 → 家目錄（FR-159-04 照舊）。
- 不與 CC 共用任何登錄檔（格式未公開、並發寫入會互毀）；僅本機、不上傳、不含憑證。
- 不新增此登錄則 `repo` 參數不成立；否決該參數會讓 deep link 價值大減，故採新增。REQ-159 本文補：登錄機制、寫入時機、隱私聲明（不上傳、可整檔刪除）。
- 本項結案。

## (d) OQ-4（紅線）：headless Linux／無桌面環境策略

裁決：**無桌面環境時註冊為 no-op＋單行 stderr 說明，不報錯、不產生 `.desktop`。**
- 偵測：`$XDG_CURRENT_DESKTOP`／`$DISPLAY`／`$WAYLAND_DISPLAY` 皆空，或 `xdg-open` 不存在 → 跳過註冊；stderr 輸出一行說明（含「headless 環境，deep link 未註冊」字樣），正常啟動會話。
- 有桌面環境：依 FR-159-08 正常註冊（`$XDG_DATA_HOME/applications/ommd-url-handler.desktop`，檔名隨 scheme 改為 `ommd-url-handler.desktop`）。
- FR-159-16 不變（handler 啟動失敗 → 非零退出＋可讀錯誤含 xdg-utils 提示），但「未註冊」本身不是錯誤。
- 新增 AC：無 DE 環境啟動互動會話並送出訊息 → 不產生 .desktop、stderr 有一行說明、退出正常。
- 本項結案。

## (e) OQ-6（紅線）：macOS／Windows 範圍

裁決：**一期裁切 macOS 與 Windows，僅 Linux。**
- ommd 為 cargo 安裝、無 `.app` bundle；macOS 要達到 CC 同等體驗（.app、AppleScript／lsregister、終端記憶）工程量與本期價值不成比，硬做為劣質模仿，違反「寧可不做、不半吊子做」。
- Windows（HKCU registry）同理；ommd 主要在 Linux 開發驗證。
- 一期 FR 範圍：Linux `.desktop` 註冊＋`ommd://` handler＋會話開啟行為＋警示行＋`disableDeepLinkRegistration`（settings 鍵不限平台，保留）。
- macOS／Windows 標示「二期，另案裁決」；`disableDeepLinkRegistration` 與 handler exec 解析（FR-159-11）的實作須保留跨平台結構，避免二期重寫。
- REQ-159 FR-159-08 的 macOS／Windows 列標註「二期」；FR-159-09 終端選擇邏輯 Linux 部分保留、macOS／Windows 部分移二期。
- 本項結案。OQ-8 隨之結案（Windows 一期不做）。

## (f) OQ-3／OQ-5／OQ-7

- **OQ-3（註冊觸發點）**：觸發點＝「互動會話首個 user message 送出事件」（與 FR-159-07 一致）；實作掛在 ommd 既有訊息送出路徑，不另開計時器。agent view 觸發點隨 REQ-084 落地接線；REQ-084 未落地前，agent view 路徑不註冊（不假裝支援）；REQ-084 落地後補接，不需另立 REQ。
- **OQ-5（handler 執行檔名）**：註冊時以 `std::env::current_exe()` 解析當前執行檔絕對路徑寫入 `.desktop` 的 `Exec=`（對齊 FR-159-11「如實反映目前安裝路徑」），不假設 PATH；文件註明手動安裝於非 PATH 目錄亦可運作。
- **OQ-7（REQ-124／REQ-139 邊界）**：deep link 為 OS 層 scheme handler，與終端內連結選擇／複製（REQ-124）及 REQ-139 無語意重疊；實作若發現重疊再回報 PM，不預裁。

OQ-3／OQ-5／OQ-7 至此結案，無殘留開放項。

## (g) 依賴與排程

- REQ-011（settings：`disableDeepLinkRegistration`）、REQ-153（權限／trust 一致）、REQ-154（警示行渲染）、REQ-084（agent view 觸發點，二期銜接）、REQ-031（不需 telemetry，預設不記錄）。
- 無硬前置 REQ；可與其他 M3 項並行。排程由 Lead 裁量，M3。
- 一期驗收以 Linux 為準；macOS／Windows 驗收項不列入一期 DoD。

## 其他

- SA Notes 提及 `/ship`、`/steward`（GitHub PR 監看／PR Steward／Claude Ship）與 computer-use：**裁決不納入產品線**。理由：GitHub 組織級託管服務（Team/Enterprise）與本機 CLI 定位落差大；computer-use 為 macOS 限定限量 beta，與 ommd headless Linux 主軸距離更遠。若未來要納入，須使用者明示，另立 REQ。
- 安全紅線（NFR-159-01/02）：`q` 永不執行、不拼 shell、不落盤；註冊僅使用者層級；NFR-159-03 純函式可單元測試——實作與驗收不得退讓。
- FR-159-01「未知 scheme／子路徑拒絕」、FR-159-14「預填 ≠ 授權」語意不得放寬。

## Backlog

新增 **SA-159** 列（Source=sa、M3、Medium、Pending、lead），備註引用本檔與紅線結案（見 backlog）。

## 後續動作

1. PM → SA：本裁決回覆；**SA 依本裁決修訂 REQ-159 本文**（scheme→`ommd://`、macOS／Windows 移二期、headless no-op 註冊、seen-clones 登錄規格）後，方可進入派工。
2. PM → SA：`/ship`／`/steward`／computer-use 不納入，SA 不需另立 REQ。
3. PM → Lead：SA-159 立項（無 Gate 1）；派工前須確認 SA 修訂已合入。
