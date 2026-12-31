#!/usr/bin/env python3
"""內建供應商型錄的產生器（REQ-325、SA-369）。

    provider_catalog.py fetch <目錄>                    # 唯一會連網的子命令；存成 <目錄>/api.json
    provider_catalog.py build <api.json> --date <日期>  # 依核准清單產生快照，列出與舊快照的差異

同一輸入與日期產生的檔案逐位元相同。任何檢查失敗時結束碼 1，不改動舊檔。
"""
import argparse
import collections
import hashlib
import ipaddress
import json
import os
import sys
import tempfile
import unicodedata
import urllib.parse
import urllib.request
from pathlib import Path

SOURCE = "https://models.dev"
DATA = Path(__file__).resolve().parents[2] / "oh-my-moda/crates/oh-my-moda-config/data/provider-catalog"
EFFORTS = ("low", "medium", "high", "xhigh", "max")
RESPONSES = {"@ai-sdk/openai", "@ai-sdk/xai"}
CHAT = {
    "@ai-sdk/openai-compatible", "@ai-sdk/groq", "@ai-sdk/mistral", "@ai-sdk/cerebras", "@ai-sdk/deepinfra",
    "@ai-sdk/togetherai", "@openrouter/ai-sdk-provider", "venice-ai-sdk-provider", "@ai-sdk/gateway",
    "@aihubmix/ai-sdk-provider", "@saladtechnologies-oss/ai-sdk-provider", "@ai-sdk/google", "@ai-sdk/cohere",
    "@ai-sdk/alibaba",
}
# 看過、但 ommd 沒有支援的協定：略過模型。兩組以外的值代表需要人工確認。
UNSUPPORTED = {
    "@ai-sdk/anthropic", "@ai-sdk/amazon-bedrock", "@ai-sdk/amazon-bedrock/mantle", "@ai-sdk/azure",
    "@ai-sdk/google-vertex", "@ai-sdk/google-vertex/anthropic", "@ai-sdk/perplexity",
    "@jerome-benoit/sap-ai-provider", "@qvac/ai-sdk-provider", "ai-gateway-provider", "gitlab-ai-provider",
    "merge-gateway-ai-sdk-provider", "watsonx-ai-provider",
}
SHAPES = {"completions": "chat-completions", "responses": "responses"}


class Fail(Exception):
    pass


def protocol(npm, shape):
    if npm not in RESPONSES | CHAT | UNSUPPORTED:
        raise Fail(f"沒見過的 npm：{npm!r}")
    if shape is not None:
        if shape not in SHAPES:
            raise Fail(f"沒見過的 shape：{shape!r}")
        return SHAPES[shape]
    if npm in RESPONSES:
        return "responses"
    return "chat-completions" if npm in CHAT else None


def clean(value, what):
    """名稱會印在終端機：擋控制、格式（含反向文字）與換行／分段字元。"""
    if not isinstance(value, str) or any(unicodedata.category(c) in ("Cc", "Cf", "Zl", "Zp") for c in value):
        raise Fail(f"{what} 不是字串或含控制字元：{value!r}")
    return value


def check_doc_url(url, who):
    """文件網址會顯示給使用者：須為 https，不含帳密與空白。"""
    clean(url, f"{who} 的文件網址")
    parts = urllib.parse.urlsplit(url)
    if any(c.isspace() for c in url) or parts.scheme != "https" or not parts.hostname or "@" in parts.netloc:
        raise Fail(f"{who} 的文件網址須為 https，且不含帳密與空白：{url!r}")
    return url


def check_base_url(url, who):
    """FR-323-05：https；http 只允許本機位址；不含帳密、query、fragment 與變數。"""
    bad = Fail(f"{who} 的 baseURL 不符 FR-323-05：{url!r}")
    clean(url, f"{who} 的 baseURL")
    if any(c.isspace() for c in url) or any(x in url for x in ("${", "{env:", "?", "#")):
        raise bad
    parts = urllib.parse.urlsplit(url)
    host = parts.hostname
    if not host or "@" in parts.netloc or parts.scheme not in ("https", "http"):
        raise bad
    if parts.scheme == "http" and host != "localhost":
        try:
            loopback = ipaddress.ip_address(host).is_loopback
        except ValueError:
            loopback = False
        if not loopback:
            raise bad
    return url


def check_lists(approved):
    ids = [r["id"] for r in approved["providers"]]
    excluded = [r["id"] for r in approved["excluded"]]
    repeated = sorted(i for i, n in collections.Counter(ids).items() if n > 1)
    repeated += sorted(i for i, n in collections.Counter(excluded).items() if n > 1)
    if repeated:
        raise Fail(f"清單內 id 重複：{repeated}")
    both = sorted(set(ids) & set(excluded))
    if both:
        raise Fail(f"同時在核准與排除清單：{both}")
    return set(ids) | set(excluded)


def price(cost):
    return [cost["input"], cost["output"], cost.get("cache_read"), cost.get("cache_write")]


def convert(model):
    limit = model.get("limit") or {}
    context = [x for x in (limit.get("context"), limit.get("input")) if x]
    out = {"id": clean(model["id"], "模型 id")}
    name = clean(model.get("name", model["id"]), "模型名稱")
    if name != model["id"]:
        out["name"] = name
    if context:
        out["context"] = min(context)
    if limit.get("output"):
        out["output"] = limit["output"]
    if "image" in model["modalities"].get("input", []):
        out["image"] = True
    if model.get("reasoning"):
        out["effort"] = [
            value
            for option in model.get("reasoning_options") or []
            if option.get("type") == "effort"
            for value in option.get("values", [])
            if value in EFFORTS
        ]
    cost = model.get("cost") or {}
    if "input" in cost and "output" in cost:
        out["price"] = price(cost)
        if cost.get("tiers"):
            out["tiers"] = sorted([t["tier"]["size"], *price(t)] for t in cost["tiers"])
    return out


