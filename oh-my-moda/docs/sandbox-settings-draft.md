# `sandbox` settings 鍵規格草案（FR-153-18 Phase 1）

> **已由 REQ-073 取代（SA-093）**：`sandbox.enabled: true` 時，檔案存取由 bubblewrap 隔離，`denyRead` 也由作業系統強制。現行行為見 repo 根目錄 `docs/usage.md` 的「ommd sandbox」一節。本文件只說明 `denyRead` 的文字檢查。

> 狀態：**草案**。僅定義 `sandbox.filesystem.denyRead` 一個子鍵；其餘子鍵（如 `denyWrite`、`network`、`allowWrite`）保留未定義，實作時另案提出。
> 本文件對應 REQ-153 FR-153-17/18（Phase 1）。OS 級沙盒（FR-153-19，bubblewrap/socat 等）**不在本規格範圍**，未實作、未承諾。

## 1. 目的與非目標

目的：為 Bash 工具呼叫提供一層**軟邊界**保護，降低誤讀敏感路徑（如 `~/.ssh`、`/etc/secrets`）的風險。

非目標（明確聲明）：

- **不是 OS 強制**：不是 seccomp／landlock／namespace／seatbelt，不阻止任何 syscall。
- **不是完整的路徑隔離**：只對「命令字串中出現的絕對路徑或 `~` 路徑」做詞法前綴比對。
- **可被繞過**：相對路徑（未以 `/` 或 `~` 開頭）、變數展開（`$HOME`）、子命令替換、編碼後的路徑、間接讀取（如透過 `eval`）都超出本檢查能力。
- **僅涵蓋 Bash 工具**：`read`／`grep`／`glob` 等工具不經過此檢查（其受 `deny` 規則與工具自身語意管控）。
- **不取代 `permissions.deny`**：兩者解耦；`denyRead` 是額外的一層縱深防禦。

## 2. settings 結構

```json
{
  "sandbox": {
    "filesystem": {
      "denyRead": ["~/.ssh", "/etc/secrets"]
    }
  }
}
```

| 鍵 | 型別 | 預設 | 說明 |
|---|---|---|---|
| `sandbox` | object | `{}` | 沙盒相關設定根鍵（本草案僅定義 `filesystem` 子鍵） |
| `sandbox.filesystem` | object | `{}` | 檔案系統相關 |
| `sandbox.filesystem.denyRead` | `string[]` | `[]` | 路徑**前綴**清單；元素可為絕對路徑或 `~` 起首（`~` 展開至使用者家目錄） |

### 解析規則（與實作一致）

1. `sandbox` 或 `sandbox.filesystem` 缺省 → 視為 `{}`，`denyRead` 為空清單，不生效（**不** fail-closed）。
2. `sandbox` 區段型別錯誤（例如 `denyRead` 不是字串陣列）→ **fail-closed**：permissions 相關呼叫全部拒絕（同 FR-153-12/15 的區段隔離規則）。
3. 單一 `denyRead` 元素：先以詞法正規化（`.` 丟棄、`..` 彈出、`~` 展開、不觸碰檔案系統）後，作為**元件邊界**前綴比對。`~/.ssh` 命中 `/home/u/.ssh/id_rsa`，不命中 `/home/u/.ssh2/known_hosts`。
4. 空字串元素略過；整個清單為空 → 檢查停用。
5. 其他區段（model、permissions 等）不受 `sandbox` 區段錯誤影響（區段隔離）。

## 3. 檢查語意（軟檢查）

Bash 工具執行前：

1. 從命令字串中抽取「路徑候選」：以空白與 shell 分隔字元（`| & ; < > ( ) { } ` 與單雙引號）切分後，保留以 `/` 開頭或以 `~` 開頭的片段。
2. 每個候選以與規則相同的詞法正規化處理（`..` 會被收合，故 `/etc/secrets/../secrets/key` 仍命中 `/etc/secrets`）。
3. 任一候選以任一 `denyRead` 前綴（元件邊界）為前綴 → **拒絕該次工具呼叫**，回傳錯誤訊息，內含 `sandbox.filesystem.denyRead` 字樣與命中的規則原文，並標明「軟邊界，非 OS 強制」。
4. settings 解析失敗（fail-closed）時，本檢查不執行；一律由 fail-closed 路徑拒絕（更嚴格）。

## 4. 限制（使用者必讀）

- 這不是 OS 沙盒。持有權限的 Bash 呼叫仍可：
  - 讀取未列於 `denyRead` 的任何路徑；
  - 以相對路徑、環境變數、命令替換、符號連結、解譯器（如 `python -c ...`）繞過路徑字串掃描。
- 需要真正隔離時，請在 OS 層自行落實（獨立使用者、chroot、容器、seccomp 等）。ommd 目前不提供。
- 與 `permissions.deny` 的差異：`deny` 規則比對「工具＋參數樣式」（如 `Bash(cat *)`），可宣告於任何位置、跨平台；`denyRead` 只看 Bash 命令字串中的絕對／`~` 路徑前綴。兩者互補，缺一不可視為完整防護。
- 與 `denyInsteadOfPrompting`（REQ-128，見 OQ-10 裁決）**不合併**；該鍵屬於 REQ-128 範圍，本規格不重複定義，僅互相參照。
- 與多層 settings 合併（REQ-011，FR-153-10）的互動：本草案不定義 managed/user/project 三層的 denyRead 合併語意；採納前需先由 REQ-011 定案。

## 5. 狀態與後續

- Phase 1（本文件）：規格草案＋實作中的軟檢查。**不引入 bubblewrap/socat 等新依賴**。
- Phase 2（另案 `denyRead` 強制化、OS 沙盒、`denyWrite`／`denyExecute`）：尚未排程，需 PM 立項。
- 採納前請以 REQ-153（`oh-my-moda/docs/requirements/sa/REQ-153-permission-model.md`，存在於 main 分支）與 PM 裁決為準；本文件與需求衝突時以 REQ 與 PM 裁決為優先。
