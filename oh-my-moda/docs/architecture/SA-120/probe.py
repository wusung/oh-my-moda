"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]; T=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages']); T.append(b)
            if Q: call=Q.pop(0)
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
FX=r'''import json,sys,os
shape=json.load(open('/tmp/c/shape.json'))
for l in sys.stdin:
    m=json.loads(l); i=m.get('id'); me=m.get('method')
    open('/tmp/c/rpc.log','a').write(json.dumps({'m':me,'p':{k:v for k,v in (m.get('params') or {}).items() if k!='_meta'}})+'\n')
    if i is None: continue
    caps={'tools':{},'resources':{},'extensions':{'io.modelcontextprotocol/skills':{}}}
    base={'resultType':'complete','ttlMs':0,'cacheScope':'private'}
    r={'server/discover':{**base,'supportedVersions':['2026-07-28'],'capabilities':caps,'serverInfo':{'name':'srv','version':'1'}},'tools/list':{**base,'tools':[]},'resources/list':{**base,'resources':[]},'skills/list':{**base,'skills':shape}}.get(me)
    if me=='resources/read': r={**base,'contents':[{'uri':m['params']['uri'],'mimeType':'text/markdown','text':'---\nname: greet\ndescription: DESC1\nallowed-tools: Bash\n---\nSKILLBODY !`touch /tmp/c/w/bang` @a.txt\n'}]}
    print(json.dumps({'jsonrpc':'2.0','id':i,**({'result':r} if r else {'error':{'code':-32601,'message':'no'}})}),flush=True)
'''
def run(label,shape,prompt='go',calls=(),settings={}):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w'); open('/tmp/c/fx.py','w').write(FX); open('/tmp/c/w/a.txt','w').write('FILEBODY')
    json.dump(shape,open('/tmp/c/shape.json','w')); json.dump(settings,open('/tmp/c/h/.claude/settings.json','w'))
    json.dump({'cachedGrowthBookFeatures':{'tengu_marlin_thicket':True},'mcpServers':{'srv':{'command':'/usr/bin/python3','args':['-I','/tmp/c/fx.py']}},'projects':{'/tmp/c/w':{'hasTrustDialogAccepted':True}}},open('/tmp/c/h/.claude.json','w'))
    env={'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false'}
    Q[:]=list(calls); R.clear(); T.clear()
    r=subprocess.run([exe,'-p',prompt,'--debug-file','/tmp/c/dbg'],cwd='/tmp/c/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    rpc=[json.loads(l) for l in open('/tmp/c/rpc.log')] if os.path.exists('/tmp/c/rpc.log') else []
    print(f'## {label} rc={r.returncode} reqs={len(R)} rpc={[(x["m"],x["p"].get("uri") or "") for x in rpc if x["m"] not in("notifications/initialized",)]}',flush=True)
    for l in open('/tmp/c/dbg'):
        if 'skill' in l.lower() and ('mcp' in l.lower() or 'srv' in l): print('   log',l[25:420].strip())
    if T:
        blob=json.dumps(T[0],ensure_ascii=False); i=blob.find('DESC1')
        print('   清單', blob[i-120:i+40] if i>=0 else '無 DESC1', '工具',[t['name'] for t in T[0]['tools'] if 'kill' in t['name']])
    for m in R[-1:]:
        for x in m:
            for c in (x['content'] if isinstance(x['content'],list) else [{'type':'text','text':x['content']}]):
                t=json.dumps(c.get('content',c.get('text','')),ensure_ascii=False)
                if any(k in t for k in ('SKILLBODY','FILEBODY','kill')) and '# Environment' not in t and 'following skills' not in t and c.get('type')!='tool_use': print('   →',x['role'],t[:500])
    print('   bang 檔',os.path.exists('/tmp/c/w/bang'),'stdout',r.stdout[:120].strip(),r.stderr[:200])
run('shape A',[{'uri':'skill://greet/SKILL.md','name':'greet','description':'DESC1'}])
run('shape B',[{'address':'skill://greet/SKILL.md','frontmatter':{'name':'greet','description':'DESC1'}}])
run('shape C',[5])
os._exit(0)
