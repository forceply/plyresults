// Local file-only parity for independently authorized captures. No fetches,
// raw payload output or player identities in error messages.
import assert from 'node:assert/strict';
import {readFileSync,statSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import * as node from '../pkg/node.js';
import * as web from '../pkg/web.js';
const [native,...files]=process.argv.slice(2);
if(!native||!files.length)throw Error('Usage: node real_chesscom_wasm.mjs NATIVE_CLI AUTHORIZED_FILE...');
web.initSync(readFileSync(new URL('../pkg/plyresults_bg.wasm',import.meta.url)));
const context={include_observations:true};
for(const [index,file] of files.entries()){
 try{
  assert(statSync(file).isFile()&&statSync(file).size<=8*1024*1024);
  const bytes=readFileSync(file);
  assert(bytes.length<=8*1024*1024);
  const reference=JSON.parse(execFileSync(native,['canonical_room',file,JSON.stringify(context)],{encoding:'utf8',maxBuffer:48*1024*1024,stderr:'ignore'}));
  assert(reference.ok);
  assert.deepStrictEqual(node.parseExperimentalChessComRoom(bytes,context),reference.value);
  assert.deepStrictEqual(web.parseExperimentalChessComRoom(bytes,context),reference.value);
  const a=node.parsePartialChessComRoom(bytes),b=web.parsePartialChessComRoom(bytes);
  assert.deepStrictEqual(a,b);assert.equal(a.accepted_occurrences+a.quarantined.length,a.observed.games.length);
  console.log(JSON.stringify({index,sha256:createHash('sha256').update(bytes).digest('hex'),bytes:bytes.length,native_node_web_exact:true,partial_node_web_exact:true}));
 }catch(e){console.error(JSON.stringify({index,ok:false,error_class:e.name}));process.exitCode=1;break;}
}
