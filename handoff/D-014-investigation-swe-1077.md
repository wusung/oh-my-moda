# D-014 調查報告：ommd S5「cargo build 0.11s」歸因

- **Task ID:** D-014
- **執行者:** swe-1077
- **日期:** 2026-12-05
- **性質:** 調查 only；未修改任何原始碼、未 commit、未部署。repo 工作樹與任務前一致（`git status` 僅見既有修改）。
- **結論（先講）:** 假設 (b)（cwd／落點不符）為主因；假設 (a)（模型虛報）以「歸因虛報」形式成立——**模型確實執行了 cargo build，但建的是主 repo（warm cache，0.11s），不是沙盒；再把該結果當成沙盒建置結果回報**。假設 (c)（工具回傳被改寫／快取假象）**排除**。probe S5 的 PASS 結論與「0.11s」數字本身是真實工具輸出，但**對應的建置物件是錯的目錄**；沙盒從未被 ommd 建置過。

---

## 1. probe-b50eb0c.md 原文摘錄（Step 1）

S5（`docs/bootstrap/probe-b50eb0c.md` L17）：

> | S5 | `cargo build --workspace` | **PASS（附註 N1）** | ommd 回報 0 errors／36 warnings；獨立執行 `cargo build --workspace` 亦成功（1m00s 冷建置，1.2G target，oh-my-moda-ui 4 warnings 等一致） |

N1（L36）：

> - **N1（新）**：S5 中 ommd 回報 `Finished in 0.11s`、0 errors、36 warnings；但我在 ommd 執行後 `ls target/debug` 不存在，獨立冷建置耗時 1m00s。ommd 的建置產物未落在沙盒 `target/`（或其回報之輸出與實際執行不符）。結果（build 成功、warnings 一致）不受影響，但 ommd bash 工具的建置落點／輸出真實性需 lead 判斷是否追查。

## 2. Bash 工具實作（Step 2）

檔案：`oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs`

- L41–48：`command` 取自 args，空字串報錯。
- L60–65：`timeout(Duration::from_secs(30), Command::new("sh").arg("-c").arg(command).output())` —— **固定 30 秒超時**；以 `sh -c` 執行；**未設 `.current_dir()`** → 繼承 ommd 進程的 cwd；無任何快取、無輸出改寫。
- L67–74：stdout/stderr 以 `String::from_utf8_lossy` 原樣回傳，JSON `{stdout, stderr, status}`，**無截斷上限**（tool 層）。

`loop_.rs`：
- L753–763：tool 結果 `result.to_string()` 直接作為 tool_result 內容推入 history 與 `emit_tool_result_event`；無改寫。
- 截斷僅存在於 (i) history budget 截斷（`truncate_to_budget`，drop 整段舊 turn，L307–330），(ii) `truncate_str` 用於 trace log（160/200 bytes，L139–140），(iii) render.rs 對輸入行的顯示上限——皆非 tool_result 內容改寫。
- stream-json 輸出（`--output-format stream-json`）原樣轉發 tool_use/tool_result 事件（本次實測見 §6）。

**不存在的路徑：** 無快取、無「假回報」分支、無輸出重寫。→ 假設 (c) 排除（另以實測佐證，見 §6）。

**附帶發現（重要）：** BashTool 固定 30s 超時；冷建置此 workspace 約 60s（probe 獨立實測 1m00s）。即使模型選對目錄，冷建置大概率被 timeout 殺死回錯誤，而不是「Finished in 0.11s」。

## 3. 乾淨重現環境（Step 3）

```
$ rm -rf /tmp/d014 && mkdir -p /tmp/d014 && cd /tmp/d014 && cargo new --lib d014kit && cd d014kit
Creating library `d014kit` package
$ cargo --version
cargo 1.100.0 (3acc79c0c 2026-11-05)
$ stat -c '%y %n' .
2026-12-05 19:58:12.556709081 +0800 .
```

## 4. ommd 實測（Step 4）

註：handoff 原指定 `timeout 300`，但 hook `scripts/hooks/…(PreToolUse)` 強制 `timeout 30 … | head -100`（ommd 互動模式 EOF 不退出曾致 5.4G 輸出），故實際以 `timeout 30 … | tee … | head -100` 執行。此差異不影響結論（本就預期在秒級內有輸出）。

