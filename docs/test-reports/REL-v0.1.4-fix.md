# REL-v0.1.4：v0.1.4-rc.1 出版阻斷修正（coordinator，2026-12-07）

使用者：「你先幫忙修 第一步所有問題」。handoff/RELEASE-fail-v0.1.4-rc.1-triage.md 的失敗＋main 上重現的不穩定測試。

| 失敗 | 根因 | 修正 |
|---|---|---|
| boot2_tool_loop ac1/ac3×2 | ① `--tools` 宣告為 `Option<Vec<String>>`＋value_parser 回傳 Vec，clap 當成多值 String 而 panic（main.rs:453）② SA-204 把預設工具改 bash-only，`--tools default` 沒有展開成全部內建工具 | 型別改 `std::vec::Vec`；`default` 展開（Claude Code parity） |
| from_pr ×2 | main.rs 用的是 oh-my-moda-agent 的 `normalize_pr`，只認結尾有 / 的網址 | 改成與 cli session.rs 相同規則（數字／#／http(s)://host/owner/repo/pull/N） |
| sa154 color／ac154_01／ac154_03 | defe999（恢復 SA-016 被刪的程式碼）蓋掉 8f6e6dc 的分隔空行並把標記改成灰色 90 | 恢復空行與 FR-154 青色 36 |
| （互動模式多印 DEBUG） | 9940475（platform 在批次分支改程式碼）留下 `DEBUG: calling model.generate`；main.rs 另有 4 行把 stdin 內容印到 stderr | 移除 |
| session_name ac_056_04（不穩定，4 次 1 次） | 高負載下第一個連線被 reset | 測試在期限內重連 |

## cargo test --workspace --no-fail-fast（2026-12-07 07:26:06）
```
passed=555, failed=0
FAILED 行數：0
```
已知：d018_input_echo 在 load 36 時曾失敗 1 次（後續 4 次通過），未改。
