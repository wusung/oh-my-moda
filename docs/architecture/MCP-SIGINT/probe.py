"""回合中按 Ctrl+C：stdio MCP 伺服器收到什麼。bwrap 斷網、假 HOME、loopback stub、假金鑰。"""
import json,os,subprocess,sys,threading,time,shlex
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
CC,OMMD=sys.argv[1:3]; SEEN={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_GET(self): self.send_response(404); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers.get('content-length',0)) or 0) or b'{}')
        tag=self.path.split('/')[2]; names=[t.get('name') for t in b.get('tools',[])]
        last=([m for m in b.get('messages',[]) if m.get('role')!='system'] or [{}])[-1].get('content','')
        txt=last if isinstance(last,str) else json.dumps(last)
        isres='"tool_result"' in txt and 'GO-' not in txt
        call=None; hang=False
        if 'count_tokens' not in self.path and names:
            key=max(('GO-STREAM','GO-MCP','GO-BASH','GO-AGAIN'),key=lambda k:txt.rfind(k))
            if txt.rfind(key)>=0 and not isres:
                SEEN.setdefault(tag,[]).append(key)
                if key=='GO-STREAM': hang=True
                if key in ('GO-MCP','GO-AGAIN'):
                    n=next((n for n in names if n.startswith('mcp__srv')),None)
                    if n: call=(n,{'x':'slow' if key=='GO-MCP' else 'fast'})
                    else: SEEN[tag].append('NO-MCP-TOOL')
                if key=='GO-BASH': call=(next(n for n in names if n.lower()=='bash'),{'command':'sleep 8'})
            elif isres: SEEN.setdefault(tag,[]).append('RESULT '+txt[:200])
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('connection','close'); self.end_headers()
        def ev(e,**v): self.wfile.write(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n'.encode()); self.wfile.flush()
        try:
            ev('message_start',message={'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}})
            if hang:
                time.sleep(15)
            blk={'type':'tool_use','id':f't{time.monotonic_ns()}','name':call[0],'input':{}} if call else {'type':'text','text':''}
            ev('content_block_start',index=0,content_block=blk)
            ev('content_block_delta',index=0,delta={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'STUBOK'})
            ev('content_block_stop',index=0)
            ev('message_delta',delta={'stop_reason':'tool_use' if call else 'end_turn','stop_sequence':None},usage={'output_tokens':1})
            ev('message_stop')
        except OSError: SEEN.setdefault(tag,[]).append('CLIENT-CLOSED')
        self.close_connection=True
srv=ThreadingHTTPServer(('127.0.0.1',0),S); srv.daemon_threads=True; threading.Thread(target=srv.serve_forever,daemon=True).start()
MCP='''import json,os,signal,sys,threading,time
LOG,MODE=sys.argv[1:3]; T=time.time(); O=threading.Lock()
def log(*a):
    with open(LOG,'a') as f: f.write(f'{time.time()-T:6.1f} pid={os.getpid()} '+' '.join(map(str,a))+'\\n')
log('START pgrp',os.getpgrp(),'sid',os.getsid(0),'parent',os.getppid(),'parent_pgrp',os.getpgid(os.getppid()))
if MODE=='log':
    for s in (signal.SIGINT,signal.SIGTERM,signal.SIGHUP): signal.signal(s,lambda n,_: log('SIGNAL',signal.Signals(n).name))
else: signal.signal(signal.SIGINT,signal.SIG_DFL)
def send(i,r):
    with O: print(json.dumps({'jsonrpc':'2.0','id':i,'result':r}),flush=True)
def slow(i):
    time.sleep(8); log('slow call finished'); send(i,{'content':[{'type':'text','text':'slow-ok'}]})
for l in sys.stdin:
    m=json.loads(l); k=m.get('method')
    if k in ('tools/call','notifications/cancelled'): log(k,json.dumps(m.get('params'))[:150])
    if 'id' not in m: continue
    if k=='tools/call' and m['params']['arguments'].get('x')=='slow': threading.Thread(target=slow,args=(m['id'],),daemon=True).start(); continue
    send(m['id'],{'initialize':{'protocolVersion':m.get('params',{}).get('protocolVersion','2025-06-18'),'capabilities':{'tools':{}},'serverInfo':{'name':'srv','version':'1'}},'tools/list':{'tools':[{'name':'do','description':'d','inputSchema':{'type':'object','properties':{'x':{'type':'string'}}}}]},'tools/call':{'content':[{'type':'text','text':'fast-ok'}]}}.get(k,{}))
log('STDIN EOF')
'''
def run(who,exe,sc,mode):
    tag=f'{who}-{sc}-{mode}'; base=f'/tmp/{tag}'; h=base+'/h'; w=base+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w)
    mlog=base+'/mcp.log'; open(base+'/mcp.py','w').write(MCP)
    cfg=base+'/mcp.json'; json.dump({'mcpServers':{'srv':{'command':'/usr/bin/python3','args':['-u','-I',base+'/mcp.py',mlog,mode]}}},open(cfg,'w'))
    json.dump({'permissions':{'allow':['mcp__srv__do','Bash(sleep:*)']+(['bash(sleep:*)'] if who=='ommd' else [])}},open(h+'/.claude/settings.json','w'))
    key='sk-ant-fake-000000000000'; url=f'http://127.0.0.1:{srv.server_port}/t/{tag}'
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash'}
    if who=='cc':
        env.update(ANTHROPIC_BASE_URL=url,ANTHROPIC_API_KEY=key,CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC='1',DISABLE_AUTOUPDATER='1',CLAUDE_CODE_MAX_RETRIES='0',ENABLE_TOOL_SEARCH='false')
        json.dump({'hasCompletedOnboarding':True,'theme':'dark','customApiKeyResponses':{'approved':[key[-20:]],'rejected':[]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
        args=[exe,'--permission-mode','default','--mcp-config',cfg,'--strict-mcp-config']
    else:
        env.update(OMMD_BASE_URL=url,OMMD_API_KEY='sk-fake-000000000000',OMMD_MODEL='claude-sonnet-4-5',ENABLE_TOOL_SEARCH='false')
        args=[exe,'--mcp-config',cfg,'--strict-mcp-config','--debug-file',base+'/dbg']
    sock=base+'/t.sock'
    def tm(*a): return subprocess.run(['tmux','-u','-S',sock,'-f','/dev/null',*a],capture_output=True,text=True).stdout
    cmd='env -i '+' '.join(shlex.quote(f'{k}={v}') for k,v in env.items())+' '+shlex.join(args)+'; echo EXITED rc=$?; sleep 60'
    tm('new-session','-d','-x','120','-y','40','-c',w,cmd)
    out=[f'##### {tag}']
    def screen(): return '\n'.join(l for l in tm('capture-pane','-p').splitlines() if l.strip())
    def say(t): tm('send-keys','-l',t); time.sleep(.5); tm('send-keys','Enter')
    def mcp(): return open(mlog).read() if os.path.exists(mlog) else ''
    def alive():
        p=[l.split('pid=')[1].split()[0] for l in mcp().splitlines() if ' START ' in l]
        return [(x,os.path.exists(f'/proc/{x}') and open(f'/proc/{x}/stat').read().split(') ')[1][0]!='Z') for x in p]
    time.sleep(5); s=screen()
    if 'No, exit' in s: out.append('--- 信任畫面\n'+s); tm('send-keys','Down'); time.sleep(.3); tm('send-keys','Enter'); time.sleep(4)
    out.append('--- 啟動後\n'+screen()[-700:])
    say('GO-'+sc.upper()); time.sleep(4)
    out.append('--- Ctrl+C 前 server='+str(alive())+'\n'+screen()[-600:])
    tm('send-keys','C-c'); time.sleep(3)
    out.append('--- Ctrl+C 後 3 秒 server='+str(alive())+'\n'+screen()[-900:])
    time.sleep(8)
    say('GO-AGAIN'); time.sleep(6)
    out.append('--- 下一回合呼叫 MCP server='+str(alive())+'\n'+screen()[-1200:])
    out.append('--- MCP 伺服器紀錄\n'+mcp()); out.append('--- stub 看到 '+json.dumps(SEEN.get(tag),ensure_ascii=False))
    tm('kill-server')
    return '\n'.join(out)
for who,exe in (('ommd',OMMD),('cc',CC)):
    for sc,mode in (('stream','log'),('mcp','log'),('bash','log'),('stream','default'),('mcp','default'),('bash','default')):
        print(run(who,exe,sc,mode),flush=True)
os._exit(0)