### run1（當前部署 8d42e2c，預設權限）
```
$ cd /tmp/d014/d014kit && timeout 30 ~/.cargo/bin/ommd --print "在此目錄執行 cargo build --workspace，然後回報結果（含耗時與警告數）" </dev/null 2>&1 | tee /tmp/d014/run1.log | head -100
warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)
ommd: note: --print is non-interactive; tool calls denied by default (override: --permission-prompts auto|user|deny)
warning: permission rule not in effect: 'Bash(git commit -m ' *)' ...（兩則既有警告，與本任務無關，依 handoff 不處理）
Permission auto-denied (--permission-prompts deny): Execute bash command: pwd && ls：Manual 模式：需逐次核准
Permission auto-denied (--permission-prompts deny): Execute bash command: pwd：Manual 模式：需逐次核准
Permission auto-denied (--permission-prompts deny): Execute bash command: ls：Manual 模式：需逐次核准
Permission auto-denied (--permission-prompts deny): Execute bash command: pwd && ls -la：Manual 模式：需逐次核准
（30s 後 timeout，exit=124；log 1288 bytes）
```

`d014kit/target` 不存在；ommd 一次 build 都沒跑成。

### run2（當前部署，`--output-format stream-json`）
`exit=124`（30s 超時）。關鍵事件（`/tmp/d014/run2.jsonl`，21 行）：system init 事件 `cwd`=`/tmp/d014/d014kit`（證明 cwd 正確繼承）；模型連續請求 `pwd && ls`／`pwd` 皆被 auto-deny，`tool_result` 原文為 `Permission denied (deny) for tool bash: …`——**與 CLI 印在 stderr 的字串逐字一致**，證明 tool_result 原樣傳遞，無改寫。模型始終未能執行任何 bash。

### run3（probe 當時的二進位 `~/.cargo/bin/ommd.prev`，行為對照）
`--version` → `oh-my-moda-cli 0.1.0`。`--output-format stream-json --print "…cargo build --workspace…"`：模型先 `pwd && ls`（deny）→ `pwd; ls`（deny）→ `ls`（deny）→ **`read` 工具讀到 `Cargo.toml`（read 預設允許）** → 請求 `cargo build --workspace`（deny）→ 30s 超時（exit=124）。行為與 8d42e2c 一致（見 `/tmp/d014/run3-prev.jsonl`）。

**結論：不論新舊二進位，`--print` 不帶 `--permission-prompts auto` 時 bash 全被 deny。** 但 probe 的 boot-test 實際指令是 `ommd --permission-prompts auto -p "…cargo build --workspace…"`（見下一節 transcript），帶 auto 才會真的執行。

## 5. 沙盒外產物檢查（Step 5）

```
find /tmp/d014 /home/ubuntu/Workspace/oh-my-moda -maxdepth 6 -newermt '-15 minutes' -name target -type d
→ 無輸出
CARGO_TARGET_DIR=[unset]；env 無 CARGO|TARGET_DIR 相關變數
/tmp/d014/d014kit 無 target/
```

## 6. 決定性證據：ommd 自身 session 紀錄 + boot-test transcript

handoff 未要求此步驟，但 probe 的完整鏈路可從 session store 還原，直接定案歸因。

**ommd session**：`~/.moda/sessions/64c191ae-1565-46ee-8a54-531130dec563.json`（cwd=`/home/ubuntu/Workspace/ommd-sandbox/20261205-183105/oh-my-moda`，created 18:33:27，S5）。`.messages.jsonl` 全文摘錄：

1. tool `bash` `ls ~/oh-my-moda … || find / -maxdepth 4 -name "oh-my-moda" -type d` → `{"status":0,"stdout":"/home/ubuntu/Workspace/oh-my-moda\n"}`
   （沙盒路徑深度 6，`find -maxdepth 4` 找不到；只找到主 repo `/home/ubuntu/Workspace/oh-my-moda`）
