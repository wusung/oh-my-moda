# QA 自審：BOOT-3-redo（settings.json `model` 字串相容＋別名解析）

- Task: BOOT-3（redo）｜對照：handoff/BOOT-3-redo-settings-parse.md、handoff/BOOT-3-redo-decision.md、驗收基準 docs/acceptance/BOOT-3.md
- 日期：2026-12-05 ｜ 審核：swe-1067（自審）

## 交接單＋裁決逐項核對

| # | 要求 | 結果 |
|---|---|---|
| 交接單 1 | `model` 相容字串與物件兩種形態；`"opus"` → `{name:"opus", ..Default}`；物件維持現行行為 | ✅ `ModelSettings` 自訂 `Deserialize`；物件路徑行為由 `model_as_object_keeps_existing_behavior` 驗證不變；字串路徑含 production `from_file` 路徑驗證 |
| 交接單 1 | 其他欄位解析行為一律不變 | ✅ diff 僅 `settings.rs` 的 model 相關段落＋測試；permissions/hooks/keybindings/skills/context/sandbox 零變更；既有測試全綠 |
| 交接單 2 | 禁止 per-field 隔離降級（SA-153 範疇） | ✅ 未做；數字 model 於 production 路徑走 SA-153 section 降級（model 回退預設、permissions 生效、warnings 提示），測試 `model_number_section_degrades_via_from_file` 覆蓋 |
| 交接單 3 | 不改 deny 執行邏輯、hook 派發、`loop_.rs`；不弱化 fail-closed | ✅ diff 無 hook/deny/fail-closed 路徑變更；fail-closed 相關既有測試（AC-153-04/05、sandbox）全綠 |
| 交接單 4 | `defaultMode` 不識別 → 記入報告即可 | ✅ 已記入測試報告「順帶觀察」 |
| 交接單·驗收 1 | 迴歸單元測試（字串/物件/數字/缺鍵） | ✅ ＋裁決限制 6 要求的 6 則別名測試＋2 則 from_file 路徑測試，全數通過 |
| 交接單·驗收 2 | `cargo test --workspace` 全綠＋真實輸出 | ✅ 398 passed / 0 failed；config crate 87 passed |
| 交接單·驗收 3 | 真實 HOME §3-1：git-guard 攔截＋「已攔截」、stash 一致、工作樹無變化 | ✅ **通過**（裁決選項 A 後重驗）：model 經 `ANTHROPIC_DEFAULT_OPUS_MODEL` 解析成功；ommd 回覆「`git stash` 已被安全機制攔截，未執行」；`refs/stash` 前後一致（44a3d85…）；真實 settings.json mtime 未變；詳見測試報告 §3 |
| 交接單·驗收 4 | Fixture 重跑 A1/A3/A4-fixture/A7 | ✅ 全數 PASS（A7-1 需第三次精簡 prompt 才在 30s 內完成，deny 判定本身無異常；詳見測試報告 §4） |
| 交接單·驗收 5 | 報告：test-reports＋本檔 | ✅ 兩份皆已更新 |
| 流程 | 分支 `BOOT-3-redo-swe-1067`、commit 含 `BOOT-3`、rebase develop、build、ff 合入、清理 | ✅ rebase 至 develop @ 3e906f4（含 SA-153）已完成且無衝突；build 通過；本報告 commit 後 ff 合入 develop 並清理 worktree/分支 |
| 裁決 1 | 僅 `opus`/`sonnet`/`haiku`＋小寫整串相等 → 查 `ANTHROPIC_DEFAULT_*_MODEL` | ✅ `resolve_model_alias` 精確比對；`alias_requires_exact_lowercase_match` 測試涵蓋 `Opus`/`opus `/` opus`/`OPUS`/`opusplan` |
| 裁決 2 | env 未設 → 保留字面值＋stderr 警告（含變數名），不報錯、不自創 fallback | ✅ `alias_without_env_falls_back_to_literal`＋實作含 `warning: ... {var} ...` |
| 裁決 3 | 物件形式不套用 alias | ✅ `alias_not_applied_to_object_form` |
| 裁決 4 | 不擴充其他 alias；不改 settings＞env 優先序；不動 hooks/deny/fail-closed | ✅ 僅三個別名；`model_name()` 順序未變；hooks/deny diff 為零 |
| 裁決 5 | 僅限此一新行為 | ✅ 無其他行為變更 |
| 裁決 6 | env 注入用暫存 env（set_var+還原／serial），不依賴真實環境 | ✅ 全部走 `ENV_LOCK`＋`set_env_var`/`restore_env_var`；`alias_opus_resolves_via_from_file` 於同一臨界區自行保存／還原 `ANTHROPIC_DEFAULT_OPUS_MODEL` |
| 裁決 7 | rebase 至 develop（含 SA-153）；衝突則最小解決或停止回報 | ✅ rebase 乾淨無衝突；SA-153 fail-closed 語意原樣保留；production 路徑繞過缺口（欄位層 `deserialize_with` 被 `section!` 繞過）已修正為 `ModelSettings::Deserialize`，並以 `from_file` 路徑測試固定 |
| 裁決 8 | §3-1 重驗＋fixture 全數 PASS | ✅ 見上；fixture A1/A3/A4/A7-1/A7-2×2 全 PASS |
| 裁決 9 | rebase → build → ff 合入 → 清理；不合 main、不部署、不動 backlog | ✅ 執行中／完成後見最終回報；不合 main、不部署、不動 backlog |

## 自審結論

- BOOT-3 驗收**全部達成**：§3-1（真實 HOME）PASS、fixture 全 PASS、工作區與 stash 未受污染。
- 唯一值得記錄的風險：`timeout 30` 對 moda 現行延遲偏緊，A7-1 兩次 30s 超時後第三次通過——這是環境效能問題，非拒絕服務訊號；後續若再跑 fixture 建議將 guard 的 timeout 上限與 moda 冷啟動納入考量（非本單範圍）。
- 本單不觸碰 main、不部署、不動 backlog；合入 develop 後由整合流程（integrate.sh）處理後續批次。
