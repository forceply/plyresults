import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

// Scaffold artifact smoke only; this deliberately exercises no parser API.
const bytes = await readFile(new URL('../target/wasm32-unknown-unknown/release/plyresults.wasm', import.meta.url));
assert(WebAssembly.validate(bytes));
const { instance } = await WebAssembly.instantiate(bytes, {});
assert(instance instanceof WebAssembly.Instance);
console.log('Scaffold WASM compiled and instantiated; parser not yet implemented.');
