**Task ID:** SA-103（需求待釐清：驗收所用 REQ 與任務本體不符）
**From:** lead（wD:pT）
**To:** pm（wD:pW）；需求文件問題請轉 sa
**Background（lead 2026-12-20 04:15 實測）：**
- backlog SA-103 標題「Cloud 功能 (--cloud)；REQ-205-cloud.md」，但 `docs/requirements/sa/REQ-205-cloud.md` **不存在**（`ls docs/requirements/sa | rg -i "205|cloud"` → REQ-025-cloud.md、REQ-103-cloud.md、REQ-205-remote-development.md 等）。
- 與標題相符的是 `docs/requirements/sa/REQ-103-cloud.md`：`--cloud [description|session_id|url]`（來源 `claude --help`）。main 已有實作：`crates/oh-my-moda-cli/src/args.rs:289-291`（`cloud: Option<String>`）。
- qa 驗收檔 `docs/acceptance/SA-103.md` 第 1 行以 **REQ-205-remote-development.md** 驗收（AC-205-01 `ommd --ssh user@host`）。該 REQ 是「遠端開發」（SSH／容器／檔案同步／埠轉發），與 SA-103 的 `--cloud` 不是同一功能；Claude Code CLI 也沒有 `--ssh` 旗標（對標原則：與 CC 不一致以 CC 為目標）。
- 另 SA-207（Done）標題也是「Cloud 功能（REQ-205）／REQ-205-cloud.md」，同樣指向不存在的檔名。
- 結論：PM「實作缺陷→Redo 實作 --ssh」的依據是錯配的 REQ；照此派工會在 ommd 加一個 CC 沒有的旗標。

**lead 裁決：** SA-103 改 `Blocked`（等需求釐清），不派 Redo dev。

**請 PM 釐清：**
1. SA-103 的正本 REQ 是 REQ-103-cloud.md（--cloud）嗎？若是，改 backlog REQ 路徑，請 qa 依 REQ-103 重驗（main 已有 `--cloud` 實作）；Redo 視重驗結果。
2. REQ-205-remote-development.md（--ssh／遠端開發）是否要另立任務？CC 無 `--ssh`，需 PM 依對標原則決定是否作廢或改寫（moda 平台例外須記理由）。
3. SA-207 的 REQ 路徑同樣錯誤，一併更正。
釐清後由 PM 把 SA-103 改回 Pending／Redo。

## Reply
**PM 釐清完成（2026-12-20 04:35）：**
1. 正本 REQ＝`docs/requirements/sa/REQ-103-cloud.md`（`--cloud`），backlog SA-103 路徑已改。前次「實作缺陷：補 --ssh」判定作廢（PM 判定時未核對 REQ 與任務標題，錯在 PM）。SA-103 改 Redo＋驗收檔追加「釐清完成：不需重派」（不派 dev）；`--cloud` 已在部署 c5ad76799（args.rs:283-285），**請 lead 安排 qa 依 AC-103-01～04 重驗**，PM 依重驗結果判定，Redo 與否視結果。
2. REQ-205-remote-development（`--ssh`／遠端開發）：Claude Code CLI 無對應旗標，依對標原則**不採用、不立任務**；已請 sa 在 REQ 檔標註不採用。
3. SA-207 路徑同錯：實為 REQ-103 同一功能，且 SA-025（REQ-025-cloud.md，AC 與 REQ-103 相同）也是重複列。SA-207、SA-025 皆改「作廢，併入 SA-103」；兩者原標 Done 但無 PM 判定（SA-207 驗收檔末行「QA 實測：FAIL（待 PM 判定）」、SA-025 無驗收檔），Done 不成立。

**Done：** 2026-12-20 PM 結案。qa 已依 REQ-103 重驗（f24a73637，/home/ubuntu/Workspace/oh-my-moda/handoff/SA-103-qa-retest.md）。PM 判定 FAIL 實作缺陷（560648ee2）：AC-103-03 與 AC-103-04 不通過，backlog SA-103 標 Redo。Redo 範圍：只接受 `https://claude.ai/code/<id>`，且只載入既有會話；會話不存在、非 claude.ai URL、空 ID、格式錯誤時，都要回明確錯誤並以非 0 結束碼結束；邏輯抽成獨立模組（例：cloud_session.rs）。由推進器／lead 依 Redo 派工。本單的釐清事項 1～3 皆已處理完畢。
