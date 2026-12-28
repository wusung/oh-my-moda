"""quick-test.yml 在自架 runner 執行：觸發只能有 workflow_dispatch、權限只能是 contents: read（smoke-test.sh S11 呼叫）。只用標準函式庫，逐行讀。"""
import re
import sys


def block(lines, key):
    """頂層 key: 之下縮排兩格的項目；key 重複或寫成行內值 → None。"""
    at = [i for i, x in enumerate(lines) if re.match(rf"^['\"]?{key}['\"]?\s*:", x)]
    if len(at) != 1 or not re.match(rf"^{key}:\s*(#.*)?$", lines[at[0]]):
        return None
    out = []
    for x in lines[at[0] + 1:]:
        if x.strip() and not x.startswith((" ", "#")):
            break
        if re.match(r"^  [^\s#]", x):
            out.append(re.sub(r"\s+#.*$", "", x).strip())
    return out


def ok(text):
    lines = text.splitlines()
    return (block(lines, "on") == ["workflow_dispatch:"] and block(lines, "permissions") == ["contents: read"]
            and not re.search(r"(?m)^\s{3,}permissions\s*:", text))


if __name__ == "__main__":
    sys.exit(0 if ok(open(sys.argv[1], encoding="utf-8").read()) else 1)
