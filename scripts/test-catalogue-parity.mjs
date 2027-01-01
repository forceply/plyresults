import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import * as node from '../pkg/node.js';
import * as web from '../pkg/web.js';
import {catalogueCases} from './catalogue-cases.mjs';
const root=path.resolve(path.dirname(fileURLToPath(import.meta.url)),'..');
const target=process.env.CARGO_TARGET_DIR?path.resolve(root,process.env.CARGO_TARGET_DIR):path.join(root,'target');
const bin=path.join(target,'debug','examples',process.platform==='win32'?'native_oracle_cli.exe':'native_oracle_cli');
execFileSync('cargo',['build','--locked','--features','room-json','--example','native_oracle_cli'],{cwd:root,stdio:'inherit'});
web.initSync(readFileSync(path.join(root,'pkg/plyresults_bg.wasm')));
const capture=fn=>{try{return{ok:true,value:fn()}}catch(e){return{ok:false,error:e.toJSON()}}};
for(const c of catalogueCases){
 const bytes=Buffer.from(JSON.stringify(c.data));
 const native=JSON.parse(execFileSync(bin,['catalogue',JSON.stringify(c.limits??{})],{input:bytes,encoding:'utf8'}));
 for(const api of [node,web])assert.deepStrictEqual(capture(()=>api.classifyChessComCatalogue(bytes,c.limits)),native,c.name);
 if(c.error){assert.equal(native.ok,false);assert.equal(native.error.code,c.error);}
 else{assert.equal(native.ok,true);assert.equal(native.value.kind,c.kind);if(c.competition)assert.equal(native.value.identity.competition,c.competition);}
}
console.log(`PASS ${catalogueCases.length} catalogue cases; native/Node/Web exact result and error parity`);
