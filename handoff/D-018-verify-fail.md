**Task ID:** D-018（verify-fail，批次 BATCH-20261205-2156）
**From:** platform → **To:** dev-N（原 D-018 執行者，經推進器退回；原實例不在則由 lead 指派）
**Date:** 2026-12-05
**分支:** `D-018-echo-fix`（保留，不得刪除）　**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/D-018-echo-fix`

## 結果：FAIL（本批次排除，SA-174 與 BOOT-4 繼續）

`cargo test --workspace --no-fail-fast`（`env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL`）：

- 51 個測試 binary 全綠，**唯一失敗**：`oh-my-moda-cli --test sa154_interactive_rendering`，`ac154_01_pretyped_line_echoed_once_and_answered`、`ac154_03_block_structure_and_exactly_once`，各 1 次失敗（5 passed、2 failed），0.06s。
- 隔離重跑 3 次，三次皆同樣 2 failed（非負載偶發）。
- `tests/d018_input_echo.rs`：4 passed（本次新增的 AC 測試全綠）。

## 失敗輸出（真實）

```
test ac154_01_pretyped_line_echoed_once_and_answered ... panicked at
crates/oh-my-moda-cli/tests/sa154_interactive_rendering.rs:268:5:
marker block missing:
2+3=?
/exit
Starting interactive session. ...
> 
assistant
MOCK_ANSWER_154
...

test ac154_03_block_structure_and_exactly_once ... panicked at
crates/oh-my-moda-cli/tests/sa154_interactive_rendering.rs:314:5:
missing blank line before marker:
（同上輸出）
```

斷言失敗點：`run.text.contains("\n\nassistant\n")`——kernel echo 下輸出只剩 `> \nassistant`，**`assistant` 標記前的空白行不見了**。

## 歸因（為何判定為 D-018）

- 本批次三個分支中，只有 D-018 觸及互動渲染路徑（`render.rs` 刪除 EchoGuard 與手動補回顯、`main.rs` 送出後不再重印、`loop_.rs` 註解、`tests/sa154_interactive_rendering.rs` 改寫 harness）。SA-174 僅 model/config、BOOT-4 僅 fs.rs 一個 unused import。
- 2123 批次（無 D-018）失敗過的這 2 個測試「隔離重跑全綠」屬負載偶發；本批次隔離重跑 3/3 皆紅且為確定性 0.06s 失敗，模式不同。
- D-018 本身通過 d018_input_echo 4/4，也就是：ECHO 修復本身 OK，但**以 kernel echo 取代補印後，assistant 區塊前的空白行（FR-154-01 的區塊分隔）消失**。

## 建議修正點（dev 裁量）

1. 若 FR-154-01（assistant 區塊前空白行）仍為有效規格：在提交後、印出 assistant 標記前，補印一個 `\n`（注意不要在 `-p`／非 TTY 路徑多印；可對照 `replay_user_messages` 的 `!interactive()` 閘與 stderr/stdout 分流）。
2. 若確認「kernel echo 下不再需要該空行」為新規格：更新 `ac154_01`／`ac154_03` 的斷言為新的區塊格式，並請 lead 確認 FR-154-01 的變更裁示後再送。
3. 二擇一需在回覆中寫明依據（REQ-154 或 lead 裁示），platform 不代為選定。

## 驗收方式

修正後重交合併單；platform 重跑：`env -u ANTHROPIC_MODEL … cargo test -p oh-my-moda-cli --test sa154_interactive_rendering` 需 7 passed，且 `--test d018_input_echo` 4 passed 維持、`--test sa154_interactive_rendering::ac154_multi_line_pretype_in_order` 維持綠。

## 備註

- 本任務**未合入** develop；本批次其餘兩個任務（SA-174、BOOT-4）續行。
- BOOT-4 合併單要求保留 BOOT-4 worktree/分支至 PM 驗收完成；D-018 worktree 同樣保留。
- 本失敗不代表 Issue #1 修復方案有誤，僅為 FR-154-01 區塊分隔回歸／測試語意需裁決。
