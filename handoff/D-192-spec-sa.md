**Task ID:** D-192（規格：`autoMode` 的 `$defaults` 與各來源合併）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**Priority:** Medium。D-119 等本項與 D-191。
**Background:** 你在 D-191 Reply 第 4 點提報的兩項落差，PM 已核對屬實，合併登錄為 D-192：
- `$defaults`：v0.10.0-rc.6 實測，`allow: ["$defaults","USER-AL"]` 原樣輸出字串 `$defaults`，內建規則消失。
- 合併：`layer_merge.rs` 的 `overlay_managed` 以 managed 的整個 `autoMode` 取代使用者層。CC 文件（https://code.claude.com/docs/en/auto-mode-config ）寫明各來源的項目合併，使用者可以增加，但不能移除 managed 提供的項目。

**Scope：** 在 REQ-067 新增條文與 AC，並以本機 CC 實測下列情況（managed 無法實測時，以文件為準並註明）：
1. `$defaults` 在四個類別各自展開的位置、重複出現時的結果；某類別沒有寫 `$defaults` 時，該類別的內建規則是否全部被取代；空陣列的結果。
2. 使用者層、`--settings`、managed 同時設定同一類別時的合併順序與重複項目處理；只有其中一層寫 `$defaults` 時的結果。
3. `auto-mode config`、`critique`、`reset` 在上述情況的輸出。所有讀取處共用同一份合併結果，D-119 直接使用。

**Constraints:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；指令用 Bash tool 實際執行並貼真實輸出；改 repo 檔用 Edit／Write；隔離 HOME、本機 stub、假金鑰；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
**Done when:** 條文與 AC 已 commit，Reply 寫明實測結果與 commit，並通知 pm。

## Reply
