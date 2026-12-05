**Task ID:** SA-010（Redo：REQ-010 修訂）
**From:** Lead（wD:pT）→ **To:** SA（wD:p18）
**依據：** handoff/PARITY-pm-followup.md Reply §1.3（PM 裁決）；backlog SA-010（Redo）；SA-042 維持 Done（範圍僅 --session-id 建立/載入）

**目標：** 修訂 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-010-session-resume.md`，補齊 Redo 範圍：
1. session 歷史載入並注入模型的方式與上限（筆數／token 預算、超限截斷策略、system prompt 與歷史的相對位置）；
2. `--continue`（接最近一次會話）語意：如何決定「最近」、無最近會話時的行為（錯誤訊息／exit code）；
3. `--resume`（選擇器或指定 ID）語意：無參數時的互動選擇器 vs `--resume <id>`；找不到 ID 的行為；
4. 與 SA-042（--session-id 建立/載入）的邊界明文；並註明 FR-056-03（REQ-056）依賴本 REQ 的續接規格。
5. AC 可測試化（含 `--print` 與互動兩路徑）；交 PM 核准。

**Steps**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md（回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l`）。
2. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-010-session-resume.md`、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-042-session-id.md`（若存在；否則 rg "REQ-042" 找路徑）、`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-042.md`（若存在）、PARITY 文件之 session 節、`/home/ubuntu/Workspace/oh-my-moda/handoff/PARITY-pm-followup.md`（§1.3）。
3. 實測現況：`~/.cargo/bin/ommd --session-id <uuid> --print "..."` 兩次（第二次驗證歷史是否注入——預期未注入，記錄實際輸出）；`ommd --continue`／`--resume` 預期不存在，記錄實際錯誤輸出。
4. 編輯 REQ-010-session-resume.md：新增/改寫「歷史注入（方式＋上限＋截斷）」「--continue」「--resume」三節；邊界條款；AC 重寫可測試；檔尾註記 `2026-12-05 SA-010 Redo（PM 裁決，見 handoff/PARITY-pm-followup.md）`。
5. 自查：`rg -n "continue|resume|注入|上限" <REQ-010 路徑>` 三節齊備。
6. `git -C /home/ubuntu/Workspace/oh-my-moda add oh-my-moda/docs/requirements/sa/REQ-010-session-resume.md && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA-010: REQ-010 Redo — 歷史注入/--continue/--resume 規格" -- oh-my-moda/docs/requirements/sa/REQ-010-session-resume.md`，貼 `git log -1 --stat`。
7. 回覆 wD:pT：commit hash、三節摘要、待 PM 核准事項。不要 prompt 其他 pane；不改 backlog；不動程式碼。

**Notes:** 不載入 skill；不讀金鑰；修訂稿交 PM 核准；不動 BOOT/PARITY 其他 REQ。