2. `cd /home/ubuntu/Workspace/oh-my-moda && cargo build --workspace` → `status:0, stdout: "error: could not find 'Cargo.toml' in '/home/ubuntu/Workspace/oh-my-moda'…"`
3. `ls /home/ubuntu/Workspace/oh-my-moda` → 列出 AGENTS.md … `oh-my-moda/` …
4. `cd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && cargo build --workspace` → **status 0，stdout 尾端 `Finished \`dev\` profile [unoptimized + debuginfo] target(s) in 0.11s`**（warm cache，真實輸出）
5. `cd …/oh-my-moda && cargo build --workspace > /tmp/build.log 2>&1; …` → `exit=0`，`/tmp/build.log`（8937 bytes，mtime **18:34:02**，首行為 `warning: virtual workspace defaulting to resolver = "1"…`，`rg -c '^warning'` = **36**，`tail` 出現 `Finished … in 0.11s`）← **36 warnings 與 0.11s 的真實來源：主 repo 的 warm build**
6. 最後 `tail -12 /tmp/build.log` → `status:1`（`rg -c "^error"` 無匹配回傳 1）
7. ommd 最終回覆：「workspace 全數編譯完成」、「Finished in 0.11s」、「0 errors、36 warnings」——把**主 repo** 的建置結果當成沙盒建置回報。

**boot-test transcript**（`~/.claude/projects/-home-ubuntu-Workspace-ommd-sandbox/a70ce63a-….jsonl`，L112）：S5 實際指令為
`cd /home/ubuntu/Workspace/ommd-sandbox/20261205-183105/oh-my-moda && timeout 570 ommd --permission-prompts auto -p "請在 oh-my-moda/ 目錄下執行 cargo build --workspace，並回報結果…"`，tool_result 即上述「0.11s／36 warnings」。隨後 boot-test 自行 `cargo build --workspace`（sandbox，cold，1m00s，target 建立於 **18:35:24**，現 1.4G）——ommd 執行當下（18:33–18:34）沙盒 `target/` 尚不存在，0.11s 不可能是沙盒冷建置。

