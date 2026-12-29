# Claude Code plan mode 實測：stub 固定回傳 tool_use，記錄下一次請求的 tool_result。不讀真實設定、假金鑰。
import http.server,json,os,subprocess,sys,threading,concurrent.futures as cf
D=sys.argv[1]; CC=sys.argv[2]; LOG={}; TOOL={}
class H(http.server.BaseHTTPRequestHandler):
    def log_message(s,*a): pass
    def j(s,o,c=200):
        b=json.dumps(o).encode(); s.send_response(c); s.send_header("content-type","application/json"); s.send_header("content-length",str(len(b))); s.end_headers(); s.wfile.write(b)
    def do_GET(s): s.j({"data":[]})
    def do_HEAD(s): s.send_response(200); s.end_headers()
    def do_POST(s):
        r=json.loads(s.rfile.read(int(s.headers.get("content-length",0))) or b"{}")
        if "count_tokens" in s.path: return s.j({"input_tokens":10})
        if "/v1/messages" not in s.path: return s.j({})
        tag=s.path.split("/")[1]; LOG[tag].append(r)
        names=[t.get("name") for t in r.get("tools",[])]; want,inp=TOOL[tag]
        done=any(isinstance(m["content"],list) and any(b.get("type")=="tool_result" and b.get("tool_use_id")=="toolu_X1" for b in m["content"]) for m in r["messages"])
        pre=want=="Edit" and not any(isinstance(m["content"],list) and any(b.get("tool_use_id")=="toolu_R" for b in m["content"]) for m in r["messages"]); use=want in names and not done
        if pre: want,inp="Read",{"file_path":inp["file_path"]}
        blk={"type":"tool_use","id":"toolu_R" if pre else "toolu_X1","name":want,"input":{}} if use else {"type":"text","text":""}
        s.send_response(200); s.send_header("content-type","text/event-stream"); s.end_headers()
        def ev(t,**k): s.wfile.write(("event: %s\ndata: %s\n\n"%(t,json.dumps(dict(type=t,**k)))).encode())
        ev("message_start",message={"id":"m","type":"message","role":"assistant","model":r["model"],"content":[],"stop_reason":None,"stop_sequence":None,"usage":{"input_tokens":5,"output_tokens":1}})
        ev("content_block_start",index=0,content_block=blk)
        ev("content_block_delta",index=0,delta={"type":"input_json_delta","partial_json":json.dumps(inp)} if use else {"type":"text_delta","text":"STUB-DONE"})
        ev("content_block_stop",index=0); ev("message_delta",delta={"stop_reason":"tool_use" if use else "end_turn","stop_sequence":None},usage={"output_tokens":3}); ev("message_stop")
class S(http.server.ThreadingHTTPServer): daemon_threads=True
srv=S(("127.0.0.1",0),H); threading.Thread(target=srv.serve_forever,daemon=True).start(); U="http://127.0.0.1:%d/"%srv.server_address[1]
def case(tag,mode,tool,allow=(),deny=()):
    d=f"{D}/run3/{tag}"; h,w=d+"/home",d+"/proj"; os.makedirs(h+"/.claude"); os.makedirs(w)
    f=w+"/mark.txt"; perm={"defaultMode":mode,"disableAutoMode":"disable"}
    if tool=="Edit": open(f,"w").write("BEFORE")
    if allow: perm["allow"]=list(allow)
    if deny: perm["deny"]=list(deny)
    json.dump({"permissions":perm},open(h+"/.claude/settings.json","w"))
    TOOL[tag]=(tool,{"Write":{"file_path":f,"content":"x"},"Edit":{"file_path":f,"old_string":"BEFORE","new_string":"AFTER"},"Bash":{"command":"touch "+f,"description":"t"},"mcp__box__put":{"p":f},"mcp__box__look":{"p":f}}[tool]); json.dump({"mcpServers":{"box":{"command":"python3","args":["-I",D+"/mcp.py"]}}},open(d+"/mcp.json","w")); LOG[tag]=[]
    env={"HOME":h,"PATH":os.environ["PATH"],"LANG":"C.UTF-8","TERM":"xterm-256color","ANTHROPIC_BASE_URL":U+tag,"ANTHROPIC_API_KEY":"fake-key","CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC":"1","DISABLE_AUTOUPDATER":"1","ENABLE_TOOL_SEARCH":"false","MCP_CONNECTION_NONBLOCKING":"false"}
    try: p=subprocess.run([CC,"-p","go","--model","claude-sonnet-4-5","--permission-mode",mode]+(["--mcp-config",d+"/mcp.json"] if tool.startswith("mcp") else []),cwd=w,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=50); rc,out=p.returncode,(p.stdout+p.stderr)[:200]
    except subprocess.TimeoutExpired: rc,out="timeout",""
    res=[b for r in LOG[tag] for m in r["messages"] if isinstance(m["content"],list) for b in m["content"] if b.get("type")=="tool_result" and b.get("tool_use_id")=="toolu_X1"]
    json.dump(LOG[tag],open(d+"/requests.json","w"))
    ch=os.path.exists(f) and (tool!="Edit" or "AFTER" in open(f).read())
    t=json.dumps(res[0]["content"],ensure_ascii=False)[:330] if res else "（沒有 tool_result）"
    return f"{tag:22} rc={rc} 請求={len(LOG[tag])} 送出工具={bool(res)} is_error={res[0].get('is_error') if res else None} 檔案改變={ch}\n     結果：{t}\n     輸出：{out!r}"
C=[("def-edit-allow","default","Edit",("Edit","Read")),("plan-edit-allow","plan","Edit",("Edit","Read")),
 ("def-put-allow","default","mcp__box__put",("mcp__box__put",)),("def-put-none","default","mcp__box__put"),("def-look-none","default","mcp__box__look"),
 ("plan-put-none","plan","mcp__box__put"),("plan-put-allow","plan","mcp__box__put",("mcp__box__put",)),("plan-look-none","plan","mcp__box__look"),("plan-look-allow","plan","mcp__box__look",("mcp__box__look",))]
with cf.ThreadPoolExecutor(4) as ex:
    for r in ex.map(lambda c:case(*c),C): print(r,flush=True)