def skip_reason(model, provider_npm, base, kind):
    override = model.get("provider") or {}
    url = (override.get("api") or base).rstrip("/")
    npm, shape = override.get("npm") or provider_npm, override.get("shape")
    model_kind = protocol(npm, shape)
    checks = (
        ("name-with-#", "#" in model["id"]),
        ("no-tool", not model.get("tool_call")),
        ("no-text", "text" not in model["modalities"].get("output", [])),
        ("deprecated", model.get("status") == "deprecated"),
        ("other-host", urllib.parse.urlsplit(url)[:2] != urllib.parse.urlsplit(base)[:2]),
        ("other-api", kind is None or model_kind != kind),
        ("other-path", url != base),
    )
    return next((name for name, bad in checks if bad), None)


def entry(row, raw, skipped):
    """一個核准供應商的快照列；`ollama`、`vllm` 不在型錄。"""
    who = row["id"]
    source = raw.get(who)
    if source is None and who not in ("ollama", "vllm"):
        raise Fail(f"核准的 id 不在型錄：{who}")
    source = source or {}
    extra = set(source.get("env", [])) - set(row["env"]) - set(row.get("ignoredEnv", []))
    if extra:
        raise Fail(f"{who}：型錄出現未確認的變數 {sorted(extra)}")
    base = check_base_url((row.get("baseURL") or source.get("api") or "").rstrip("/"), who)
    npm = source.get("npm", "@ai-sdk/openai-compatible")
    kind = protocol(npm, None)
    models = []
    listed = source.get("models", {}) if row["group"] != "local" else {}
    for _, model in sorted(listed.items()):
        reason = skip_reason(model, npm, base, kind)
        if reason:
            skipped[reason] += 1
        else:
            models.append(convert(model))
    return {
        "id": clean(who, "id"),
        "name": clean(row.get("name") or source.get("name"), f"{who} 的名稱"),
        "group": row["group"],
        "verified": row["verified"],
        "baseURL": base,
        "api": kind,
        "doc": check_doc_url(row.get("doc") or source.get("doc"), who),
        "env": row["env"],
        "models": models,
    }


def build_lines(raw, approved):
    known = check_lists(approved)
    skipped, entries, empty = collections.Counter(), [], []
    for row in approved["providers"]:
        item = entry(row, raw, skipped)
        if item["models"] or row["group"] == "local":
            entries.append(item)
        else:
            empty.append(item["id"])
    report = {"未核准": sorted(set(raw) - known), "略過的模型": dict(skipped), "沒有模型而不列入": empty}
    return entries, report


def read_snapshot(path):
    """舊快照的 id → 主機；沒有舊檔時為空。"""
    if not path.exists():
        return {}
    rows = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()[1:]]
    return {r["id"]: urllib.parse.urlsplit(r["baseURL"]).netloc for r in rows}


def differences(old, entries):
    new = {e["id"]: urllib.parse.urlsplit(e["baseURL"]).netloc for e in entries}
    return {
        "新增": sorted(new.keys() - old.keys()),
        "移除": sorted(old.keys() - new.keys()),
        "主機變更": [f"{i}: {old[i]} -> {new[i]}" for i in sorted(new.keys() & old.keys()) if new[i] != old[i]],
    }


def write_atomically(path, text):
    handle, temp = tempfile.mkstemp(dir=path.parent, prefix=".catalog-")
    try:
        with os.fdopen(handle, "w", encoding="utf-8", newline="\n") as out:
            out.write(text)
        os.chmod(temp, 0o644)
        os.replace(temp, path)
    finally:
        if os.path.exists(temp):
            os.unlink(temp)


def build(source, date, approved_path, out):
    data = source.read_bytes()
    try:
        entries, report = build_lines(json.loads(data), json.loads(approved_path.read_text(encoding="utf-8")))
    except (KeyError, TypeError, AttributeError, ValueError) as error:
        raise Fail(f"輸入格式不符：{type(error).__name__} {error}") from error
    meta = {"date": date, "source": SOURCE, "sha256": hashlib.sha256(data).hexdigest()}
    lines = [json.dumps(x, ensure_ascii=False, separators=(",", ":")) for x in (meta, *entries)]
    report.update(differences(read_snapshot(out), entries))
    write_atomically(out, "\n".join(lines) + "\n")
    report["供應商"] = len(entries)
    report["模型"] = sum(len(e["models"]) for e in entries)
    return report


def fetch(directory):
    directory.mkdir(parents=True, exist_ok=True)
    request = urllib.request.Request(f"{SOURCE}/api.json", headers={"User-Agent": "provider-catalog"})
    with urllib.request.urlopen(request, timeout=120) as response:
        (directory / "api.json").write_bytes(response.read())


def main(argv):
    parser = argparse.ArgumentParser(prog="provider_catalog.py")
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("fetch").add_argument("directory", type=Path)
    make = commands.add_parser("build")
    make.add_argument("source", type=Path)
    make.add_argument("--date", required=True)
    make.add_argument("--approved", type=Path, default=DATA / "approved.json")
    make.add_argument("--out", type=Path, default=DATA / "catalog.jsonl")
    args = parser.parse_args(argv)
    try:
        if args.command == "fetch":
            fetch(args.directory)
        else:
            report = build(args.source, args.date, args.approved, args.out)
            for key, value in report.items():
                print(f"{key}: {value}")
    except (Fail, OSError) as error:
        print(f"provider_catalog: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
