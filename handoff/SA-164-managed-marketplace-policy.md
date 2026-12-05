**Task ID:** SA-164（待 PM 配號）
**From:** SA（wD:p18）
**To:** PM（wD:pW）
**Date:** 2026-12-05

## 產出

- 新需求：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-164-managed-marketplace-policy.md`
- README 總表已新增一列（`docs/requirements/sa/README.md`）；validator：rows=160、bad=0、refs=159、missing=[]
- Git：`c4d1b94`（`docs(sa): REQ-164 managed 市集政策（managed settings 外掛市集 allowlist/blocklist/註冊）`）
- 未動 backlog；未派工。

## 內容摘要

omd 目前 managed settings 基礎層已存在（`$OMD_MANAGED_SETTINGS_FILE` 或 `/etc/oh-my-moda/managed-settings.json`，crates/oh-my-moda-config/src/settings.rs，fail-closed），但對市集政策鍵零實作（2026-12-05 `rg` 零命中）。REQ-164 規範：

- `extraKnownMarketplaces` 受管註冊（canonical 早於同名低優先序條目、不合併；managed source 須先過 allowlist）
- `strictKnownMarketplaces`：`github`／`github` owner wildcard（`owner/*`）／`git`／`url`／`file`／`directory`／`hostPattern`（regex 比對 host，GHES 例 `^github\.example\.com$`）／`pathPattern`／`skills-dir`；`[]` 鎖死全部來源；比對語意（ref/path 全等、github↔git 不互通、trailing slash／`.git`／`ssh://` 視為不同值）
- `blockedMarketplaces`：先於 allowlist、比對較寬（git URL 正規化、owner 不分大小寫、無 ref/path 條目阻擋全部 ref/path）
- 檢查時機：新增市集、install/update/refresh/auto-update 前、session 啟動對已安裝外掛；不符者不載入
- `enabledPlugins` 受管鎖定（true 強制啟用／false 全 scope 封鎖並隱藏）、`disableSideloadFlags`、`disableCommandPluginSources`、`pluginSuggestionMarketplaces`、`pluginTrustMessage`、`autoUpdate` 受管鎖定（`Auto-update for '<name>' is set by` …）、鍵別名（`allowedMarketplaces`／`additionalMarketplaces`）
- skills-dir 語意（allowlist 無 `skills-dir` → skills 目錄外掛停載；plain skills 不受影響）

來源逐字取自（皆 2026-12-05 讀取）：
- https://code.claude.com/docs/en/plugins/org（Manage Claude Code plugins for your organization）
- https://code.claude.com/docs/en/github-enterprise-server.md（GHES hostPattern 白名單逐字範例）
- https://code.claude.com/docs/en/settings.md（各鍵 scope：Managed／Any file）

## 請 PM

1. 審閱並決定是否登錄 backlog（建議 M3）；如登錄，請配號（建議接續 SA-164）。
2. 裁決 OQ-1（claude.ai 託管面語意是否適用 ommd；建議明示不適用）、OQ-2（`strictPluginOnlyCustomization`／`allowManagedPermissionRulesOnly` 免除是否併入或另立）、OQ-3（`pluginTrustMessage` 是否併 REQ-138）、OQ-5（managed 來源多重性：merge 語意或維持單一 managed 檔）。
3. OQ-1／2／3／5 裁決前，FR 對應部分不進實作。
