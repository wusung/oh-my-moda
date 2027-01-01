"""REQ-203：plan 模式 -p 帶 --permission-prompt-tool。"""
import json,os,sys,subprocess,threading,time
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; CALL={}; RES={}; SIDE={}; OUT={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); k=self.path.split('/')[1]; call=None
        if 'count_tokens' not in self.path:
            last=b['messages'][-1]['content']; allm=json.dumps(b['messages'])
            res=[c for m in b['messages'] if m['role']=='user' and isinstance(m['content'],list) for c in m['content'] if c.get('type')=='tool_result']
            if any(t.get('name')=='Write' for t in b.get('tools',[])):
                if res: RES[k]=(bool(res[-1].get('is_error')),str(res[-1].get('content'))[:230])
                else: call=CALL[k]
            else: SIDE[k]=SIDE.get(k,[])+[json.dumps(b.get('system'))[:60]]
        blk={'type':'tool_use','id':'toolu_1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        msg={'id':'m%d'%time.time_ns(),'type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}
        if not b.get('stream'):
            x=json.dumps(dict(msg,content=[dict(blk,input=call[1]) if call else {'type':'text','text':'ANSWER'}],stop_reason='end_turn')).encode(); ct='application/json'
        else:
            ev=[('message_start',{'message':msg}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
            x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode(); ct='text/event-stream'
        self.send_response(200); self.send_header('content-type',ct); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
MCP='''import sys,json
for l in sys.stdin:
    m=json.loads(l)
    if 'id' not in m: continue
    if m['method']=='initialize': r={'protocolVersion':'2025-06-18','capabilities':{'tools':{}},'serverInfo':{'name':'p','version':'1'}}
    elif m['method']=='tools/list': r={'tools':[{'name':'approve','description':'a','inputSchema':{'type':'object','properties':{}}}]}
    else:
        a=m['params']['arguments']; open(sys.argv[1],'a').write(a.get('tool_name','?')+chr(10))
        r={'content':[{'type':'text','text':json.dumps({'behavior':'allow','updatedInput':a.get('input',{})} if sys.argv[2]=='allow' else {'behavior':'deny','message':'NOPE'})}]}
    print(json.dumps({'jsonrpc':'2.0','id':m['id'],'result':r}),flush=True)
'''
T={'normal':'new.txt','git':'.git/hooks/pre-commit','claude':'.claude/settings.json','bashgit':None}
def run(mode,tool,target,auto):
    k=f'{mode}.{tool}.{target}.{auto}'; d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w+'/.claude'); os.makedirs(w+'/.git/hooks')
    subprocess.run(['git','init','-q',w],env={'HOME':h,'PATH':'/usr/bin'},check=True)
    CALL[k]=('Bash',{'command':'echo x > .git/hooks/pre-commit','description':'d'}) if target=='bashgit' else ('Write',{'file_path':w+'/'+T[target],'content':'x\n'})
    path=w+'/'+(T[target] or '.git/hooks/pre-commit')
    json.dump({} if auto=='auto' else {'useAutoModeDuringPlan':False},open(h+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    open(d+'/mcp.py','w').write(MCP)
    a=['--permission-mode',mode]
    if tool!='none': json.dump({'mcpServers':{'p':{'command':'/usr/bin/python3','args':['-I',d+'/mcp.py',d+'/asked',tool]}}},open(d+'/mcp.json','w')); a+=['--mcp-config',d+'/mcp.json','--strict-mcp-config','--permission-prompt-tool','mcp__p__approve']
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    r=subprocess.run([exe,'-p','go',*a],cwd=w,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=90)
    asked=open(d+'/asked').read().split() if os.path.exists(d+'/asked') else []
    OUT[k]='rc=%s 核准工具呼叫=%s 寫入=%s 旁路請求=%d 結果=%s'%(r.returncode,asked,os.path.exists(path),len(SIDE.get(k,[])),RES.get(k))
C=[('plan',t,g,au) for au in ('noauto','auto') for t in ('allow','deny','none') for g in T]+[('default',t,g,'noauto') for t in ('allow',) for g in T]
def go(c):
    try: run(*c)
    except Exception as e: OUT['.'.join(c)]='ERR %r'%e
for i in range(0,len(C),7):
    ts=[threading.Thread(target=go,args=(c,)) for c in C[i:i+7]]
    for t in ts: t.start()
    for t in ts: t.join()
for c in C: print(f'{c[0]:8} 工具={c[1]:5} {c[2]:8} {c[3]:6} | {OUT.get(".".join(c))}')
sys.stdout.flush(); os._exit(0)
