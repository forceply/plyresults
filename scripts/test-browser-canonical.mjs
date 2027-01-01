// Public synthetic fixtures only; serve exact packaged Web WASM in real browser realms.
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import * as nodeApi from '../pkg/node.js';
import {generateRoomScaleFixtures} from './generate-room-scale-fixtures.mjs';
import {catalogueCases} from './catalogue-cases.mjs';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const pw=await import(pathToFileURL(process.env.PLAYWRIGHT_MODULE).href);
const specimens=[
 ...catalogueCases.map(c=>({file:"generated/catalogue-"+c.name+".json",catalogue:true,data:c.data,limits:c.limits})),
 {file:'fixtures/admitted/team-standings-annotated.xlsx',kind:'standings'},
 {file:'fixtures/admitted/individual-pairings-art2.xlsx',kind:'individual_pairings'},
 {file:'fixtures/admitted/individual-standings-time-control-de.xlsx',kind:'standings'},
 {file:'fixtures/admitted/individual-standings-time-control-ambiguous.xlsx',kind:'standings'},
 {file:'fixtures/admitted/individual-unpaired-art2.xlsx',kind:'individual_pairings'},
 {file:'fixtures/admitted/round-schedule-art14.xlsx',kind:'round_schedule'},
 {file:'generated/nonplayed-award.json',room:true,data:{room:{name:'Synthetic',eventType:'swiss',scoring:'1-1/2'},rounds:[{id:1,slug:'1'}],games:[{id:1,roundId:1,white:{id:1,name:'A',title:' '},black:{id:2,name:'B',title:''},termination:'Unplayed',result:'0-1'},{id:2,roundId:1,white:{id:3,name:'C'},black:{id:4,name:'D'},termination:'Unplayed',result:'1/2-1/2'}]}},

 ...JSON.parse(readFileSync(path.join(root,'fixtures/room/manifest.json'))).fixtures.map(e=>({file:'fixtures/room/'+e.name,room:true})),
 ...generateRoomScaleFixtures().map(e=>({file:'generated/'+e.label+'.json',room:true, data:e.data})),
 {file:'fixtures/room/partial-conflicts.json',partial:'room'},
 {file:'fixtures/room/partial-conflicts.json',partial:'resolved_round'},
];
const capture=fn=>{try{return {ok:true,value:fn()}}catch(e){return {ok:false,error:e.toJSON()}}};
const generated=new Map(specimens.filter(s=>s.data).map(s=>[s.file,Buffer.from(JSON.stringify(s.data))]));
const expected=specimens.map(s=>{const bytes=generated.get(s.file)??readFileSync(path.join(root,s.file));return capture(()=>s.catalogue?nodeApi.classifyChessComCatalogue(bytes,s.limits):s.partial?nodeApi.parsePartialChessComRoom(bytes,undefined,s.partial):s.room?nodeApi.parseExperimentalChessComRoom(bytes):nodeApi.parseTournamentXlsx(bytes,s.kind));});
const paths=new Set(['pkg/web.js','pkg/core.js','pkg/plyresults_bg.js','pkg/plyresults_bg.wasm',...specimens.map(s=>s.file)]);
const server=createServer((req,res)=>{const name=req.url.slice(1);if(!name){res.setHeader('content-type','text/html');res.end('<!doctype html><title>PlyResults synthetic browser qualification</title>');return;}if(!paths.has(name)){res.statusCode=404;res.end();return;}res.setHeader('content-type',name.endsWith('.js')?'text/javascript':name.endsWith('.wasm')?'application/wasm':'application/octet-stream');res.end(generated.get(name)??readFileSync(path.join(root,name)));});
await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(0,'127.0.0.1',resolve)});const base=`http://127.0.0.1:${server.address().port}/`;
try{for(const engine of ['chromium','firefox','webkit']){
 const browser=await pw[engine].launch({headless:true});try{
  const context=await browser.newContext();await context.route('**/*',route=>route.request().url().startsWith(base)?route.continue():route.abort());
  const page=await context.newPage();await page.goto(base);
  const actual=await page.evaluate(async specimens=>{
    const api=await import('/pkg/web.js');await api.init();const outputs=[];
    const frame=document.createElement('iframe');document.body.append(frame);const foreignWindow=frame.contentWindow;
    for(const s of specimens){
      const bytes=new Uint8Array(await (await fetch('/'+s.file)).arrayBuffer());const foreign=foreignWindow.Uint8Array.from(bytes);
      const call=(input)=>{try{return {ok:true,value:s.catalogue?api.classifyChessComCatalogue(input,s.limits):s.partial?api.parsePartialChessComRoom(input,undefined,s.partial):s.room?api.parseExperimentalChessComRoom(input):api.parseTournamentXlsx(input,s.kind)}}catch(e){return {ok:false,error:e.toJSON()}}};
      const normal=call(bytes),fromBuffer=call(foreign.buffer),fromView=call(foreign);
      if(JSON.stringify(normal)!==JSON.stringify(fromBuffer)||JSON.stringify(normal)!==JSON.stringify(fromView))throw new Error('foreign realm parity');
      outputs.push(normal);
    }
    let spoofRejected=false;try{api.parseTournamentXlsx({[Symbol.toStringTag]:'ArrayBuffer'})}catch(e){spoofRejected=e.detail==='invalid_bytes_input'}
    const clockCases=[['chess_com','180'],['chess_com','180+2'],['chess_com','40/5400:1800+30'],['chess_com','4294967296'],['chess_results','90 Minuten + 30 Sekunden'],['chess_results','3+2'],['chess_results',null],['lichess','180']];
    return {outputs,support:api.providerSupport(),capabilities:api.chesscomRoomCapabilities(),clocks:clockCases.map(([p,r])=>api.normalizeTimeControl(r,p)),spoofRejected};
  },specimens.map(({data,...s})=>s));
  assert.deepStrictEqual(actual.outputs,expected,engine);assert.deepStrictEqual(actual.support,nodeApi.providerSupport());assert.deepStrictEqual(actual.capabilities,nodeApi.chesscomRoomCapabilities());assert.deepStrictEqual(actual.clocks,[[ "chess_com","180"],["chess_com","180+2"],["chess_com","40/5400:1800+30"],["chess_com","4294967296"],["chess_results","90 Minuten + 30 Sekunden"],["chess_results","3+2"],["chess_results",null],["lichess","180"]].map(([p,r])=>nodeApi.normalizeTimeControl(r,p)));assert.equal(actual.spoofRejected,true);console.log(`PASS ${engine}: ${specimens.length} exact canonical result/error cases and support metadata`);
 }finally{await browser.close();}
}}finally{await new Promise(resolve=>server.close(resolve));}
