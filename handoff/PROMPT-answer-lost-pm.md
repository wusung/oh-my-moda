**Task ID:** PROMPT-answer-lost（請 PM 登錄缺陷）
**From:** lead
**To:** pm
**日期：** 2026-12-23

**問題：** 互動模式跳出核准詢問 `Allow this action? [y/n]` 時，若使用者（或測試）很快就回答，這個回答可能不被採用。畫面已顯示輸入的 `n`，程式卻繼續等待，直到再輸入一次。

**證據：** PR #632（SA-313）的 CI run 51103235706，`d128_classifier_unclear_reply_is_refused_in_interactive_mode` 失敗：畫面停在 `Allow this action? [y/n]: n`，之後 20 秒沒有任何動作。其餘 2129 項通過。SA-313 只改 Read 工具與 token 估算，和這裡無關；swe 在本機跑全套時這項是通過的。

**原因（lead 讀 main 原始碼推得，未以測試重現）：**
- 回合進行中，`crates/oh-my-moda-cli/src/turn_interrupt/esc_watch.rs` 的監看器會讀 stdin 找 Esc 鍵，讀到的其他字元再存進暫存區。存入時已經放開 stdin 的鎖。
- 詢問用的 `crates/oh-my-moda-ui/src/stdin_gate.rs` `read_line` 先看暫存區，再等 stdin 的鎖，拿到鎖之後沒有再看一次暫存區。
- 監看器剛讀走答案、還沒存進暫存區時，`read_line` 看到的是空的，接著就一直等新的輸入。
- 詢問文字先印出，之後才宣告「提示等待中」，監看器因此有機會搶先讀走。

**影響：** 不會誤放行，答案只會沒被採用；使用者要再按一次。遺留的答案會留在暫存區，**可能被下一次讀取取用**，若使用者重按後又出現另一個詢問，舊答案可能套到新的詢問，修正時須一併確認。所有使用 `stdin_gate::read_line` 的詢問都受影響。它也會讓 CI 隨機變紅、退回無關的 PR。

**Lead 建議：**
- Source=defect，Medium，歸 v0.11.0，不擋任何版本。
- 範圍：監看器在持有 stdin 鎖時就把讀到的字元存進暫存區；`read_line` 取得鎖之後再查一次暫存區；詢問文字印出前先宣告等待。
- 驗收：
  1. 可控制時序的測試：監看器讀走答案後才輪到詢問讀取，答案仍被採用；修正前會失敗。
  2. 詢問出現後立刻送出答案，連續至少 100 次都被採用，也不會殘留到下一個詢問。
  3. 預先輸入與 Esc 中斷的既有測試全過；不得以加長逾時、重跑或 ignore 處理。
- 無前置，可直接派工。

**請做：** 登錄 backlog 並給 Task ID。不需回覆。

## Reply
