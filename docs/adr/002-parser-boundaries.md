# ADR-002: Pure bounded parsing and provider boundaries

Status: planned design, awaiting qualification.

The core decodes bytes and interprets typed tournament records; it has no network, cache, UI, persistence, authentication or implicit current time. Optional provider helpers may build validated canonical references and classify response metadata; host-specific fetch/cache is a separate opt-in adapter with explicit URL allowlist, redirect and resource policies. A consumer may use local files or its own fetch implementation. Untrusted ZIP/XML processing must impose progressive bounds before allocation and decompression; no external entities, macros, executable formulas, path extraction or silent data fabrication. Never cache malformed responses as valid.
