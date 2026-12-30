<p align="center">
  <img src="logo.png" alt="Quire" width="100%" />
</p>

# quire-wasm

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)
[![Quire](https://img.shields.io/badge/Quire-Specification%20Language-1F6FEB)](https://github.com/agent-ix/quire-spec-language)

WebAssembly bindings for [quire-rs](https://github.com/agent-ix/quire-rs) —
the parsing, extraction, and validation engine that powers the
Filament/Quire spec-artifact ecosystem.

**Purpose:** give `spec-editor` and other browser/Node consumers the
canonical parse/extract/validate pipeline so the editor agrees
byte-for-byte with the `quire` CLI and the Python reference parser.

> **No render surface.** The render/templating feature was removed from
> `quire-rs`. There is no `render` or `renderFromBlob`
> export; the module blob is `{ manifest, schemas }` (no `templates`).

## Public surface

```ts
import init, {
  parseDocument,
  extractFromBlob,
  validateFromBlob,
} from "@agent-ix/quire-wasm";

await init(); // load the .wasm

const doc = parseDocument(md);

// In-memory module blob (browser / --target web):
const moduleBlob = {
  manifest: "<raw manifest.yaml text>",
  schemas: { "schemas/fr-frontmatter.schema.json": "<schema json>" },
};
const recs = extractFromBlob("FR", moduleBlob, md);
validateFromBlob("FR", moduleBlob, { id: "FR-001", /* ... */ });
```

An archetype loads only when `schemas` holds every module file it names,
including its `data_schema` and the schemas that one references; otherwise
the call throws `unknown archetype`.

Numbers in returned objects are JavaScript numbers. An integer outside the
safe range throws.

`extractFilamentCore(request)` (aliases `extractCoreData`,
`extractCoreDataFromMarkdown`) requires `org`, the organization that owns the
repository, to qualify `ix://` refs.

### Two shapes

- **Module-blob** (`extractFromBlob`, `validateFromBlob`): pass an
  in-memory `{ manifest, schemas }` object — the filesystem-free path
  used by `--target web`. Builds an inline `Registry` via
  `quire_rs::Registry::from_inline_parts(manifest, schemas)`.
- **Filesystem-rooted** (`extract`, `validate_archetype`): pass a
  `moduleRoot` path string. These functions require a locally built
  `--target nodejs` package; the published npm package is built with
  `--target web`, where filesystem-rooted module paths are unsupported. Use
  the module-blob functions with the published package.

`parseDocument` is filesystem-free and works everywhere.

## Install

```bash
npm install @agent-ix/quire-wasm
```

## Build

```bash
make build       # wasm-pack build --target web --release  (browser)
make build-node  # wasm-pack build --target nodejs --release (Node)
make test        # wasm-pack test --node (extract/validate parity vs quire-rs)
make ci          # full local CI gate (fmt + lint + test + deny + audit)
```

`wasm-pack` is required: `cargo install wasm-pack`.

## License

MIT
