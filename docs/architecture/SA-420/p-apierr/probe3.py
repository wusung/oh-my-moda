"""-p 背景回合的 result／num_turns／--max-turns。bwrap 斷網、loopback stub、假金鑰。"""
import json,os,socket,subprocess,sys,threading,time
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; R='/tmp/p'; C={}
open('/tmp/mcp.py','w').write('''import json,sys,time
for l in sys.stdin:
    m=json.loads(l)
    if 'id' not in m: continue
    k=m.get('method')
    if k=='initialize': r={'protocolVersion':m['params'].get('protocolVersion'),'capabilities':{'tools':{}},'serverInfo':{'name':'s','version':'1'}}
    elif k=='tools/list': r={'tools':[{'name':'slow','description':'slow','inputSchema':{'type':'object','properties':{}}}]}
    elif k=='tools/call': time.sleep(7); r={'content':[{'type':'text','text':'MCP-DONE'}]}
    else: r={}
    print(json.dumps({'jsonrpc':'2.0','id':m['id'],'result':r}),flush=True)
''')

T0=[0]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def send(self,x,t='text/event-stream',code=200):
        self.send_response(code); self.send_header('content-type',t); self.send_header('content-length',str(len(x))); self.send_header('x-should-retry','false'); self.end_headers(); self.wfile.write(x)
    def do_HEAD(self): self.send(b'','text/plain')
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length'])))
        if 'count_tokens' in self.path: return self.send(b'{"input_tokens":1}','application/json')
        first=json.dumps(b['messages'][0]); kid=None
        for k in C['kids']:
            if k in first and 'MAINGO' not in first: kid=k
        if kid:
            time.sleep(C['kids'][kid]); C['log'].append(f'{kid}-answered@{time.time()-T0[0]:.0f}s'); act=('text',kid+'-DONE')
        elif 'MAINGO' in first:
            n=C['mn']; C['mn']+=1
            C['notes'].append(json.dumps(b['messages']).count('<task-notification>'))
            act=C['main'][n] if n<len(C['main']) else ('text',f'T{n+1}')
            C['streams'].append(bool(b.get('stream')))
            if act[0] in ('cut','drop','sseerr'):
                C['log'].append(f'main-req{n+1}-{act[0]}@{time.time()-T0[0]:.0f}s'); self.close_connection=True
                if act[0]!='drop':
                    part=[('message_start',{'message':{'id':f'msg_c{n}','type':'message','role':'assistant','model':b['model'],'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'PARTIAL'}})]
                    if act[0]=='sseerr': part.append(('error',{'error':{'type':'overloaded_error','message':'boom'}}))
                    x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in part).encode()
                    self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x)+(0 if act[0]=='sseerr' else 5000))); self.end_headers(); self.wfile.write(x); self.wfile.flush(); time.sleep(0.5)
                try: self.connection.shutdown(socket.SHUT_RDWR)
                except OSError: pass
                return
            if act[0]=='err':
                C['log'].append(f'main-req{n+1}-HTTP{act[1]}@{time.time()-T0[0]:.0f}s')
                return self.send(json.dumps({'type':'error','error':{'type':'api_error','message':'boom'}}).encode(),'application/json',act[1])
        else: act=('text','side')
        uid=f'{C["mn"]}_{len(C["log"])}_{time.time_ns()%100000}'
        blocks=act[1] if act[0]=='multi' else [act]
        ev=[('message_start',{'message':{'id':'msg_'+uid,'type':'message','role':'assistant','model':b['model'],'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}})]
        for i,a in enumerate(blocks):
            blk={'type':'text','text':''} if a[0]=='text' else {'type':'tool_use','id':f'toolu_{uid}_{i}','name':a[1],'input':{}}
            d={'type':'text_delta','text':a[1]} if a[0]=='text' else {'type':'input_json_delta','partial_json':json.dumps(a[2])}
            ev+=[('content_block_start',{'index':i,'content_block':blk}),('content_block_delta',{'index':i,'delta':d}),('content_block_stop',{'index':i})]
        ev+=[('message_delta',{'delta':{'stop_reason':'tool_use' if blocks[0][0]=='tool' else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        try: self.send(''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode())
        except Exception: pass
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def run(tag,main,kids={},extra={},mcp=False,fmt='stream-json'):
    h=f'{R}/{tag}/h'; w=f'{R}/{tag}/w'; os.makedirs(w); os.makedirs(h+'/.claude')
    C.update(main=main,mn=0,notes=[],kids=kids,log=[],streams=[])
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false','CLAUDE_CODE_DISABLE_NONSTREAMING_FALLBACK':'1',**extra}
    a=[exe,'-p','MAINGO','--model','claude-opus-5-5','--output-format',fmt,'--allowedTools','Bash,mcp__s__slow']
    if fmt=='stream-json': a.append('--verbose')
    if mcp:
        json.dump({'mcpServers':{'s':{'command':'/usr/bin/python3','args':['-I','/tmp/mcp.py']}}},open(h+'/mcp.json','w')); a+=['--mcp-config',h+'/mcp.json','--strict-mcp-config']
    T0[0]=time.time(); q=subprocess.run(a,cwd=w,env=env,capture_output=True,text=True,timeout=60,stdin=subprocess.DEVNULL); el=time.time()-T0[0]
    out=q.stdout.strip()
    try: j=json.loads(out); items=j if isinstance(j,list) else [j]
    except Exception: items=[json.loads(l) for l in out.split('\n') if l.startswith('{')]
    res=[(x.get('subtype'),x.get('is_error'),(x.get('result') or '')[:40]) for x in items if x.get('type')=='result']
    tasks=[(x.get('subtype'),x.get('status')) for x in items if x.get('type')=='system' and str(x.get('subtype','')).startswith('task_') and x.get('subtype')!='task_progress']
    marker=os.path.exists(w+'/bgdone')
    print(f"{tag:22} rc={q.returncode} elapsed={el:.0f}s mainreqs={C['mn']} notes={C['notes']} log={C['log']} bashMarker={marker} streams={C['streams']}\n    results={res}\n    tasks={tasks}"+(f"\n    stderr={q.stderr.strip()[:200]!r}" if q.stderr.strip() else ''),flush=True)
def ag(n): return ('tool','Agent',{'description':n,'prompt':n,'subagent_type':'general-purpose','run_in_background':True})
BSH=('tool','Bash',{'command':'sleep 6; touch bgdone','run_in_background':True}); M=('tool','mcp__s__slow',{})
BGM={'CLAUDE_AUTO_BACKGROUND_TASKS':'1','CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS':'2000'}
K={'CHILDGO':6}
run('agent-ok',[ag('CHILDGO'),('text','T2')],K)
for k in ('cut','drop','sseerr'):
    E=(k,)
    run(f'nobg-{k}',[E])
    run(f'agent-turn1-{k}',[ag('CHILDGO'),E],K)
    run(f'mcp-turn1-{k}',[M,E],mcp=True,extra=BGM)
    run(f'bash-turn1-{k}',[BSH,E])
os._exit(0)
