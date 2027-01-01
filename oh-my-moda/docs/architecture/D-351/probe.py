"""批次第 5、6 題。"""
import json,os,sys,subprocess,threading,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; REQ={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None; k=self.path.split('/')[1]
        if 'count_tokens' not in self.path and b.get('tools'):
            users=[m for m in b['messages'] if m['role']=='user']; first=json.dumps(users[0]['content'])
            sub='SUBTASKRUN' in first and 'MAINPROMPT' not in first
            res=any(isinstance(m['content'],list) and any(c.get('type')=='tool_result' for c in m['content']) for m in users)
            REQ.setdefault(k,[]).append(('sub' if sub else 'main',b['model'],any(t['name']=='mcp__perm__approve' for t in b['tools'])))
            if k.startswith('fb') and sub and 'haiku' in b['model']:
                x=b'{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}'; self.send_response(529); self.send_header('content-type','application/json'); self.send_header('content-length',str(len(x))); self.send_header('x-should-retry','true'); self.send_header('retry-after','0'); self.end_headers(); self.wfile.write(x); return
            if not res and not sub: call=('Agent',{'description':'sub job','prompt':'SUBTASKRUN','subagent_type':'probe','run_in_background':False})
        blk={'type':'tool_use','id':'toolu_main1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(REQ.get(k,[]))}','type':'message','role':'assistant','model':'RESP:'+str(b.get('model')),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
MCP='''import sys,json
for l in sys.stdin:
    m=json.loads(l)
    if 'id' not in m: continue
    r={'protocolVersion':'2025-06-18','capabilities':{'tools':{}},'serverInfo':{'name':'p','version':'1'}} if m['method']=='initialize' else {'tools':[{'name':'approve','description':'a','inputSchema':{'type':'object','properties':{}}}]} if m['method']=='tools/list' else {'content':[{'type':'text','text':'{"behavior":"allow","updatedInput":{}}'}]}
    print(json.dumps({'jsonrpc':'2.0','id':m['id'],'result':r}),flush=True)
'''
def run(k,model,settings=None,args=(),mcp=None,extra={}):
    d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude/agents'); os.makedirs(w)
    open(h+'/.claude/agents/probe.md','w').write(f'---\nname: probe\ndescription: probe\nmodel: {model}\n---\nbody\n')
    if settings: json.dump(settings,open(h+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    a=['--output-format','stream-json','--verbose','--forward-subagent-text',*args]
    if mcp is not None:
        open(d+'/mcp.py','w').write(MCP); json.dump({'mcpServers':{'perm':{'command':'/usr/bin/python3','args':['-I',d+'/mcp.py']}}},open(d+'/mcp.json','w'))
        a+=['--mcp-config',d+'/mcp.json','--strict-mcp-config']+(['--permission-prompt-tool','mcp__perm__approve'] if mcp else [])
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'3',**extra}
    r=subprocess.run([exe,'-p','MAINPROMPT',*a],cwd=w,env=env,stdin=subprocess.DEVNULL,capture_output=True,text=True,timeout=90)
    ev=[]
    for l in r.stdout.splitlines():
        j=json.loads(l)
        if j.get('type')=='assistant': ev.append(('sub' if j.get('parent_tool_use_id') else 'main',j['message'].get('model')))
        if j.get('type')=='system' and j.get('subtype') not in ('init','thinking_tokens','hook_started','hook_response'): ev.append(('system',j.get('subtype')))
    OUT[k]=(r.returncode,r.stderr[:200],REQ.get(k,[]),ev)
OUT={}
C={'alias':dict(model='haiku'),'override':dict(model='haiku',settings={'modelOverrides':{'claude-haiku-4-5-20251001':'custom-haiku-id','claude-haiku-4-5':'custom-haiku-id','claude-haiku-5-5':'custom-haiku-id'}}),'fullid':dict(model='claude-sonnet-4-6'),'fb':dict(model='haiku',args=['--fallback-model','claude-sonnet-4-6']),'perm-with':dict(model='haiku',mcp=True),'perm-without':dict(model='haiku',mcp=False),'nots-with':dict(model='haiku',mcp=True,extra={'ENABLE_TOOL_SEARCH':'false'}),'nots-without':dict(model='haiku',mcp=False,extra={'ENABLE_TOOL_SEARCH':'false'})}
ts=[threading.Thread(target=run,args=(k,),kwargs=v) for k,v in C.items()]
for t in ts: t.start()
for t in ts: t.join()
for k in C:
    o=OUT.get(k)
    if not o: print(k,'(無)'); continue
    print(f'## {k} rc={o[0]} {o[1]!r}\n   請求(角色,model,含核准工具)={o[2]}\n   stream-json(角色,message.model)={o[3]}')
sys.stdout.flush(); os._exit(0)
