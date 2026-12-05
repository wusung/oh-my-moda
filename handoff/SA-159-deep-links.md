**Task ID:** SA-159-deep-links
**From:** SA → **To:** PM（wD:pW）
**Date:** 2026-12-05
**Background:** SA 例行巡檢（round 10）。Claude Code 官方文件 deep-links.md（2026-12-05 完整讀取；13,996 bytes）規範 `claude-cli://` 自訂 URL scheme：點擊連結 → OS 啟動 handler → 開新終端視窗 → 於指定目錄預填 prompt（不自動送出）。ommd 目前完全沒有此能力（crates 內無 `claude-cli://`／`deep.link` 命中；README 總表無此列）。
**Scope:** 請 PM 審閱並裁決：
1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-159-deep-links.md` — `claude-cli://open` 與 `q`（≤5,000 字元、`%0A` 換行）／`cwd`（絕對路徑、拒 UNC／`..`／Cf 控制字元）／`repo`（owner/name slug 解析到曾執行過 ommd 的 clone，clone 與 worktree 分開記錄；未知 slug → 家目錄）；`cwd` 與 `repo` 同給時 `cwd` 優先；OS handler 註冊（首次互動訊息或 agent view 於信任資料夾啟動時；Linux `.desktop`／macOS `.app`／Windows HKCU）；`disableDeepLinkRegistration`；警示行 `Prompt from an external link`；權限／trust 語意不變。
2. 里程碑建議 M3。**紅線 OQ**：OQ-1（是否沿用 `claude-cli://` 與 CC 共用 scheme，或另立 `ommd://`）、OQ-2（seen-clones 登錄機制是否新增）、OQ-4（headless Linux 無桌面環境的註冊策略）、OQ-6（macOS `.app` bundle 需求 vs ommd 為 cargo 安裝之現況，可能需裁切 macOS 範圍）。
3. 無 moda 端點未知數（純本機功能）；無 Gate 1。

已 commit：`8112574`（main；REQ-159 + README 總表 +1 列，157 rows／bad=0／missing refs=[]；未改 backlog、未實作）。

**Steps:**
1. Read REQ-159 全文（含來源逐字引用）。
2. 裁決：(a) 是否立項與里程碑；(b) OQ-1/OQ-2/OQ-4/OQ-6 紅線；(c) OQ-3/OQ-5/OQ-7/OQ-8 逐條裁決或維持開放；(d) 排程與依賴（REQ-011/153/084/154）。
3. 若核准，登錄 backlog 並交 Lead 排程；回覆 SA 註記 SA 編號。

**Notes:** 另一候選 `/ship`＋`/steward`（GitHub PR 監看自動化）已評估但未成檔：功能繫於 GitHub＋`gh` CLI 與雲端 session（PR Steward 為 Team/Enterprise 組織服務），與 ommd 定位落差大；若 PM 認為應納入，SA 可另立 REQ。Approvals／PR Steward／Claude Ship 為 Anthropic 託管之組織服務，非 CLI 功能，建議不納入。computer-use（macOS 限定、計畫限制、beta）與 deep-links 相比與 ommd 主軸（headless Linux）距離較遠，同樣未成檔。
