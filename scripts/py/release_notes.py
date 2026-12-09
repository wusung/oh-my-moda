#!/usr/bin/env -S python3 -I
"""GitHub Release 輔助（release.yml／release-notes-sync.yml 呼叫；只用標準庫）。

子命令（最後一行為判讀行）：
  check <tag>                    → RELNOTE OK <tag> rc|final；格式不符 RELNOTE FAIL（exit 1）
  notes <tag> <changelog>        → 印出 changelog 中 `## <tag>（…）` 段落內文；找不到時印預設說明（exit 0）
  latest <tag> <tag>...          → 第一個 tag 是否為其餘 tag（含自己）中最大的正式版：印 true／false
"""
import re
import sys

TAG_RE = re.compile(r"^v(\d+)\.(\d+)\.(\d+)(?:-rc\.(\d+))?$")


def parse(tag):
    m = TAG_RE.match(tag)
    if not m:
        return None
    major, minor, patch, rc = m.groups()
    return (int(major), int(minor), int(patch)), (int(rc) if rc is not None else None)


def notes(tag, text):
    """回傳 `## <tag>` 段落（不含標題行）；標題後須是行尾、空白或全形括號，避免 v0.2.0 誤配 v0.2.0-rc.1。"""
    head = re.compile(r"^## " + re.escape(tag) + r"(?=$|[\s（(])")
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


def is_latest(tag, tags):
    p = parse(tag)
    if p is None or p[1] is not None:
        return False
    finals = [parse(t)[0] for t in tags if parse(t) and parse(t)[1] is None]
    return p[0] >= max(finals + [p[0]])


def main(argv):
    if len(argv) < 2:
        print("RELNOTE FAIL 用法：check|notes|latest …")
        return 1
    cmd, tag = argv[0], argv[1]
    if parse(tag) is None:
        print(f"RELNOTE FAIL tag 格式不符：{tag!r}（須為 vX.Y.Z 或 vX.Y.Z-rc.N）")
        return 1
    if cmd == "check":
        print(f"RELNOTE OK {tag} {'rc' if parse(tag)[1] is not None else 'final'}")
        return 0
    if cmd == "notes" and len(argv) == 3:
        with open(argv[2], encoding="utf-8") as f:
            body = notes(tag, f.read())
        print(body if body else f"{tag}：changelog（docs/changelog.md）尚未寫入本版段落；寫入 main 後由 release-notes-sync 自動更新本頁。")
        return 0
    if cmd == "latest":
        print("true" if is_latest(tag, argv[1:]) else "false")
        return 0
    print(f"RELNOTE FAIL 未知子命令或參數：{cmd}")
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
