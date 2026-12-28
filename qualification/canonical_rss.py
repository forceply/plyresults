#!/usr/bin/env python3
"""Linux peak process RSS for independent cold, full serialization lanes; not heap attribution."""
import argparse,json,os,resource,subprocess,sys
from pathlib import Path
if len(sys.argv)>1 and sys.argv[1]=='--child':
    lane,mode,*cmd=sys.argv[2:];p=subprocess.run(cmd,env={**os.environ,'PLYRESULTS_SINGLE_LANE':lane},capture_output=True,text=True,check=True);out=json.loads(p.stdout);out.update(mode=mode,peak_process_rss_kib=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss);print(json.dumps(out));sys.exit(0)
p=argparse.ArgumentParser();p.add_argument('--native',required=True);p.add_argument('--node-script',default='scripts/benchmark-canonical.mjs');p.add_argument('--xlsx',required=True);p.add_argument('--room',required=True);p.add_argument('--output',type=Path,required=True);a=p.parse_args();out=[]
for mode,f,labels in [('xlsx',a.xlsx,['legacy','canonical_lean','canonical_rich']),('room',a.room,['legacy','canonical_default','canonical_full_observations','canonical_selected_standings','canonical_rich'])]:
    for runtime,base in [('native',[a.native]),('wasm',['node',a.node_script])]:
        for lane in labels:
            if runtime=='wasm' and mode=='room' and lane=='legacy':continue
            d=json.loads(subprocess.check_output([sys.executable,__file__,'--child',lane,mode,*base,mode,f]));d['runtime']=runtime;out.append(d)
a.output.write_text(json.dumps(out,indent=2)+'\n')
