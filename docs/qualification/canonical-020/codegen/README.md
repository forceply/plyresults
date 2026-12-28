# Bounded WASM-only codegen screen

Source exactly `1300edb0411aeb7e67951f344317a042ec020d2e`, no parser/core change. Native release stays `opt-level=s`. Published 0.1.0 npm package independently registry-SRI verified (SHA256 `54595910796ff9266e4a79fc8e1b37c343bc8d171a0f068e9eb615f7854c9425`, SRI `sha512-MYFQadQ1ThSmkHjApGOKDYmnSROJNWwh+oLQyCYEyx5HqrqzecgOjz4RH/J1RDe3Ue4tbhDQKdH54e2HLlAv6w==`). Stable 0.2 fallback package archived by exact rehearsal run 52401963199 (tgz SHA256 `7b53fd0e7e8fce166ba4ba017134ef9b94c27cbc966640262d7cba4d3caff4b6`). Current unified-s package uses same core as 1300edb. Candidate opt2/opt3 use identical locked dependencies, Rust 1.97.1, wasm-bindgen 0.2.131, LTO and single codegen unit; **only** WASM `CARGO_PROFILE_RELEASE_OPT_LEVEL` varied.

Motivation: 4c28cad hosted old API 41-row standings p95 guard missed twice (+15.0%, +11.6%), though median faster and outputs exact. Follow-up exact 1300edb hosted competitive 52406775833 passed all, including 41-row standings p95 ratio .917, with unchanged Rust/WASM (same compiler output ignoring embedded Cargo home paths). Thus no claim of a persistent runtime defect; this bounded screen tested whether direct codegen improvement provides more margin.

Randomized 6-arm independent process blocks: published baseline A and exact duplicate A/A B, stable 0.2 fallback, current unified-s, opt2 and opt3. Each process 12 warmups (first useful parse separately recorded), 15 timed samples. Five blocks for all six 41/500/5000 decode/standings cells; 11-block targeted repeats both 41 standings and 41 decode. All legacy raw output JSON SHA256s exact across every arm. Linux x64 Intel Xeon E5-1620 v2 @3.70GHz, Node 24.13.0. No benchmarking-specific runtime shortcuts, no changing guardrails. Peak process RSS in KiB reported per arm; raw p50/p95 and init/first timings in receipts. One source host, not a universal release qualification claim.

| Workflow | Unified-s p50 / p95 (ms) | opt2 p50 / p95 | opt3 p50 / p95 |
|---|---:|---:|---:|
| 41 decode | .939 /1.067 | .732 /1.378 | .629 /1.258 |
| 41 standings | 1.127 /1.832 | .776 /1.332 | .792 /1.474 |
| 500 decode | 8.163 /10.452 | 6.178 /6.788 | 5.934 /6.151 |
| 500 standings | 9.641 /10.898 | 6.973 /7.892 | 6.811 /7.181 |
| 5000 decode | 82.296 /97.097 | 60.110 /66.687 | 59.271 /64.846 |
| 5000 standings | 94.281 /109.308 | 69.451 /80.425 | 68.051 /83.304 |
| 41 decode repeat | .948 /1.382 | .666 /1.191 | .644 /1.054 |
| 41 standings repeat | 1.127 /1.805 | .882 /1.588 | .770 /1.342 |

Opt3 selected: wins 5/6 first-screen medians and 4/6 p95 vs opt2, both p50/p95 focused repeats, ~27–33% median reduction vs current unified-s across screen (small standings opt3 ~30%). The isolated initial 41 decode p95 rise relative to unified-s did not reproduce on focused repeat; exact A/A p95 variability and all raw observations are preserved. Compared to released baseline and stable fallback, opt3 medians faster all cells; initial 41 decode p95 1.258 vs fallback1.240 (~1.5%), focused repeat 1.054 vs fallback1.311. No RSS ratio exceeds 1.10 versus published baseline. Cold module init at roughly 5.5–5.8ms opt3 vs unified-s 5.9–6.3ms (published/previous smaller module 4.8–5.1ms); first useful 41 standings repeat 10.40ms vs unified-s13.55/fallback10.00, initial sample12.99 vs unified13.55; opt3 slightly higher gzipped size than opt2, but smaller raw code than s. Serious tradeoffs disclosed; hosted old-API guardrails remain mandatory.

