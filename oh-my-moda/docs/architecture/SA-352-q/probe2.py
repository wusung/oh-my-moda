"""SA-352 問 sa：Esc／逾時的取消通知、-p 不存在命令提醒字樣、缺選填參數。"""
import json,os,sys,subprocess,threading,time,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; REQ={}; OUT={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); k=self.path.split('/')[1]
        if 'count_tokens' not in self.path and b.get('tools'):
            REQ.setdefault(k,[]).append([m for m in b['messages']])
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':{'type':'text','text':''}}),('content_block_delta',{'index':0,'delta':{'type':'text_delta','text':'ANSWER'}}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
MCP='''import sys,json,time
log=open(sys.argv[1],'a'); t0=time.time()
for l in sys.stdin:
    m=json.loads(l)
    log.write(json.dumps({'t':round(time.time()-t0,1),'method':m.get('method'),'id':m.get('id'),'params':m.get('params') if m.get('method') in('prompts/get','notifications/cancelled') else None})+chr(10)); log.flush()
    if 'id' not in m or 'method' not in m: continue
    me=m['method']
    if me=='initialize': r={'protocolVersion':m['params']['protocolVersion'],'capabilities':{'prompts':{},'tools':{}},'serverInfo':{'name':'s','version':'1'}}
    elif me=='prompts/list': r={'prompts':[{'name':'opt','arguments':[{'name':'a'},{'name':'b'},{'name':'c'}]},{'name':'mix','arguments':[{'name':'a','required':True},{'name':'b'}]},{'name':'none'},{'name':'slow'}]}
    elif me=='prompts/get':
        if m['params']['name']=='slow': continue
        r={'messages':[{'role':'user','content':{'type':'text','text':'PROMPTBODY'}}]}
    elif me=='tools/list': r={'tools':[]}
    else: r={}
    print(json.dumps({'jsonrpc':'2.0','id':m['id'],'result':r}),flush=True)
'''
def setup(k):
    d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w)
    open(d+'/mcp.py','w').write(MCP); json.dump({'mcpServers':{'s':{'command':'/usr/bin/python3','args':['-I',d+'/mcp.py',d+'/log']}}},open(d+'/mcp.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
    return d,h,w,env,['--mcp-config',d+'/mcp.json','--strict-mcp-config']
def log(d): return [json.loads(l) for l in open(d+'/log')]
def pick(d): return [x for x in log(d) if x['method'] in('prompts/get','notifications/cancelled')]
def P(k,text):
    d,h,w,env,m=setup(k)
    r=subprocess.run([exe,'-p',text,*m],cwd=w,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=120)
    last=REQ.get(k,[[]])[-1]
    OUT[k]=['rc=%s stdout=%r stderr=%r'%(r.returncode,r.stdout[:200],r.stderr[:200]),'mcp=%s'%pick(d),'送模型相關區塊=%s'%json.dumps([(x['role'],c[:1500]) for x in last if x['role']!='assistant' for c in ([x['content']] if isinstance(x['content'],str) else [b.get('text','') for b in x['content']]) if 'nope' in c or 'zzz' in c or 'not a' in c.lower()[:300] or 'no command' in c.lower()],ensure_ascii=False)]
def E(k,key):
    d,h,w,env,m=setup(k)
    def tm(*a): return subprocess.run(['tmux','-S',d+'/tm',*a],capture_output=True,text=True).stdout
    tm('new-session','-d','-x','150','-y','45','-c',w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+[exe,*m])+'; sleep 100'); time.sleep(9)
    tm('send-keys','-l','/mcp__s__slow'); time.sleep(0.8); tm('send-keys','Enter'); time.sleep(4); tm('send-keys',key); time.sleep(5)
    OUT[k]=['mcp=%s'%pick(d),'模型請求=%d'%len(REQ.get(k,[])),'畫面=%s'%[l.strip()[:100] for l in tm('capture-pane','-p').splitlines() if l.strip()][-6:]]; tm('kill-server')
C={'opt-none':(P,'/mcp__s__opt'),'opt-one':(P,'/mcp__s__opt x'),'opt-two':(P,'/mcp__s__opt x y'),'opt-empty':(P,'/mcp__s__opt "" y'),'mix-one':(P,'/mcp__s__mix x'),'none':(P,'/mcp__s__none extra'),'unknown':(P,'/mcp__s__nope arg1'),'unknown-plain':(P,'/zzz-nothing hi'),'timeout':(P,'/mcp__s__slow'),'esc':(E,'Escape'),'ctrlc':(E,'C-c')}
def go(k):
    try: C[k][0](k,C[k][1])
    except Exception as e: OUT[k]=['ERR %r'%e]
C={k:v for k,v in C.items() if k.startswith('unknown')}
ts=[threading.Thread(target=go,args=(k,)) for k in C]
for t in ts: t.start(); time.sleep(0.3)
for t in ts: t.join()
for k in C: print('#####',k,repr(C[k][1])); print('\n'.join('   '+x for x in OUT.get(k,['(無)'])))
sys.stdout.flush(); os._exit(0)
