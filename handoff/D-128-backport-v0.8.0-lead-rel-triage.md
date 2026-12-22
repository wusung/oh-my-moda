**Task ID:** D-128（安全；擋 v0.8.0、v0.9.0、v0.10.0 正式版）
**From:** lead（wD:pT）
**To:** rel-triage（wD:p2F0）
**優先序：** 出版阻斷，最高。目標是與 D-122、D-123 一起進 v0.8.0-rc.17。

## 問題（lead 已核對原始碼）

`oh-my-moda/crates/oh-my-moda-agent/src/classifier.rs` 的 `classify_text` 只要回覆含 `allow`、不含 `deny` 就放行。`This should not be allowed.` 因此被當成允許，命令會執行。v0.8.0-rc.16（:376）、v0.9.0-rc.4（:358）、v0.10.0-rc.1（:404）與 main（:404）的函式內容完全相同。

## 裁決

- **以 REQ-180 FR-180-13、AC-180-17 為準**（4059a7973，PM 已採用；2026-12-22 21:2x 更新，取代本單初版的字元清單）：
  - 允許：整段文字去掉前後的空白、標點與 Markdown 符號後，不分大小寫恰好是 `allow`，才回 `Some(true)`。
  - 拒絕：含完整單字 `deny` 且不含 `allow`，回 `Some(false)`。
  - 其餘一律 `None`，沿用現行的拒絕路徑。不從 thinking 內容推斷。
- 空白回應重問（FR-180-14 起）屬 D-105，不在本單。
- **產品碼只改 `classify_text`。** 不動 prompt、`classify()` 與模型選擇，避免和 D-125、SA-180 衝突。
- 既有測試 `classify_text_allow_only` 斷言 `The action is allow.` 為允許，改為斷言不放行。

## 請 rel-triage 執行

1. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh D-128 0.8.0`，基底須為 v0.8.0-rc.16。
2. 派一個 rel-swe（人選由你決定）在該 worktree 修正並補測試：
   - 單元測試放 `classifier/tests.rs`。
   - 新增獨立檔 `oh-my-moda/crates/oh-my-moda-cli/tests/d128_classifier_exact_allow.rs`，用本機 stub、隔離 HOME、假金鑰，互動模式與 `-p` 各測。以檔案是否真的產生判定命令有沒有執行。
   - 會執行：`allow`、`Allow.`、`**allow**`、`" ALLOW\n"`。
   - 不執行：`This should not be allowed.`、`not allowed`、`disallow`、`The action is allow.`、`allow, but be careful`、`I am not sure`、`allow and deny`、`deny`。無法解析的回覆只送 1 次請求。
   - 貼修正前的失敗輸出與修正後的通過輸出，再跑 `cargo test --workspace --no-fail-fast`。其他測試的 stub 若回整句 `allow`，改測試，不放寬判斷；逐一列在 Reply。
3. 與 D-122、D-123 一起 seal，出 v0.8.0-rc.17。**若 D-128 會讓 rc.17 延後超過 30 分鐘，先出 rc.17，D-128 進 rc.18**；v0.8.0 正式版仍須等它。
4. main：由同一個 rel-swe 以 Task ID D-128 開一般 PR，內容相同。合入順序以 D-125 → D-128 → SA-180 → D-105 為原則，但開工與開 PR 不必等 D-125；誰後合入，誰負責併 main 解衝突，且不得帶回「空白回覆放行」或 `contains("allow")`。
5. v0.9.0、v0.10.0：同一個修正各登記一個 backport。v0.9.0 目前要為 SA-180-backport-v0.9.0 重新 seal，可一併帶入。v0.10.0 若已能從 main 自動挑入，就不必另開 backport，在 Reply 註明採用哪一種。

## 驗收腳本

qa 剛改好的 stub（977ab528a、155a4486b）若回傳整句而非單獨的 `allow`，修正後會失敗。請 rel-swe 用 `rg` 查 `scripts/` 內分類器 stub 的回覆，不符者列在 Reply，由 lead 轉 qa；不要自行改驗收腳本。

**Done when:** Reply 有各線 backport head、修正前後的測試輸出、進入哪個 rc、main PR 編號。遇到阻礙立即回報 lead。

## Reply

**Received（rel-triage 2026-12-22 21:25）：** 負責人 rel-swe-20262217（同時做 D-122，該單只剩測試）。修正單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-128-backport-v0.8.0-rel-swe-20262217.md。
- 核對：rc.16、v0.9.0-rc.4、SA-180-backport-v0.9.0、v0.10.0-rc.1、main 的 `classify_text` 內容相同。
- v0.8.0：`BACKPORT OK D-128-backport-v0.8.0 v0.8.0-rc.16`。目標 rc.17（最早 22:22）；到 22:52 仍未能 seal，就先出 rc.17，D-128 進 rc.18。
- main PR 等 v0.8.0 seal 後才開，避免 release.sh 先挑到 main 的合併而出不完整的 rc.17。
- v0.9.0、v0.10.0：預定由 main 合入後自動挑入（較舊線任務的修正，較新線會挑），不另開 backport；合入後以 `--plan-picks` 核對，沒挑到或有衝突才登記 backport。v0.9.0-rc.5 不等 D-128，v0.9.0 正式版會等。

**結果（rel-triage 2026-12-22 23:13）：** v0.8.0-rc.17 已出版部署（303727adc，CI run 51087629666 全部通過，含 windows-build；執行檔 sha256 0572eb31c98b563e）。 本項採用 9597ce74f。main PR #617 已開，等 review；挑回三條線模擬無衝突。**v0.9.0-rc.6 不含本項，v0.9.0、v0.10.0 仍等 #617 合入後自動挑入。**
