//! WASM parity tests: parseDocument / extractFromBlob / validateFromBlob
//! against the canonical quire-rs engine.
//!
//! The render/templating feature was removed from quire-rs, so there is no
//! `render`/`renderFromBlob` surface to test.
//! The module blob is now `{ manifest, schemas }` (no templates map),
//! matching the render-free `Registry::from_inline_parts(manifest,
//! schemas)` signature.
//!
//! Runs under `wasm-pack test --node` (Node target — real fs, no
//! browser polyfill needed).

#![cfg(target_arch = "wasm32")]

use serde_json::json;
use wasm_bindgen::JsValue;
use wasm_bindgen_test::*;

// Build-time-baked ISO module fixture. `include_str!` resolves on the
// host (where the filesystem exists), so the resulting wasm-pack test
// runs against the sibling spec-artifacts-iso module without needing
// any FS syscall at runtime — proving the FR-013 wasm amendment.
const ISO_MANIFEST: &str =
    include_str!("../../spec-artifacts-iso/spec_artifacts_iso/manifest.yaml");
/// `(blob key, contents)` for each named file of the ISO module's `schemas/`.
macro_rules! iso_schemas {
    ($($file:literal),+ $(,)?) => {
        [$((
            concat!("schemas/", $file),
            include_str!(concat!("../../spec-artifacts-iso/spec_artifacts_iso/schemas/", $file)),
        )),+]
    };
}

/// Build the render-free ISO module blob: `{ manifest, schemas }`. The FR
/// archetype loads only when its frontmatter schema, its data schema and every
/// schema those reference are in the blob.
fn iso_blob() -> JsValue {
    use serde::Serialize as _;
    let schemas: std::collections::BTreeMap<&str, &str> = iso_schemas![
        "fr-frontmatter.schema.json",
        "AcceptanceCriterion.json",
        "AcceptanceCriterionId.json",
        "ArtifactStatus.json",
        "Cardinality.json",
        "Constraint.json",
        "ConstraintId.json",
        "EdgeVerb.json",
        "ExternalSource.json",
        "FR.json",
        "FRId.json",
        "IxTarget.json",
        "LineNumber.json",
        "NonEmptyText.json",
        "ObjectTypeName.json",
        "Provenance.json",
        "Relationship.json",
        "Rfc3339Timestamp.json",
        "Section.json",
        "Sha256Digest.json",
        "TestCaseRef.json",
        "Verification.json",
    ]
    .into();
    let blob = json!({
        "manifest": ISO_MANIFEST,
        "schemas": schemas,
    });
    blob.serialize(&serializer()).expect("blob to JsValue")
}

/// Use `json_compatible()` so nested objects become real JS objects
/// (the default `Serializer` emits ES6 `Map`s, which our `from_value`
/// struct deserializer rejects).
fn serializer() -> serde_wasm_bindgen::Serializer {
    serde_wasm_bindgen::Serializer::json_compatible()
}

#[wasm_bindgen_test]
fn validate_from_blob_accepts_valid_fr() {
    // FR-004-AC-1: a well-formed FR context passes the schema bound in
    // the inline ISO module blob.
    use serde::Serialize as _;
    let data = json!({
        "id": "FR-099",
        "title": "Performance benchmark sample",
        "type": "FR",
        "object": "core/scheduler",
        "description": "Auto-generated benchmark target.",
        "relationships": [
            {
                "target": "ix://agent-ix/filament-core-service/FR-035",
                "type": "implements",
                "cardinality": "1..1"
            }
        ]
    });
    let js_data: JsValue = data.serialize(&serializer()).unwrap();
    quire_wasm::validate_from_blob("FR", iso_blob(), js_data).expect("valid FR should pass");
}

#[wasm_bindgen_test]
fn validate_from_blob_rejects_missing_required() {
    // FR-004-AC-2: a context missing a required field throws.
    use serde::Serialize as _;
    let manifest = "name: vm\nartifact_types:\n- name: req\n  frontmatter_schema_ref: s/r.json\n";
    let schema = r#"{"type":"object","required":["id"],"properties":{"id":{"type":"string"}}}"#;
    let blob = json!({
        "manifest": manifest,
        "schemas": { "s/r.json": schema },
    });
    let js_blob: JsValue = blob.serialize(&serializer()).unwrap();
    let data: JsValue = json!({}).serialize(&serializer()).unwrap();
    let err = quire_wasm::validate_from_blob("req", js_blob, data);
    assert!(err.is_err(), "expected validation failure for missing 'id'");
}