Same compression tool (Python gzip level9): unified-s 1,036,986 B raw /282,640 B gzip, opt2 878,126 /298,725, opt3 891,348 /303,574; local official build script uses Node gzip so exact compressed numbers can differ, raw module fixed. Additional path remapping separately removes host-specific home prefixes; it is not part of this opt-level comparison or a parser speed improvement. Final remapped archive must pass independent exact host/package qualification.

Reproduction: unpack exact published/fallback/candidate archives or build candidate at pinned source with `CARGO_PROFILE_RELEASE_OPT_LEVEL=2/3 cargo build --locked --release --target wasm32-unknown-unknown --features wasm`, bindgen web output and same wrapper files. Map local module paths into a JSON file with arm order/labels as receipts; call `qualification/wasm_codegen_screen.py --modules-json /tmp/modules.json --corpus /tmp/synthetic --mode screen --report /tmp/screen.json`, then `--mode repeat` and `--mode repeat_decode`. Use original synthetic fixture generator; no network/provider data or private input. Existing hosted equal-work and independent native guards still run on final candidate.

## Selected opt3 remapped qualification

Official WASM build script pins `CARGO_PROFILE_RELEASE_OPT_LEVEL=3` only for the WASM child Cargo build; native profile remains `s`. Cargo registry paths map to `/cargo-home`, checkout paths to relative `.`, preserving meaningful dependency/relative source diagnostics without embedding local account paths. Prior exact 1300edb hosted/local WASM files differed only at 19 same-length Cargo-home path strings (`/home/runner/.cargo/` vs `/home/debian/.cargo/`); replacing those bytes produced exact bit-for-bit equality, not merely equivalent results. New local reproducibility check independently rebuilt against normal Cargo home and an alternate symlink path (mapped both logical and real paths), both resulting WASM **byte-identical** at 891,220 B raw /305,611 B (Node gzip level9), SHA256 `acaab0add6f5dacbde845bd8ede2c1e686f69b3f4953bbfd13c3e89c7464e51c`. Neither old home prefix nor alternate path appears in the binary; `/cargo-home/registry/...` remains. Raw build reports included. Full native/Node/Web legacy 58 + canonical 59 + foreign realm regression + 960 seeded subset result/error checks pass on the actual selected remapped module. Exact hosted release artifact parity still pending (same toolchain, independently built); no publication or registry substitution.

### Actual selected remapped module: canonical workloads

Re-ran the six original canonical timing workloads on the actual remapped opt3 module (21 rotated trials, same exact input and output SHA256/byte lengths as the prior s-profile canonical results across all lanes). Native remains unchanged. Every WASM median improved on this host:

| Full typed workflow | Prior s p50 | Remapped opt3 p50 | Remapped opt3 p95 |
|---|---:|---:|---:|
| 41-row XLSX legacy | 1.134 ms | 0.791 ms | 1.087 ms |
| 41-row XLSX lean canonical | 1.795 ms | 1.229 ms | 1.505 ms |
| 500-row XLSX lean canonical | 18.096 ms | 13.479 ms | 17.862 ms |
| 5000-row XLSX lean canonical | 183.077 ms | 126.785 ms | 134.513 ms |
| 64-player room selected standings | 1.901 ms | 1.396 ms | 1.996 ms |
| 512-player room selected standings | 14.837 ms | 11.317 ms | 12.152 ms |
| 2500-player room selected standings | 72.596 ms | 55.978 ms | 58.386 ms |
| 2500-player room full default derived views | 222.470 ms | 163.789 ms | 199.452 ms |
| 2500-player room full observations | 386.640 ms | 277.965 ms | 300.777 ms |
| 2500-player room rich original DTOs + observations | 550.834 ms | 394.528 ms | 438.814 ms |

Exact same selected contract comparison, separate from default/full/rich unequal work. All raw samples, output digests and initialization measurements in `remapped-canonical/`. Synthetic room input only; no provider fetch or claim actual live latency. Hosted final-head candidate performance guards remain required.
