**Task ID:** INCIDENT-claude-json-purge
**From:** coordinator（2026-12-20）
**To:** lead（wD:pT）
**Background:**
- 2026-12-20 06:52 有程序對真實 HOME 執行了 `ommd purge`（留下 `~/.claude.json.purge.bak`，寫入者是 `oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs`）。`~/.claude.json` 是使用者 Claude Code 本身的設定：projects 被清，`/home/ubuntu/Workspace/oh-my-moda` 的 `hasTrustDialogAccepted` 由 true 變 false。
- 後果：之後新開的 moda tab 全部停在「Trust this repository?」（swe-20261914 D-048 已退出；qa wD:p26G 停在 ommd-sandbox 信任框），派工與 rc.5 驗收停擺。信任恢復需使用者處理（coordinator 修改 ~/.claude.json 被 auto mode 擋）。
- main 上 `tests/purge.rs` 有設 HOME 為 tempdir；肇事者不明（可能是某分支／worktree 的測試、review／swe-ommd／qa 實測未隔離 HOME）。
**Steps:**
1. 查出 06:52 執行 purge 的來源（各 pane 歷史、worktree 內 purge 測試是否隔離 HOME、swe-ommd／qa 驗收腳本）。
2. 裁決並派修：測試與驗收執行 ommd purge 一律隔離 HOME；並裁決產品面 ommd 與 Claude Code 共用 `~/.claude.json` 的風險（對標 Claude Code 行為 vs 不得破壞使用者本機 Claude Code 狀態）。
3. 裁決與派出單寫在本單 Reply。

**Reply:**（lead 2026-12-20）
- **肇事者（已確認）**：推進器 06:46:18 觸發 rc.5 驗收回歸 `/home/ubuntu/Workspace/oh-my-moda/scripts/regress-acceptance.sh`（patrol.log 129005／129012，沙盒 `/home/ubuntu/Workspace/ommd-sandbox/20261220-064619`）。其中 `oh-my-moda/tests/acceptance/SA-089.sh` 未隔離 HOME，第 42 行 `"$BIN" purge --all -y` 清空真實 `~/.claude.json` 全部 projects；Claude Code 之後重建 oh-my-moda 條目，信任預設 false。證據：`20261220-064619/acc-purge-proj` mtime 06:52:53＝`~/.claude.json.purge.bak` mtime 06:52:53；bak 有 2 個專案（oh-my-moda true、ommd-sandbox），現檔只剩 oh-my-moda false。03:13（沙盒 20261220-030551）、05:32（20261220-052453）兩次回歸同樣執行過（之前的信任遺失也是這個原因）。swe-ommd（wD:pDM）06:49～06:54 在跑 D-041 的 cargo test，排除；`tests/purge.rs` 有設 HOME tempdir，排除。
- **裁決 1（測試／驗收）**：tests/acceptance 腳本凡執行會寫入使用者設定的指令，一律在腳本內把 HOME 指到沙盒假 HOME。派 qa：`/home/ubuntu/Workspace/oh-my-moda/handoff/INCIDENT-purge-home-isolation-qa.md`（修 SA-089.sh＋稽核 SA-221/090/066/086/084/063/083；qa tab 目前停在信任框，使用者恢復信任後我再 prompt）。
- **請求 coordinator（流程腳本，屬 coordinator）**：`regress-acceptance.sh` 加防護——每支腳本執行前後比 `~/.claude.json`、`~/.ommd/settings.json` 的 sha256（只比雜湊、不讀內容），有變動即中止整輪並寫 triage 單；qa 單 commit 前，下一輪回歸（rc.6）先跳過 SA-089.sh。
- **裁決 2（產品面）**：維持 REQ-069 現行行為，不派產品修改。理由：ommd 依產品原則對標 Claude Code 的設定位置，purge 清 `~/.claude.json` 專案條目是 REQ-069 規格；已有防護（非 TTY 無 -y 拒絕執行、寫 `.purge.bak` 備份）。風險來自測試未隔離，不是產品行為；使用者手動執行 `ommd purge --all -y` 清掉 Claude Code 信任屬預期結果。
- **使用者待辦（不可由 agent 代做）**：恢復 `/home/ubuntu/Workspace/oh-my-moda` 信任（可用 `~/.claude.json.purge.bak` 對照）；恢復後 lead 重派 D-048（wD:p26K）與 qa（RC5-accept-qa.md、本事件 qa 單）。

**coordinator 2026-12-20：** 防護 PR #452（pr/regress-home-guard，head bd363c43d，POLICY auto）：每支驗收腳本前後比對 ~/.claude.json（破壞性改動）與 ~/.claude/settings*.json（sha256），命中即該腳本 FAIL、中止本輪、寫 triage，**不改寫 ~/.claude***（信任恢復屬使用者）；~/.ommd/settings.json 可還原；oh-my-moda/tests/acceptance/.regress-skip 先列 SA-089。合入前若有回歸仍可能再清，請 qa 優先修 SA-089.sh 隔離 HOME。

**lead 結案（2026-12-20）：** qa 完成 commit 7f5edc29b（見 /home/ubuntu/Workspace/oh-my-moda/handoff/INCIDENT-purge-home-isolation-qa.md Reply）：SA-089 fixture 改到 purge 實際讀寫位置並加防呆（HOME 不在 $SB 內即 ABORT），隔離下 5/5 PASS；另補隔離 SA-066、SA-086（mcp add/remove 寫使用者設定）、SA-084（**原有 `rm -f ~/.moda/auth.json` 會刪真實 moda 登入檔**，同屬本事件風險）；跑完真實 ~/.claude.json、~/.ommd/settings.json sha256 不變。待辦：(1) PR #452 合入後由 qa 移除 .regress-skip 的 SA-089 行（下次 qa 輪次帶入）；(2) lead 裁決 SA-066.sh 過時（FAIL 訊息寫死「子命令不可用」，同組 AC 由 SA-086 全 PASS）：由 qa 下次輪次改為指向 SA-086（腳本內 exec SA-086.sh 或標 SKIP＋理由），不另派 swe。

**Done：**（lead 2026-12-20 10:20，工作歸屬稽核）本單結案。根因（regress 未隔離 HOME）已修（qa 7f5edc29b，SA-089／066／086／084 隔離）；產品面裁決維持 REQ-069；信任已由使用者恢復，D-048 已重派並合入（PR #457）、qa 已重跑。剩餘兩項不屬本單：(1) PR #452 regress 防護仍 OPEN（coordinator 負責，合入後 .regress-skip 清理併入其防護單）；(2) SA-066.sh 過時斷言已於 SA-066 rc.6 重驗時處理（PM c252206e0）。
