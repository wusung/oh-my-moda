#!/usr/bin/env -S python3 -I
"""GitHub Release 輔助（release.yml／release-notes-sync.yml 呼叫；只用標準庫）。

子命令（最後一行為判讀行）：
  check <tag>                    → RELNOTE OK <tag> rc|final；格式不符 RELNOTE FAIL（exit 1）
  notes <tag> <changelog> [<backlog>]
                                 → 印出 changelog 中 `## <tag>（…）` 段落內文（render）；找不到時印預設說明（exit 0）。
                                   backlog 省略時用 changelog 旁的 ../oh-my-moda/docs/requirements/backlog.md（不存在則不依狀態移動）。
  latest <tag> <tag>...          → 第一個 tag 是否為其餘 tag（含自己）中最大的正式版：印 true／false
  title <tag>                    → 印 GitHub Release 標題 `oh my jet <tag>`（release.yml 用）

產品名（2026-12-20，REBRAND-oh-my-jet-1 PM 判定 #5）：Release 標題、tag 訊息、【版本更新】、changelog 段落標題一律寫
`oh my jet v<版號>`（執行檔名 ommd 不改）。changelog 段落標題新格式 `## oh my jet v<版號>（…）`；舊段落 `## v<版號>（…）` 照常辨識。

Redo 的任務不寫成本版功能（2026-12-09，handoff/PROMOTE-STALE-VERDICT-lead.md：v0.4.0 的公告與 Release 把 Redo 的 SA-200 列成功能）：
  段落內「### 未通過驗收，待重做」標題下的任務項目（`- <TaskID>: …` 與其縮排續行）一律移到段落最後的同名小節；
  正式版另把 backlog 狀態為 Redo、卻寫在功能清單裡的項目也移過去。rc 不依 backlog 移（rc 尚未驗收，backlog 的 Redo 是前一版的判定）；
  例外是 rc 出版報告「含前版任務」帶入、判定早於部署的 Redo：announce.py 以 rc_prior_redo.py 要求 PM 先移進小節。
  backlog 是「現在」的狀態：任務日後改為 Done 時，只有 PM 已寫進待重做小節的才會留在那裡，所以 announce.py 對正式版要求 PM 先移好（凍結在 changelog）。
本版不交付（2026-12-23 PROMOTE-GATE-not-delivered）：段落內「### 本版不交付」標題下的任務項目（PM 寫理由）同樣不是本版功能，
  集中到段落最後的同名小節（在待重做小節之後）；正式版的功能清單不得列出計畫標記本版不交付的任務（announce.py 檢查，plan_undeliver.py）。
"""
import os
import re
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import backlog  # noqa: E402

REDO_TITLE = "未通過驗收，待重做"
REDO_HEAD_RE = re.compile(r"^#{2,6}\s*" + REDO_TITLE)
UNDELIVERED_TITLE = "本版不交付"
UNDELIVERED_HEAD_RE = re.compile(r"^#{2,6}\s*" + UNDELIVERED_TITLE)
ITEM_RE = re.compile(r"^-\s+([A-Z][A-Z0-9]*(?:-[A-Za-z0-9]+)+)\s*[:：]")
TAG_RE = re.compile(r"^v(\d+)\.(\d+)\.(\d+)(?:-rc\.(\d+))?$")
PRODUCT = "oh my jet"


def title(tag):
    """Release 標題／tag 訊息／【版本更新】的產品名＋版號。"""
    return f"{PRODUCT} {tag}"


def head_re(tag):
    """changelog 段落標題：`## [oh my jet ]<tag>` 後須是行尾、空白或全形括號，避免 v0.2.0 誤配 v0.2.0-rc.1。"""
    return re.compile(r"^## (?:" + re.escape(PRODUCT) + r" )?" + re.escape(tag) + r"(?=$|[\s（(])")


def parse(tag):
    m = TAG_RE.match(tag)
    if not m:
        return None
    major, minor, patch, rc = m.groups()
    return (int(major), int(minor), int(patch)), (int(rc) if rc is not None else None)


def notes(tag, text):
    """回傳 `## [oh my jet ]<tag>` 段落（不含標題行；標題規則見 head_re）。"""
    head = head_re(tag)
    out, inside = [], False
    for line in text.splitlines():
        if line.startswith("## "):
            if inside:
                break
            inside = bool(head.match(line))
            continue
        if inside:
            out.append(line)
    body = "\n".join(out).strip()
    return body or None


