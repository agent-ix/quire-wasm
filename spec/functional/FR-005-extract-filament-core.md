---
id: FR-005
title: "Exported extractFilamentCore(request) → core data"
type: FR
---

# FR-005 — extractFilamentCore(request) → core data

## Description

The WASM module SHALL export `extractFilamentCore(request)`, with the
aliases `extractCoreData` and `extractCoreDataFromMarkdown`, which passes
`request` to `quire-rs::extract_filament_core` and returns its result as a
plain JS object. The request names the owning organization in `org`; the
binding supplies no default.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-005-AC-1 | A request with `org` returns core data whose `ix://` refs are qualified with that organization. | Test |
| FR-005-AC-2 | A request without `org` throws `JsError` naming `org`. | Test |

## Dependencies

- **Upstream**: [StR-001](../stakeholder/StR-001-byte-identical-preview.md) (implements), `quire-rs/FR-045` (wraps)
- **Downstream**: `tests/extract_validate.rs` core extraction coverage
