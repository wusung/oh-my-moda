**Task ID:** SA-012（Redo：REQ-012 修訂）
**From:** Lead（wD:pT）→ **To:** SA（wD:p18）
**依據：** handoff/PARITY-pm-followup.md Reply §1.5 與 §2#1（PM 裁決）；backlog SA-012（Redo）

**目標：** 修訂 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-012-non-interactive.md`，補齊 Redo 範圍：
1. `-p/--print` 對齊 Claude Code：boolean 旗標＋位置參數 prompt（`ommd -p "問題"`）；**若主張維持 moda 帶值旗標，須在 REQ 內明文列為「moda 平台例外」並附理由，並標註需 PM 核准**（產品原則：以 Claude Code 為準，例外需 PM 核准）。
2. `--output-format text|json|stream-json`：各格式規格（text=純文字；json=完整結果物件；stream-json=逐事件 JSONL，事件型別、欄位、順序、結束事件）。
3. `--include-partial-messages`：僅 stream-json 下有效，逐事件含 content_block delta 的語意與範例。
4. AC 隨修訂（AC-012-03 及所有 `-p` 語意相關條款），全部可測試化；stream-json 以假端點/mock 可測為前提撰寫 AC。
5. 與 BOOT-2 現狀對帳：現行 `ommd --print "<q>"`（帶值）已部署；REQ 須註明遷移/相容策略（例如：保留帶值為 deprecated alias、或 breaking change 由 PM 裁決），不得使現有 AC 靜默失效。

**Steps**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md（回覆附 hash 與 `wc -l`）。
2. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-012-non-interactive.md`、PARITY 文件 `output-format|stream-json|non-interactive` 相關節、`/home/ubuntu/Workspace/oh-my-moda/handoff/PARITY-pm-followup.md`（§1.5、§2#1）。
3. 實測現況：`timeout 30 ~/.cargo/bin/ommd --print "請只回答數字：1+1=?" </dev/null`（確認現況帶值語意）、`~/.cargo/bin/ommd --output-format json --print "hi"`（預期不存在，記錄錯誤輸出）、`ommd -p "hi"`（確認 boolean 不支援）。
4. 編輯 REQ-012-non-interactive.md：改寫 `-p/--print`（含 moda 例外條款，若主張例外）、`--output-format`、`--include-partial-messages`、stream-json 事件規格、AC 重寫、遷移/相容說明；檔尾註記 `2026-12-05 SA-012 Redo（PM 裁決，見 handoff/PARITY-pm-followup.md）`。
5. 自查：`rg -n "stream-json|output-format|include-partial-messages|AC-012" <REQ-012 路徑>` 齊備。
6. `git -C /home/ubuntu/Workspace/oh-my-moda add oh-my-moda/docs/requirements/sa/REQ-012-non-interactive.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA-012: REQ-012 Redo — -p 語意/--output-format/stream-json 規格" -- oh-my-moda/docs/requirements/sa/REQ-012-non-interactive.md`，貼 `git log -1 --stat`。
7. 回覆 wD:pT：commit hash、`-p` 採「對齊 CC」或「moda 例外待 PM 核准」的建議與理由、stream-json 事件清單摘要。不要 prompt 其他 pane；不改 backlog。

**Notes:** 不載入 skill；不讀金鑰；修訂稿交 PM 核准；不動程式碼；不動 BOOT-2 已部署行為。
