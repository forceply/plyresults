#!/usr/bin/env python3
"""Compare only authorized local captured XLSX/HTML manifests; report aggregate counts, never rows/IDs."""
import argparse, collections, hashlib, json, subprocess
from urllib.parse import urlsplit, parse_qs
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('--source',type=Path,required=True);p.add_argument('--candidate',required=True);p.add_argument('--baseline',required=True);p.add_argument('--aggregate',type=Path,required=True);a=p.parse_args()
entries=json.loads((a.source/'capture_index.json').read_text()); counts=collections.Counter(); rejected=collections.Counter(); checks=0; zero_language_references=0

def run(binary, *args): return json.loads(subprocess.check_output([binary,*map(str,args)],stderr=subprocess.DEVNULL))
def check(actual,expected,label):
    global checks
    if actual!=expected: raise SystemExit('canonical parity failed: '+label)
    checks+=1
def fact(v): return {'state':'missing'} if v is None else {'state':'value','value':v}
def get(c,key):return c.get(key,{'state':'missing'})
def raw(f): return f['value']['raw'] if f['state']=='value' else None
def check_round(c,r,i):
    check(c['order'],i,'round order');check(get(c,'identifier'),fact(r.get('round')),'round identity');check(get(c,'label'),fact(r.get('label')),'round label');check(get(c['scheduled'],'date'),fact(r.get('date')),'date');check(get(c['scheduled'],'time'),fact(r.get('time')),'time')
def check_participant(c,r,prefix=''):
    for key,source in [('name','name'),('provider_id','start_no'),('title','title'),('federation','federation'),('rating','rating'),('fide_id','fide_id'),('club_or_city','club_or_city')]:
        if prefix+source in r:check(get(c,key),fact(r[prefix+source]),'participant '+key)
def check_view(view,t,kind):
    if kind in ('starting_list','standings'):
        check(len(view['rows']),len(t['rows']),'row count');check(len(view['columns']),len(t['columns']),'columns count')
        for c,r in zip(view['columns'],t['columns']):
            check(c['key'],r['key'],'column key');check(c['label'],r['label'],'column label');check(get(c,'meaning'),fact(get(r,'meaning')),'column meaning')
        for c,r in zip(view['rows'],t['rows']):
            check_participant(c['participant'],r);check([raw(x) for x in c['values']],r['values'],'column raw values')
            if kind=='standings':
                check(get(c,'rank'),fact(get(r,'rank')),'rank');check(c['rank_shared'],r['rank_shared'],'rank tie');check(raw(get(c,'game_points')),r['game_points'],'game points');check(raw(get(c,'match_points')),r['match_points'],'match points')
    elif kind=='round_schedule':
        check(len(view['rounds']),len(t['entries']),'round count')
        for i,(c,r) in enumerate(zip(view['rounds'],t['entries'])):check_round(c,r,i)
    elif kind=='player_history':
        check(len(view['entries']),len(t['rows']),'history count');check(get(view['subject'],'name'),fact(t['player_name']),'history subject')
        for i,(c,r) in enumerate(zip(view['entries'],t['rows'])):
            g=c['game'];check(get(c['round'],'identifier'),fact(r['round']),'history round');check(c['round']['order'],i,'history order');check(get(g,'board'),fact(get(r,'board')),'history board');check(g['status'],r['status'],'history status');check(get(g,'result'),fact(get(r,'result')),'history result')
            if r['opponent_name'] is not None:check_participant(g['second']['participant']['value'],r,'opponent_')
    else:
        check(len(view['rounds']),len(t['rounds']),'round count')
        for i,(c,r) in enumerate(zip(view['rounds'],t['rounds'])):
            check_round(c['round'],r,i); rows=c['games'] if kind=='individual_pairings' else c['matches'];check(len(rows),len(r['rows']),'pairing count')
            for cg,rg in zip(rows,r['rows']):
                check(cg['status'],rg['status'],'pairing status');check(get(cg,'result'),fact(get(rg,'result')),'pairing result');check(get(cg,'board' if kind=='individual_pairings' else 'table'),fact(rg['board'] or None),'board/table')
                if kind=='individual_pairings':
                    check_participant(cg['first']['participant']['value'],rg,'white_')
                    if rg['black_name'] is not None:check_participant(cg['second']['participant']['value'],rg,'black_')
                else:
                    check(get(cg['first']['participant']['value'],'name'),fact(rg['white_team']),'home team');check(get(cg['first'],'raw_label'),fact(rg['white_team_raw']),'raw home team');check(get(cg['second'],'raw_label'),fact(rg['black_team_raw']),'raw away team');check(raw(get(cg,'first_match_points')),rg['white_mp'],'home match points');check(raw(get(cg,'second_match_points')),rg['black_mp'],'away match points');check(len(cg['games']),len(rg['boards']),'board count')
                    for cb,rb in zip(cg['games'],rg['boards']):
                        check(get(cb,'board'),fact(rb['board'] or None),'team board');check(cb['status'],rb['status'],'board status');check(get(cb,'result'),fact(get(rb,'result')),'board result');check_participant(cb['first']['participant']['value'],rb,'home_');
                        if rb['away_name']:check_participant(cb['second']['participant']['value'],rb,'away_')
for e in entries:
    ident=e['id'];assert Path(ident).name==ident and ident not in ('.','..')
    f=a.source/(ident+'.xlsx');h=a.source/(ident+'.html');assert hashlib.sha256(f.read_bytes()).hexdigest()==e['xlsx_sha256'];assert hashlib.sha256(h.read_bytes()).hexdigest()==e['html_sha256']
    prior=run(a.baseline,'auto',f); legacy=run(a.candidate,'auto',f);check(legacy,prior,'immutable legacy DTO');assert prior['ok'];kind=prior['value']['table_kind']
    if int(e['lan'])==0:
        assert parse_qs(urlsplit(e['xlsx_url']).query).get('lan')==['0'] and e['xlsx_status']==200 and e['xlsx_is_zip']
        assert parse_qs(urlsplit(e['html_url']).query).get('lan')==['0'] and e['html_status']==200
        zero_language_references+=1
    ref={'tnr':str(e['tnr']),'art':int(e['art']),'round':int(e['rd']) if e['rd'] else None,'language':int(e['lan'])};ctx={'reference':ref,'retain_provider_details':True};rich=run(a.candidate,'canonical',f,kind,json.dumps(ctx))
    if not rich['ok']:
        rejected[rich['error']['detail']]+=1;ctx.pop('reference');rich=run(a.candidate,'canonical',f,kind,json.dumps(ctx))
    assert rich['ok'],'canonical rich failed';ctx['retain_provider_details']=False;lean=run(a.candidate,'canonical',f,kind,json.dumps(ctx));assert lean['ok'],'canonical lean failed'
    r,l=rich['value'],lean['value'];check(r['provider_details']['sheet'],prior['value'],'exact provider extension');check(l['provider_details'],None,'default omitted extension')
    for field in ('view','source','metadata','warnings'):check(r[field],l[field],'lean/rich '+field)
    check_view(l['view'],prior['value']['table'],kind);counts[kind]+=1
report={'captured_xlsx':len(entries),'manifest_xlsx_and_html_hashes_matched':len(entries),'canonical_exact_legacy_extension':len(entries),'canonical_lean_rich_exact':len(entries),'canonical_semantic_assertions':checks,'covered_shapes':dict(counts),'caller_reference_rejected_then_unassociated_local':dict(rejected),'verified_lan_zero_capture_pairs':zero_language_references,'private_rows_or_payload_exported':False}
a.aggregate.write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))
