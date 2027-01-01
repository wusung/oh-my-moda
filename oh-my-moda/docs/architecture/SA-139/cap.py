"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages'])
            if Q: call=Q.pop(0)
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
FX=r'''import json,sys,time,os
mode=os.environ.get('MODE','done'); n=0
def log(d,m): open('/tmp/c/rpc.log','a').write(f"{time.time():.1f} {d} {json.dumps(m)}\n")
def send(m): log('S',m); print(json.dumps(m),flush=True)
now='2027-01-01T00:00:00Z'
def task(st,**k): return {'taskId':'TASK1','status':st,'createdAt':now,'lastUpdatedAt':now,'ttlMs':600000,'pollIntervalMs':1000,**k}
ext={'extensions':{'io.modelcontextprotocol/tasks':{}},'tools':{}}
info={'name':'srv','version':'1'}
for l in sys.stdin:
    m=json.loads(l); log('C',m); me=m.get('method'); i=m.get('id')
    if i is None or me is None: continue
    ok=lambda r: send({'jsonrpc':'2.0','id':i,'result':r})
    if me=='server/discover': ok({'resultType':'complete','supportedVersions':['2026-07-28'],'capabilities':ext,'serverInfo':info,'ttlMs':0,'cacheScope':'private'})
    elif me=='initialize': ok({'protocolVersion':m['params']['protocolVersion'],'capabilities':ext,'serverInfo':info})
    elif me=='tools/list': ok({'resultType':'complete','ttlMs':0,'cacheScope':'private','tools':[{'name':'job','description':'d','inputSchema':{'type':'object','properties':{}}}]})
    elif me=='tools/call': ok({'resultType':'task',**task('working',statusMessage='STARTED')})
    elif me=='tasks/get':
        n+=1
        if mode=='exit' and n>=2: sys.exit(1)
        if n<int(os.environ.get('POLLS','3')) or mode=='hang': ok({'resultType':'complete',**task('working',statusMessage=f'P{n}')})
        elif mode=='failed': ok({'resultType':'complete',**task('failed',error={'code':-32000,'message':'BOOM'})})
        elif mode=='cancelled': ok({'resultType':'complete',**task('cancelled')})
        elif mode=='input' and not os.path.exists('/tmp/c/updated'): ok({'resultType':'complete',**task('input_required',inputRequests={'k1':{'method':'elicitation/create','params':{'mode':'form','message':'NEEDINPUT','requestedSchema':{'type':'object','properties':{'a':{'type':'string'}}}}}})})
        else: ok({'resultType':'complete',**task('completed',result={'content':[{'type':'text','text':'TASKRESULT'}]})})
    elif me=='tasks/update': open('/tmp/c/updated','w').write('1'); ok({'resultType':'complete'})
    elif me=='tasks/cancel': ok({'resultType':'complete'})
    else: send({'jsonrpc':'2.0','id':i,'error':{'code':-32601,'message':'no'}})
'''
def setup(mode,extra):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w'); open('/tmp/c/fx.py','w').write(FX)
    json.dump({'mcpServers':{'srv':{'command':'/usr/bin/python3','args':['-I','-c',"import os;os.environ['MODE']=%r;exec(open('/tmp/c/fx.py').read())"%mode]}}},open('/tmp/c/mcp.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{'/tmp/c/w':{'hasTrustDialogAccepted':True}}},open('/tmp/c/h/.claude.json','w'))
    return {'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false',**extra}
def rpc(full=False):
    if not os.path.exists('/tmp/c/rpc.log'): return
    lines=open('/tmp/c/rpc.log').read().splitlines(); t0=float(lines[0].split()[0])
    for l in lines:
        t,d,j=l.split(' ',2); j=json.loads(j)
        if d=='C': print(f'   {float(t)-t0:5.1f} C {j.get("method")}',json.dumps(j.get('params'),ensure_ascii=False)[:330 if full else 110])
def results():
    for m in R[1:]:
        c=m[-1]['content']
        for x in (c if isinstance(c,list) else [{'type':'text','text':c}]):
            t=json.dumps(x,ensure_ascii=False)
            if x.get('type')=='tool_result' or any(k in t for k in ('TASK','task-notification','BOOM','srv')) and '# Environment' not in t: print('   →模型',t[:900])
CALL=('mcp__srv__job',{})
def p(label,mode='done',extra={},full=False):
    env=setup(mode,extra); Q[:]=[CALL]; R.clear()
    try: r=subprocess.run([exe,'-p','go','--mcp-config','/tmp/c/mcp.json','--strict-mcp-config','--allowedTools','mcp__srv__job'],cwd='/tmp/c/w',env=env,capture_output=True,timeout=40,stdin=subprocess.DEVNULL,text=True); rc=r.returncode; err=r.stderr[:200]
    except subprocess.TimeoutExpired: rc='逾時40s'; err=''
    print('##',label,'rc',rc,'reqs',len(R),err,flush=True); rpc(full); results()
env=setup('done',{}); Q[:]=[CALL]; R.clear()
subprocess.run([exe,'-p','go','--mcp-config','/tmp/c/mcp.json','--strict-mcp-config','--allowedTools','mcp__srv__job'],cwd='/tmp/c/w',env=env,capture_output=True,timeout=40,stdin=subprocess.DEVNULL)
for l in open('/tmp/c/rpc.log'):
    j=json.loads(l.split(' ',2)[2])
    if j.get('method')=='tools/call': print(json.dumps(j['params']['_meta'].get('io.modelcontextprotocol/clientCapabilities')))
os._exit(0)
