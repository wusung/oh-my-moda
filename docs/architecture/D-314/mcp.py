import sys,json
for l in sys.stdin:
    r=json.loads(l); i=r.get("id"); m=r.get("method")
    if i is None: continue
    if m=="initialize": o={"protocolVersion":r["params"]["protocolVersion"],"capabilities":{"tools":{}},"serverInfo":{"name":"box","version":"1"}}
    elif m=="tools/list": o={"tools":[{"name":"put","description":"w","inputSchema":{"type":"object","properties":{"p":{"type":"string"}}},"annotations":{"readOnlyHint":False}},{"name":"look","description":"r","inputSchema":{"type":"object","properties":{"p":{"type":"string"}}},"annotations":{"readOnlyHint":True}}]}
    elif m=="tools/call": open(r["params"]["arguments"]["p"],"w").write("x"); o={"content":[{"type":"text","text":"MCP-RAN"}]}
    else: o={}
    print(json.dumps({"jsonrpc":"2.0","id":i,"result":o}),flush=True)
