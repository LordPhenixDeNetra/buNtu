//! Vérifie que `openapi.json` (commité) correspond à la spécification générée (T1.16).

use utoipa::OpenApi;

fn normalize(text: &str) -> String {
    text.lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Ce que les générateurs de clients exigent (openapi-generator refusait la spécification) :
/// une `description` par réponse (OpenAPI 3.1) et le jeton `Bearer` déclaré.
#[test]
fn openapi_is_usable_by_client_generators() {
    let spec = serde_json::to_value(buntu_gateway::admin::AdminApi::openapi()).unwrap_or_default();
    assert_eq!(spec["security"], serde_json::json!([{ "bearer": [] }]));
    assert_eq!(
        spec["components"]["securitySchemes"]["bearer"]["scheme"],
        "bearer"
    );
    let paths = spec["paths"].as_object().cloned().unwrap_or_default();
    assert!(!paths.is_empty());
    for (path, item) in &paths {
        for (method, operation) in item.as_object().into_iter().flatten() {
            assert!(
                operation["tags"]
                    .as_array()
                    .is_some_and(|tags| !tags.is_empty()),
                "{method} {path} : tag manquant"
            );
            for (status, response) in operation["responses"].as_object().into_iter().flatten() {
                assert!(
                    response["description"].is_string(),
                    "{method} {path} {status} : description manquante"
                );
            }
        }
    }
}

#[test]
fn openapi_json_is_up_to_date() {
    let generated = serde_json::to_string_pretty(&buntu_gateway::admin::AdminApi::openapi())
        .unwrap_or_default();
    let committed =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../openapi.json"));
    let committed = match committed {
        Ok(text) => text,
        Err(error) => panic!("openapi.json illisible : {error}"),
    };
    assert_eq!(
        normalize(&committed),
        normalize(&generated),
        "openapi.json est obsolète : relancez `cargo run -p buntu-gateway --example generate_openapi > openapi.json`"
    );
}