def split_redo(body, status=None):
    """→ (功能部分, 待重做項目文字, PM 已放在待重做小節的 ID, 依 status 從功能部分移出的 ID)。
    status＝{TaskID: backlog 狀態}；None 表示不依狀態移動。待重做小節內的非項目行（說明）不保留，由 render 重寫。"""
    keep, redo, placed, moved = [], [], [], []
    in_redo, cur = False, None
    for ln in body.split("\n"):
        if ln.startswith("#"):
            in_redo, cur = bool(REDO_HEAD_RE.match(ln)), None
            if not in_redo:
                keep.append(ln)
            continue
        m = ITEM_RE.match(ln)
        if m:
            if in_redo:
                cur = redo
                placed.append(m.group(1))
            elif status and status.get(m.group(1)) == "Redo":
                cur = redo
                moved.append(m.group(1))
            else:
                cur = keep
            cur.append(ln)
            continue
        if cur is not None and ln[:1] in (" ", "\t") and ln.strip():
            cur.append(ln)
            continue
        cur = None
        if not in_redo:
            keep.append(ln)
    return "\n".join(keep).strip(), "\n".join(redo), placed, moved


def split_undelivered(body):
    """→ (其餘部分, 「### 本版不交付」小節的項目文字, 小節內的 ID)。小節內的非項目行（說明）不保留，由 render 重寫。"""
    keep, und, ids = [], [], []
    inside, cur = False, None
    for ln in body.split("\n"):
        if ln.startswith("#"):
            inside, cur = bool(UNDELIVERED_HEAD_RE.match(ln)), None
            if not inside:
                keep.append(ln)
            continue
        m = ITEM_RE.match(ln)
        if inside and m:
            cur = und
            ids.append(m.group(1))
            und.append(ln)
            continue
        if inside and cur is not None and ln[:1] in (" ", "\t") and ln.strip():
            und.append(ln)
            continue
        cur = None
        if not inside:
            keep.append(ln)
    return "\n".join(keep).strip(), "\n".join(und), ids


def render(tag, body, status=None):
    """Release／【版本更新】用的段落：待重做項目集中到最後的「### 未通過驗收，待重做」，其後是「### 本版不交付」；
    rc 不依 backlog 狀態移動。"""
    if parse(tag) is None or parse(tag)[1] is not None:
        status = None
    rest, und, _ = split_undelivered(body)
    main, redo, _, _ = split_redo(rest, status)
    out = main
    if redo:
        out = f"{out}\n\n### {REDO_TITLE}\n以下任務本版驗收未通過（backlog：Redo），不是本版功能，下一版重做。\n{redo}"
    if und:
        out = f"{out}\n\n### {UNDELIVERED_TITLE}\n以下任務經 PM 標記本版不交付（出版計畫），不是本版功能；理由見各項。\n{und}"
    return out.strip()


def is_latest(tag, tags):
    p = parse(tag)
    if p is None or p[1] is not None:
        return False
    finals = [parse(t)[0] for t in tags if parse(t) and parse(t)[1] is None]
    return p[0] >= max(finals + [p[0]])


def main(argv):
    if len(argv) < 2:
        print("RELNOTE FAIL 用法：check|notes|latest|title …")
        return 1
    cmd, tag = argv[0], argv[1]
    if parse(tag) is None:
        print(f"RELNOTE FAIL tag 格式不符：{tag!r}（須為 vX.Y.Z 或 vX.Y.Z-rc.N）")
        return 1
    if cmd == "check":
        print(f"RELNOTE OK {tag} {'rc' if parse(tag)[1] is not None else 'final'}")
        return 0
    if cmd == "notes" and len(argv) in (3, 4):
        with open(argv[2], encoding="utf-8") as f:
            body = notes(tag, f.read())
        bpath = argv[3] if len(argv) == 4 else os.path.join(os.path.dirname(os.path.abspath(argv[2])), "..", backlog.PATH)
        try:
            with open(bpath, encoding="utf-8") as f:
                status = backlog.statuses(f.read())
        except OSError:
            if len(argv) == 4:
                print(f"RELNOTE FAIL 讀不到 backlog：{bpath}")
                return 1
            status = None
        body = render(tag, body, status) if body else body
        print(body if body else f"{tag}：changelog（docs/changelog.md）尚未寫入本版段落；寫入 main 後由 release-notes-sync 自動更新本頁。")
        return 0
    if cmd == "title" and len(argv) == 2:
        print(title(tag))
        return 0
    if cmd == "latest":
        print("true" if is_latest(tag, argv[1:]) else "false")
        return 0
    print(f"RELNOTE FAIL 未知子命令或參數：{cmd}")
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
