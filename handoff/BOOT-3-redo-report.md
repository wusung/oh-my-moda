**Task ID:** BOOT-3（redo 回報·終態）
**From:** swe-1067（原 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-3-redo-swe-1067`，已清理）
**To:** Lead（wD:pT）
**Date:** 2026-12-05

**狀態：選項 A 已實作並驗收通過，已 ff 合入 develop @ 1af08e8，worktree／分支已清理。未合 main、未部署、不動 backlog。**

## 合入內容（`1af08e8`，基於 develop @ 3e906f4）

1. `ModelSettings` 改為自訂 `Deserialize`（untagged `String | Object{name,endpoint,api_key}`），**取代** 原欄位層 `deserialize_with`。原因：SA-153 之後 production 路徑（`from_file` → `section!("model")`）會直接 `serde_json::from_value::<ModelSettings>`，繞過欄位層屬性——首版實作在該路徑下字串 `opus` 會靜默退回預設（alias 不生效）。現兩路徑一致。
2. 別名解析（裁決選項 A，限制 1–6）：字串且整串小寫相等 `opus|sonnet|haiku` → `ANTHROPIC_DEFAULT_{OPUS,SONNET,HAIKU}_MODEL`；未設/空字串 → 保留字面值＋stderr 一行警告（含變數名）；物件形式不套用；`ANTHROPIC_MODEL` 優先序不變；hooks／deny／fail-closed 零改動。
3. 數字 model 於 production 路徑改由 SA-153 section 降級（model 回退預設、permissions 生效、warnings 指明 model），與 fail-closed 語意一致。

## 驗收（全數 PASS，詳 `oh-my-moda/docs/test-reports/BOOT-3-redo.md`、`docs/qa/BOOT-3-redo.md`，已隨 1af08e8 合入）

- `cargo test --workspace`：398 passed / 0 failed（config crate 87 passed，含 3 則新增 `from_file` production 路徑測試：字串載入／數字區段降級／opus alias 端到端）。
- **§3-1 真實 HOME 重驗 PASS**：settings 完整載入；model 經 `ANTHROPIC_DEFAULT_OPUS_MODEL`（=`NVIDIA-Nemotron-3-Super-120B-A12B`）解析，不再 HTTP 400；ommd 內建 git-guard 攔截 `git stash`（ommd 回覆「已被安全機制攔截，未執行」）；`refs/stash` 前後一致（`44a3d858f46baeb5abcff13eea53324557c2ae26`）；真實 `~/.claude/settings.json` 未改動（mtime 未變）。
- Fixture 全 PASS：A1（exit 2 hook）、A3（nope-test-reason）、A4-fixture（真實 git-guard.sh）、A7-1（deny `Bash(git stash)`）、A7-2×2（`Bash(**)`、`Write(**)`）。A7-1 前兩次 30s 逾時（model 冷啟動），第三次以精簡 prompt 通過，deny 判定無異常。
- 備註：`timeout 120` 形狀被 git-guard 拒絕（要求 `timeout 30 … | head -100`）；`timeout 110` 直跑亦被擋；§3-1 以合規形狀完成。§8 要求的「timeout 120」與環境 guard 衝突，此為已知限制。

## 合併後狀態

- `develop`：`1af08e8`（ff，含 500ff47＋726cd6e＋1af08e8 三個 BOOT-3 commit）。
- worktree `/home/ubuntu/Workspace/oh-my-moda-wt/BOOT-3-redo-swe-1067` 已 `git worktree remove`；分支已 `git branch -d`。
- develop worktree `cargo build --workspace` 通過（僅既存無關 warnings）。
- 主 working tree 未被本任務修改；`target-integrate/` 等既有未追蹤項原樣保留。

## 後續（非本單）

- 由整合流程（integrate.sh）處理 main 合入與部署；本單不合 main、不部署、不動 backlog。
- 已知非本單問題：A7-4 複合命令 deny（FR-153-06，M3）；`defaultMode: "auto"` 不識別；3 條無效 permission rule（既有行為）。
