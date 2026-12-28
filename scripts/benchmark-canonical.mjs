import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { performance } from 'node:perf_hooks';
const [mode,file,iterations='21']=process.argv.slice(2);const bytes=readFileSync(file);const n=Number(iterations);
const cold=performance.now();const api=await import('../pkg/node.js');api.initSync();const init_ms=performance.now()-cold;
const lanes=mode==='room' ? [null,()=>api.parseExperimentalChessComRoom(bytes),()=>api.parseExperimentalChessComRoom(bytes,{retain_provider_details:true})] : [()=>api.parseXlsxAuto(bytes),()=>api.parseTournamentXlsx(bytes),()=>api.parseTournamentXlsx(bytes,undefined,{retain_provider_details:true})];
const result=[];const times=lanes.map(()=>[]);
for(let i=0;i<3;i++)for(let j=0;j<3;j++)lanes[(i+j)%3]?.();
for(let i=0;i<n;i++)for(let j=0;j<3;j++){const lane=(i+j)%3;if(!lanes[lane])continue;const t=performance.now();const out=lanes[lane]();times[lane].push(performance.now()-t);assert(out);}
for(let j=0;j<3;j++){if(!lanes[j])continue;const v=lanes[j]();const json=JSON.stringify(v);const sorted=[...times[j]].sort((a,b)=>a-b);result.push({lane:['legacy','canonical_lean','canonical_rich'][j],raw_ms:times[j],p50_ms:sorted[Math.floor((n-1)/2)],p95_ms:sorted[Math.ceil(n*.95)-1],json_bytes:Buffer.byteLength(json),output_sha256:createHash('sha256').update(json).digest('hex')});}
const lean=lanes[1](),rich=lanes[2]();if(mode==='room'){assert.deepStrictEqual(lean.views.map(x=>x.view),rich.views.map(x=>x.view));assert.deepStrictEqual(lean.observed_games,rich.observed_games);}else {assert.deepStrictEqual(lean.view,rich.view);assert.deepStrictEqual(rich.provider_details.sheet,lanes[0]());}
console.log(JSON.stringify({input_bytes:bytes.length,iterations:n,init_ms,timed:'WASM parse, Rust serde, JS JSON parse; rotated order; no WASM allocator or peak heap attribution',lanes:result}));