#[wasm_bindgen_test]
fn extract_from_blob_yields_records() {
    // FR-003-AC-2: run an archetype body-extraction DSL over a document
    // via the inline blob path; the result carries records/diagnostics.
    use serde::Serialize as _;
    let manifest = concat!(
        "name: em\n",
        "artifact_types:\n",
        "- name: note\n",
        "  frontmatter_schema_ref: s/n.json\n",
        "  body_extraction:\n",
        "    yield_pattern:\n",
        "      match:\n",
        "        body:\n",
        "          from: section_body\n",
        "          after_heading: Body\n",
        "          required: true\n",
    );
    let schema = r#"{"type":"object","required":["id"],"properties":{"id":{"type":"string"}}}"#;
    let blob = json!({
        "manifest": manifest,
        "schemas": { "s/n.json": schema },
    });
    let js_blob: JsValue = blob.serialize(&serializer()).unwrap();
    let doc = "---\nid: N-1\n---\n\n## Body\n\nhello.\n";
    let out = quire_wasm::extract_from_blob("note", js_blob, doc).expect("extract ok");
    let value: serde_json::Value = serde_wasm_bindgen::from_value(out).unwrap();
    assert!(value.get("records").is_some(), "missing records: {value}");
    assert!(
        value.get("diagnostics").is_some(),
        "missing diagnostics: {value}"
    );
}

#[wasm_bindgen_test]
fn parse_document_roundtrip() {
    let md = "---\nid: FR-099\n---\n\n# Heading\n\nbody.\n";
    let v = quire_wasm::parse_document(md).expect("parse ok");
    let value: serde_json::Value = serde_wasm_bindgen::from_value(v).unwrap();
    assert!(
        value.get("sections").is_some(),
        "missing sections in parse output"
    );
}

#[wasm_bindgen_test]
fn extract_filament_core_returns_core_data_shape() {
    // FR-005-AC-1: refs are qualified with the request's organization.
    use serde::Serialize as _;
    let request = json!({
        "projectId": "project",
        "documentId": "doc-domain",
        "artifactId": "artifact-domain",
        "relPath": "spec/Domain.md",
        "repoName": "filament-ide",
        "org": "acme",
        "markdown": "---\nid: DOM-001\ntitle: Payments\ntype: FR\nobject: domain\ndepends_on:\n  - FR-001\n---\n\n# Payments\n",
        "objectTypes": [{
            "name": "domain",
            "schema": {"type": "object", "additionalProperties": true},
            "allowedLinks": {},
            "bodyExtraction": null,
            "hasPlugin": false,
            "moduleId": null
        }]
    });
    let js_request: JsValue = request.serialize(&serializer()).unwrap();
    let out = quire_wasm::extract_filament_core(js_request).expect("extract core ok");
    let value: serde_json::Value = serde_wasm_bindgen::from_value(out).unwrap();
    assert_eq!(value["documentId"], "doc-domain");
    assert_eq!(value["artifactId"], "artifact-domain");
    assert_eq!(value["objectTypes"][0]["name"], "domain");
    assert_eq!(value["nodes"][0]["objectType"], "domain");
    assert_eq!(value["nodes"][0]["ref"], "ix://acme/filament-ide/Domain");
    assert_eq!(
        value["edges"][0]["targetRef"],
        "ix://acme/filament-ide/FR-001"
    );
}

/// Read `value[key][..]` as the JS values a caller sees, without a serde
/// round trip that would hide the runtime type.
fn get(value: &JsValue, path: &[&str]) -> JsValue {
    path.iter().fold(value.clone(), |v, key| {
        js_sys::Reflect::get(&v, &JsValue::from_str(key)).expect("property")
    })
}

#[wasm_bindgen_test]
fn output_numbers_are_js_numbers() {
    // FR-002-AC-4: frontmatter and section numbers arrive as JS numbers.
    let md = "---\nid: FR-099\npriority: 3\nratio: 1.5\n---\n\n# Heading\n";
    let out = quire_wasm::parse_document(md).expect("parse ok");
    assert_eq!(get(&out, &["frontmatter", "priority"]).as_f64(), Some(3.0));
    assert_eq!(get(&out, &["frontmatter", "ratio"]).as_f64(), Some(1.5));
    assert_eq!(get(&out, &["sections", "0", "level"]).as_f64(), Some(1.0));
}

#[wasm_bindgen_test]
fn unsafe_integer_throws() {
    // FR-002-AC-4: an integer JavaScript cannot hold exactly is refused.
    // The last two are beyond 64 bits, one of each sign.
    for big in [
        "9007199254740993",
        "-9007199254740993",
        "18446744073709551616",
        "-9223372036854775809",
    ] {
        let md = format!("---\nbig: {big}\n---\n");
        assert!(quire_wasm::parse_document(&md).is_err(), "{big}");
    }
}

#[wasm_bindgen_test]
fn extract_filament_core_requires_org() {
    // FR-005-AC-2: the binding supplies no default organization.
    use serde::Serialize as _;
    let request = json!({
        "projectId": "project",
        "documentId": "doc",
        "relPath": "spec/FR-001.md",
        "repoName": "repo",
        "markdown": "# Body\n"
    });
    let js_request: JsValue = request.serialize(&serializer()).unwrap();
    let err = quire_wasm::extract_filament_core(js_request).expect_err("org is required");
    let message = get(&err.into(), &["message"]).as_string().unwrap();
    assert!(message.contains("`org`"), "{message}");
}
