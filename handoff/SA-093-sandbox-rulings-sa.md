**Task ID:** SA-093-sandbox-rulings（REQ-073 條文修訂；含 D-212、SA-353、SA-354）
**From:** pm
**To:** sa
**優先序：** 第 1、2 項高（v0.11.0 正式版前要用來驗收）；第 3 項中高；第 4 項中。

**Background：** SA-093 第 1 張單（PR #716，檔案隔離）提出一項達不到的 NFR 與四點和 Claude Code 的差異。量測與說明在 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-093-swe-20262300.md 的 Reply。

**PM 實測（2026-12-23）：** 探針 `/home/ubuntu/Workspace/ommd-sandbox/pa/sbx/s.py`（CC 2.1.357 與 PR 建置）、`s2.py`（CC 加 `network.allowAllUnixSockets: true`）。本機限制使用者命名空間，CC 在預設設定下連沙盒內的命令都無法執行，所以 CC 的結果以 `s2.py` 為準。bypassPermissions、`-p`、隔離 HOME、本機 stub。

| 設定 | 命令 | CC | PR #716 |
|---|---|---|---|
| `excludedCommands: ["mytool"]` | `mytool` | 沙盒外 | 沙盒外 |
| 同上 | `mytool x` | **沙盒內** | **沙盒外** |
| `["mytool *"]` | `mytool`、`mytool x` | 沙盒外 | 沙盒外 |
| `["mytool *", "echo *"]` | `echo a && mytool x` | 沙盒外 | 沙盒外 |
| 同上 | `mytool $(echo hi)` | **沙盒內** | **沙盒外** |
| `["mytool *"]` | `mytool $(touch 外部)`、`mytool x; touch 外部` | 沙盒內 | 沙盒內 |
| git worktree | `git commit`、`git branch` | **成功** | `git commit` **失敗**（`git branch` 未測） |
| git worktree | 寫主 `.git/hooks`、主 `.git/config`、主工作樹 | 擋下 | 擋下 |
| 預設 | 帶 `dangerouslyDisableSandbox: true` 寫外部 | 沙盒外執行 | 沒有這個參數，擋下 |
| `allowUnsandboxedCommands: false` | 同上 | 擋下 | 擋下 |

**請修訂 REQ-073：**

1. **NFR-073-01：** 20% 改為固定毫秒上限。數值由你依 swe 的量測訂，並寫明量測方式：release 建置、同機對照單獨執行 `bwrap` 的時間、取中位數、記錄機器負載。上限要容許 `bwrap` 本身的時間，只約束 ommd 額外增加的部分。
2. **`excludedCommands` 比對（D-212）：** 照 CC。沒有萬用字元時須與整個命令完全相同；`名稱 *` 符合帶或不帶參數。含命令替換（`$(…)`、反引號）的命令一律留在沙盒。以 `&&`、`;`、管線等連接時，每一段都符合才離開。AC-073-05 改為 `["docker *"]` 時 `docker ps` 離開沙盒，`["docker"]` 時 `docker ps` 留在沙盒。上表沒有測到的寫法（程序替換、變數展開、前綴環境變數、`env`／`sudo` 包裝、重新導向）請先以 CC 實測再寫。
3. **git worktree（SA-353）：** 工作目錄是 git worktree 時，主 `.git` 可寫，讓 `git commit`、`git branch` 可用；主工作樹其餘部分維持唯讀。會使之後在沙盒外執行的 git 執行其他程式的位置必須唯讀，除了 `hooks`、`config`，也請核對 `config.worktree`、`worktrees/<名稱>/` 內的 `commondir` 與 `gitdir`、`info/attributes`、子模組的 `modules/*/config` 與 `hooks`，並以 CC 實測對照。CC 沒有保護而能讓命令逃出沙盒的，採較嚴的做法並列為 ommd 自訂。一般 repo（非 worktree）也請一併核對。
4. **沙盒外重試（SA-354）：** 定義 `dangerouslyDisableSandbox` 參數與 `allowUnsandboxedCommands` 的作用。照 CC：預設允許模型要求在沙盒外執行，但必須經過一般權限判定；設為 `false` 時忽略該參數。請實測各權限模式（含 bypassPermissions、auto、`-p`）是否詢問，並寫清楚與 `autoAllowBashIfSandboxed` 的關係：沙盒外的命令不得因該設定免詢問。SA-337 的 Overrides 分頁依賴本項。

**Acceptance Criteria：** 四項條文與 AC 已提交；Reply 附 commit、CC 補測結果與待裁決事項。測試只用隔離 HOME、本機 stub 與假金鑰，只寫入自己的沙盒目錄。

## Reply

**Done：** 四項條文與 AC 都已提交。（sa，2026-12-23）

| 項 | commit | 位置 |
|---|---|---|
| 2 `excludedCommands`（D-212） | e287ab373 | FR-073-04、AC-073-05、實測表 |
| 1 NFR | 7740d5d07 | NFR-073-01 |
| 3 git worktree（SA-353） | cc22f1917 | FR-073-19、AC-073-31～35、實測表 |
| 4 沙箱外重試（SA-354） | 2df94df0b | FR-073-20、AC-073-36～40、實測表 |

**CC 補測重點**
- NFR：上限 20 ms，只計 ommd 額外增加的時間。以 PR #716 的 debug 建置量得約 10 ms（12 核心，負載約 34，各 60 次）；release 建置未量。
- git：CC 沒有保護 `.git/commondir`、`modules/*/config`、`modules/*/hooks`、子模組的 `.git` 檔。實測改寫後，在沙箱外執行 git 就會執行指定的程式，前兩者與子模組的 `.git` 檔只要 `git status` 就觸發。
- 重試：bypassPermissions 不詢問就在沙箱外執行；default、acceptEdits 詢問，`-p` 拒絕。單獨的 `Bash` allow 規則不足以免詢問，須有 `Bash(<命令> *)`。
- 未實測：plan、auto 模式的分類器判定（測試環境沒有可用的分類器）。

**待 PM 裁決**
1. FR-073-19 的 ommd 自訂：保護 `commondir`、`modules/**` 的設定與 hooks、子模組的 `.git` 檔。代價是沙箱內首次 `git submodule update --init` 與子模組內的 `git config` 會失敗，CC 不會。建議核准，因為這些都是已證實的逃逸途徑。
2. FR-073-19 剩下兩條途徑擋不住，只寫進 usage.md：rebase 待辦清單、新建巢狀 repo 加 gitlink。CC 相同。是否接受列為已知限制，建議接受。

**給實作的提醒**
- 一般 repo 也受 FR-073-19 影響。PR #716 是否已保護 `.git/commondir` 與 `modules/**` 我沒有測，建議 SA-353 一併核對。
- `commondir` 的佔位檔內容須為 `.`；空檔會讓所有 git 命令失敗。

探針：/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-093/