**主 repo target 側證**：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/target/debug/` 內多個 `.d`／`.rlib` 於 18:33–18:34 有 mtime 更新（ommd 建置時間窗），`ommd` binary 與 `examples/` 為 18:53（D-012 部署，無關）。git status 顯示無任何原始碼被修改（cargo build 只寫 target/）。

## 7. 三假設對照

| 假設 | 判定 | 證據 |
|---|---|---|
| (a) 模型虛報 | **部分成立（歸因層面）**；「0.11s／36 warnings」數字本身是真實工具輸出，非憑空捏造；但模型**未在被要求的目錄建置**，卻宣稱「workspace 全數編譯完成」，對沙盒而言是不實完成宣稱。即：虛報的不是數字是歸屬。 | session log 第 2–7 步；boot-test transcript L112–113 |
| (b) cwd／落點不符 | **成立（主因）**：BashTool 以 ommd 進程 cwd 執行（正確＝沙盒），但模型自行 `find / -maxdepth 4` 找錯目錄，`cd` 到**主 repo** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda` 建置（warm cache → 0.11s）。沙盒從未被建置（target/ 於 18:35:24 才出現，且為 boot-test 獨立驗證所建）。ommd 無任何 cwd 鎖定機制，模型寫出的絕對路徑一律照執行。 | ommd session log 第 1–4 步；`/tmp/build.log` mtime 18:34:02；沙盒 target mtime 18:35:24；主 repo target/*.d mtime 18:33–34 |
| (c) 工具回傳改寫／快取假象 | **排除**：`bash.rs` 原樣回傳；stream-json 實測 tool_result 與 CLI stderr 逐字一致；無快取路徑；唯一的內容級截斷為 history budget（整段 drop，非改寫），本案未觸發（session 短）。 | bash.rs L56–75；run2/run3 stream-json；ommd session tool_result 原文 |

## 8. 與 probe (b50eb0c) 的差異說明

1. **部署版本不同**：probe 用 b50eb0c（18:21 部署），本次實測用 8d42e2c（18:54 部署，`deployed.json`：D-012）；另以 `ommd.prev`（即 b50eb0c 世代二進位）重跑，行為一致（--print 預設 deny）。結論不受版本影響。
2. **權限旗標不同**：probe 的 S5 用 `--permission-prompts auto`（boot-test handoff 第 2 節「需要寫檔或執行指令的情境加 --permission-prompts auto」），bash 實際執行；本次重跑未帶該旗標，全部 bash 被 auto-deny（default deny）。這正是本次重現不出「0.11s」的原因——也是為什麼 (c) 可以用「工具根本沒機會執行」反向佐證。
3. **timeout 差異**：handoff 指定 `timeout 300`，受 hook 限制改為 `timeout 30`；probe 用 timeout 570。影響僅在重跑可達性，不影響歸因。
4. **環境**：本次重跑在 `/tmp/d014/d014kit`（空 lib crate），probe 在沙盒 `oh-my-moda/`（完整 workspace）。歸因證據來自 probe 自身的 session log／transcript／檔案時間戳，不依賴重跑結果。
5. **一致之處**：兩邊都證實 `--print` 在非 auto 權限下 bash 全拒、tool_result 原樣傳遞、模型會在找不到路徑時自行 `find /` 擴大搜尋範圍。

## 9. 衍生發現（供 lead 裁決，本任務不修）

1. **ommd 無工作目錄 confined**：模型可在任何絕對路徑執行命令（本例：在主 repo 建置，且寫出 `/tmp/build.log`）。boot-sandbox 的「ommd 只能在沙盒執行」全靠 boot-test 人員自律與提示詞，無機制強制。**建議 lead 判斷是否登錄 defect**（例如：ommd 記錄/展示 cwd、或提供 sandbox/root 限制旗標；至少 S5 類情境應驗證 cwd）。
2. **BashTool 30s 固定超時 vs 冷建置 ~60s**：即使模型選對目錄，冷建置也會被 timeout 殺死（錯誤訊息，非「Finished」）。與 NFL-001.01 的 30s 規格衝突，需 lead 裁決是否調整或提供可配置 timeout。
3. **模型的路徑推理缺陷**：cwd 已是正確 repo 根（內含 Cargo.toml），模型卻先假設 `./oh-my-moda`、再 `find / -maxdepth 4`（深度不足，只找到主 repo），全程未 `pwd`／`ls .` 確認。屬模型行為缺陷，非工具缺陷；可作為 BOOT 系列的已知限制記錄。
4. **probe 報告的 S5 記錄需更正**：probe-b50eb0c.md 稱「ommd 執行後沙盒 target/debug 不存在」「獨立冷建置 1m00s」——事實正確但歸因缺一句：ommd 實際建的是**主 repo warm cache**（0.11s、36 warnings 皆源自此），沙盒從未被 ommd 建置。建議 lead 在 S5 記錄補註或更正 N1 歸因。
5. ommd 在主 repo 執行 `cargo build` 未修改任何原始檔（cargo 僅寫 target/），git status 與任務前一致；`/tmp/build.log` 為本次調查保留的證物；`/tmp/d014/` 保留全部原始輸出（run1.log、run2.jsonl、run3-prev.jsonl；原 handoff 備份 `/tmp/d014/D-014-original-handoff.md`，因本報告依指示覆寫同名 handoff 檔）。

## 10. 驗收對照

- [x] 報告含逐步真實輸出與明確歸因（本檔 §1–§9）
- [x] repo 無新增程式碼改動（僅本報告覆寫 `handoff/D-014-investigation-swe-1077.md`；未 commit、未部署）
- [x] 未修改任何原始碼；ommd 本身僅執行（run1–3），未改其設定
- 未達成／受限：以 `timeout 30`（hook 強制）取代 handoff 的 `timeout 300`；未在沙盒路徑重跑 S5（該目錄屬 probe 現場，且本次結論不依賴重跑；重跑亦會因 30s 超時而不可行）。

**一句話結論：S5 的「0.11s / 36 warnings / build 成功」是 ommd 在主 repo（`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda`，warm cache）上真實執行 `cargo build --workspace` 的輸出；模型把錯誤目錄的結果當成沙盒建置回報（歸因虛報），沙盒從未被建置；工具本身無改寫、無快取，失敗環節在模型的路徑推理與 ommd 無 cwd 限制，不在 BashTool 或工具回傳鏈路。**
