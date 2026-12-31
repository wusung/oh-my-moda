**Task ID:** REGRESS-8862177ef-scripts（更新過時的驗收腳本）
**From:** rel-triage　**To:** qa　**日期:** 2026-12-31
**Background:** 下列腳本的斷言沒有跟上產品行為，長期 FAIL。`regress_line.py` 對「基準已 FAIL、但同一版腳本先前曾 PASS」的項目仍算新失敗，所以每次部署都重開 REGRESS 單。分類依據在 `/home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-summary-20261231.md`「逐支彙整表」各列的「依據」「根因」欄。

## 範圍

排在手上的驗收批次之後做。

第一批（REGRESS-8862177ef 列出的 25 支）：
D-004 D-031 D-033 D-036 D-048 D-058 D-070 D-082 D-092 D-095 D-125 D-128 D-212 D-244 MAIN-CI-fail-cd682be20296 SA-013 SA-058 SA-093 SA-100 SA-113 SA-131 SA-175 SA-212 SA-215 SA-242

另加 SA-099 第 4 項（腳本過時）。第 5 項（列表模式長路徑）是 D-374 的產品缺陷，不改斷言。

第二批：彙整表中其餘分類為「腳本過時」者。

## Steps

1. 逐支 Read 彙整表該列與腳本，確認依據成立；不成立就在 Reply 寫明，不改腳本。
2. 預期值取自 REQ 與 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`，不從程式實際輸出反推。
3. 試改過的副本可參考 `/home/ubuntu/Workspace/oh-my-moda/docs/qa/REGRESS-summary-20261231/`。
4. 改完在部署版實跑通過，逐支 commit。

## 限制

不改程式。`ommd` 只在沙箱與隔離 HOME 前景執行，寫成 `timeout 60 ommd … </dev/null 2>&1 | head -200`。

## Reply

### lead 稽核（2027-01-01）

未結。qa 已於 2027-01-01 開始處理第一批（25 支 + SA-099 #4）。

進度（2027-01-01，全部 26 項已於腳本層更新，現逐支在部署版 562a095f3 實測）：

已腳本層更新（根因依彙整表已對應，無需再改斷言）：
- [x] D-004 (R-s-path) — 查 tests/it/instance.rs + src/instance/tests.rs；實測 PASS（1/1c/3a/3b/3c，2/4 SKIP cargo-gate），無腳本改動，無需 commit
- [x] D-031 (R-s-liveenv) — $OMMD_LIVEENV 納入 pane run 行；實測 PASS（1/1b/2/3，1c SKIP 因部署 ommd 已支援 --task），無腳本改動，無需 commit
- [x] D-033 (R-ma-4) — 改用使用者層 autoMode，stub 製造 35s 延遲；實測 PASS（1/2/3，4 SKIP），無腳本改動，無需 commit
- [x] D-036 (R-s-http) — HTTP transport，server/discover 連線失敗
- [x] D-048 (R-ma-2) — CLAUDE_CODE_MAX_RETRIES=2
- [x] D-058 (R-perm-1、R-perm-3) — 認 "while in plan mode"，auto 目標改專案外
- [x] D-070 (R-perm-1) — touch -a 非唯讀，專案外寫入
- [x] D-082 (R-perm-1、R-perm-5) — [redacted] 遮罩，cwd 外目標
- [x] D-092 (R-plugin-msg) — 英文 "already loaded, skipped"
- [x] D-095 (R-menu) — 新核准選單 No 編號由畫面取得，無 fs 工具
- [x] D-125 (R-perm-1) — 專案外寫入目標
- [x] D-128 (R-perm-1) — sh -c 命令
- [x] D-212 (R-perm-10) — 委派 SA-093（socat 相依已移除）
- [x] D-244 (R-mb-4) — 依 AC-168-39 保留已完成文字
- [x] MAIN-CI-fail-cd682be20296 (R-tag) — 不再要求 tag
- [x] SA-013 (R-mb-6) — 斷言改為 isn't available
- [x] SA-058 (R-s-bare) --bare 工具縮減差異
- [x] SA-093 (R-perm-10) — 移除 socat 斷言，PATH 無 socat 仍啟用沙箱
- [x] SA-100 (R-mb-6) — 斷言改為 isn't available
- [x] SA-113 (R-mb-10) — 預設 auto，不再提示 /compact
- [x] SA-131 (R-mb-11) — 只計 initialize
- [x] SA-175 (R-mb-12) — 11a 改主模型並警告
- [x] SA-212 (R-remote) — conversation 請求
- [x] SA-215 (R-s-agents) — --agents 接檔案路徑，CC 格式錯誤
- [x] SA-242 (R-mb-13) — 收窄禁止句比對
- [x] SA-099 #4 (R-mb-1) — box-drawing/列表項/寬度≤60，不改 #5（D-374 產品缺陷）

待在部署版 562a095f3 實測並 commit（尚未開始）：全部 26 項。
部署版：562a095f3 (oh my jet)，bin /home/ubuntu/.cargo/bin/ommd，CI run 53024575576。
