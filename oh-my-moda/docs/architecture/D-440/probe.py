"""D-440：子代理的呼叫經 --permission-prompt-tool；SA-444 第 3 題：MCP env 覆寫 CLAUDECODE。"""
import json,os,sys,subprocess,threading,time,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; REQ={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        k=self.path.split('/')[1]; bg=k.startswith('bg')
        if 'count_tokens' not in self.path and b.get('tools'):
            users=[m for m in b['messages'] if m['role']=='user']; first=json.dumps(users[0]['content'])
            sub='SUBTASKRUN' in first and 'MAINPROMPT' not in first
            res=[c for m in users if isinstance(m['content'],list) for c in m['content'] if c.get('type')=='tool_result']
            REQ.setdefault(k,[]).append(('sub' if sub else 'main',[t['name'] for t in b['tools']],[(c.get('is_error',False),str(c.get('content'))[:330]) for c in res]))
            if not res:
                if sub or k.startswith('main'): call=('Bash',{'command':'touch marker-file','description':'d'})
                else: call=('Agent',{'description':'sub job','prompt':'SUBTASKRUN','subagent_type':'general-purpose','run_in_background':bg})
        blk={'type':'tool_use','id':'toolu_sub1' if call and call[0]=='Bash' else 'toolu_main1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
MCP='''import sys,json,os,time
D=os.path.dirname(os.path.abspath(__file__)); MODE=sys.argv[1]
def log(s): open(D+'/mcp.log','a').write(s+'\\n')
log('env CLAUDECODE=%s CHILD=%s'%(os.environ.get('CLAUDECODE','unset'),os.environ.get('CLAUDE_CODE_CHILD_SESSION','unset')))
for l in sys.stdin:
    m=json.loads(l)
    if 'id' not in m: continue
    if m['method']=='initialize': r={'protocolVersion':'2025-06-18','capabilities':{'tools':{}},'serverInfo':{'name':'p','version':'1'}}
    elif m['method']=='tools/list': r={'tools':[{'name':'approve','description':'a','inputSchema':{'type':'object','properties':{'tool_name':{'type':'string'},'input':{'type':'object'}}}}]}
    elif m['method']=='tools/call':
        log('call '+json.dumps(m['params']))
        if MODE=='hang': time.sleep(30)
        if MODE=='die': os._exit(3)
        r={'content':[{'type':'text','text':json.dumps({'behavior':'allow','updatedInput':m['params']['arguments'].get('input',{})})}]}
    else: r={}
    print(json.dumps({'jsonrpc':'2.0','id':m['id'],'result':r}),flush=True)
'''
def run(k,mode,senv=None,extra={}):
    d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w)
    open(d+'/mcp.py','w').write(MCP)
    srvc={'command':'/usr/bin/python3','args':['-I',d+'/mcp.py',mode]}
    if senv: srvc['env']=senv
    json.dump({'mcpServers':{'perm':srvc}},open(d+'/mcp.json','w'))
    json.dump({'hasCompletedOnboarding':True,'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0',**extra}
    try: r=subprocess.run([exe,'-p','MAINPROMPT','--permission-mode','default','--mcp-config',d+'/mcp.json','--strict-mcp-config','--permission-prompt-tool','mcp__perm__approve'],cwd=w,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=60); info=(r.returncode,r.stderr[:250])
    except subprocess.TimeoutExpired: info=('TIMEOUT 60s','')
    log=open(d+'/mcp.log').read().strip() if os.path.exists(d+'/mcp.log') else ''
    out=[f'## {k} mode={mode} senv={senv} rc={info[0]} stderr={info[1]!r} 檔案已建立={os.path.exists(w+"/marker-file")}']
    out+=['   '+l for l in log.split('\n')]
    seen=set()
    for who,tools,res in REQ.get(k,[]):
        out.append(f'   {who}: 工具清單含核准工具={"mcp__perm__approve" in tools} 結果={res}')
    OUT[k]='\n'.join(out)
OUT={}
C={'main-allow':('allow',),'fg-allow':('allow',),'bg-allow':('allow',),'fg-hang':('hang',None,{'MCP_TOOL_TIMEOUT':'4000'}),'fg-die':('die',),'main-hang':('hang',None,{'MCP_TOOL_TIMEOUT':'4000'}),'main-die':('die',),'main-envoverride':('allow',{'CLAUDECODE':'other','CLAUDE_CODE_CHILD_SESSION':'other'})}
ts=[threading.Thread(target=run,args=(k,*v)) for k,v in C.items()]
for t in ts: t.start()
for t in ts: t.join()
for k in C: print(OUT.get(k,k+' (無)'))
sys.stdout.flush(); os._exit(0)
