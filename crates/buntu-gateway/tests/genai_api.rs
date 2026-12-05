//! Tests d'intégration du point d'entrée natif Google GenAI (T3.19, FR-API-4) : requête au
//! format Gemini, cible OpenAI ou Anthropic, réponse toujours rendue au format Gemini.

use std::error::Error;
use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use buntu_core::config::{ConfigHandle, MapEnvironment, from_str};
use buntu_gateway::routes::genai::generate::parse_request;
use buntu_gateway::{GatewayState, Readiness, app_with_state};
use buntu_schema::{ContentPart, ResponseFormat, Role, ToolChoice};
use serde_json::{Value, json};

struct Running {
    address: SocketAddr,
    handle: tokio::task::JoinHandle<()>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

async fn spawn(router: Router) -> Result<Running, Box<dyn Error>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, router).await;
    });
    Ok(Running { address, handle })
}

async fn start(provider_kind: &str) -> Result<(Running, Running), Box<dyn Error>> {
    let mock = spawn(buntu_mock_provider::app()).await?;
    let config = from_str(
        &format!(
            r#"
[[providers]]
id = "upstream"
type = "{provider_kind}"
base_url = "http://{}"
keys = [{{ secret = "sk-test", weight = 1 }}]

[[routes]]
alias = "chat"
fallbacks = ["upstream/fake-model"]
"#,
            mock.address
        ),
        &MapEnvironment::default(),
    )?;
    let state = GatewayState::new(Readiness::new(true), ConfigHandle::new(config));
    let gateway = spawn(app_with_state(state)).await?;
    for _ in 0..100 {
        if reqwest::get(format!("http://{}/health", gateway.address))
            .await
            .map(|response| response.status().is_success())
            .unwrap_or(false)
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    Ok((mock, gateway))
}

fn url(gateway: &Running, model_and_action: &str) -> String {
    format!(
        "http://{}/genai/v1beta/models/{model_and_action}",
        gateway.address
    )
}

fn body() -> Value {
    json!({ "contents": [{ "role": "user", "parts": [{ "text": "bonjour" }] }] })
}

#[tokio::test]
async fn openai_target_is_rendered_as_gemini() -> Result<(), Box<dyn Error>> {
    let (_mock, gateway) = start("mock").await?;
    let response = reqwest::Client::new()
        .post(url(&gateway, "chat:generateContent"))
        .header("x-goog-api-key", "local")
        .json(&body())
        .send()
        .await?;

    assert_eq!(response.status(), 200);
    assert_eq!(
        response
            .headers()
            .get("x-buntu-provider")
            .and_then(|value| value.to_str().ok()),
        Some("upstream")
    );
    let body: Value = response.json().await?;
    let candidate = &body["candidates"][0];
    assert_eq!(candidate["content"]["role"], "model");
    assert!(
        candidate["content"]["parts"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("token"),
        "{body}"
    );
    assert_eq!(candidate["finishReason"], "STOP");
    // Le simulateur OpenAI renvoie prompt_tokens=2, completion_tokens=2.
    assert_eq!(body["usageMetadata"]["promptTokenCount"], 2);
    assert_eq!(body["usageMetadata"]["candidatesTokenCount"], 2);
    assert_eq!(body["usageMetadata"]["totalTokenCount"], 4);
    Ok(())
}

#[tokio::test]
async fn anthropic_target_is_rendered_as_gemini() -> Result<(), Box<dyn Error>> {
    let (_mock, gateway) = start("anthropic").await?;
    let response = reqwest::Client::new()
        .post(url(&gateway, "chat:generateContent"))
        .json(&body())
        .send()
        .await?;

    assert_eq!(response.status(), 200);
    let body: Value = response.json().await?;
    assert!(
        body["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("token")
    );
    assert_eq!(body["usageMetadata"]["promptTokenCount"], 10);
    assert_eq!(body["usageMetadata"]["candidatesTokenCount"], 2);
    Ok(())
}

#[tokio::test]
async fn provider_model_targets_keep_their_slash() -> Result<(), Box<dyn Error>> {
    // Le SDK préfixe le modèle par `models/` : `upstream/fake-model` devient deux segments.
    let (_mock, gateway) = start("mock").await?;
    let response = reqwest::Client::new()
        .post(url(&gateway, "upstream/fake-model:generateContent"))
        .json(&body())
        .send()
        .await?;
    assert_eq!(response.status(), 200);
    let body: Value = response.json().await?;
    assert!(body["candidates"][0]["content"]["parts"][0]["text"].is_string());
    Ok(())
}

#[tokio::test]
async fn v1_and_v1beta_paths_are_both_served() -> Result<(), Box<dyn Error>> {
    // Les SDK GenAI 3.x appellent `v1` par défaut ; `v1beta` reste utilisé ailleurs.
    let (_mock, gateway) = start("mock").await?;
    for version in ["v1", "v1beta"] {
        let response = reqwest::Client::new()
            .post(format!(
                "http://{}/genai/{version}/models/chat:generateContent",
                gateway.address
            ))
            .json(&body())
            .send()
            .await?;
        assert_eq!(response.status(), 200, "{version}");
    }
    Ok(())
}

#[tokio::test]
async fn stream_sends_partial_responses_then_finish_and_usage() -> Result<(), Box<dyn Error>> {
    let (_mock, gateway) = start("mock").await?;
    let response = reqwest::Client::new()
        .post(format!(
            "{}?alt=sse",
            url(&gateway, "chat:streamGenerateContent")
        ))
        .json(&body())
        .send()
        .await?;

    assert_eq!(response.status(), 200);
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    assert!(
        content_type.starts_with("text/event-stream"),
        "{content_type}"
    );
    let text = response.text().await?;
    let chunks: Vec<Value> = text
        .lines()
        .filter_map(|line| line.strip_prefix("data: "))
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    assert!(chunks.len() >= 2, "flux : {text}");
    let streamed: String = chunks
        .iter()
        .filter_map(|chunk| chunk["candidates"][0]["content"]["parts"][0]["text"].as_str())
        .collect();
    assert!(!streamed.trim().is_empty(), "flux : {text}");
    let last = chunks.last().ok_or("flux vide")?;
    assert_eq!(last["candidates"][0]["finishReason"], "STOP");
    assert!(
        last["usageMetadata"]["totalTokenCount"].is_number(),
        "{last}"
    );
    Ok(())
}

#[tokio::test]
async fn errors_use_the_google_format_with_the_buntu_code() -> Result<(), Box<dyn Error>> {
    let (_mock, gateway) = start("mock").await?;
    let response = reqwest::Client::new()
        .post(url(&gateway, "unknown-alias:generateContent"))
        .json(&body())
        .send()
        .await?;

    assert_eq!(response.status(), 400);
    assert_eq!(
        response
            .headers()
            .get("x-buntu-error-source")
            .and_then(|value| value.to_str().ok()),
        Some("client")
    );
    let body: Value = response.json().await?;
    assert_eq!(body["error"]["code"], 400);
    assert_eq!(body["error"]["status"], "INVALID_ARGUMENT");
    assert_eq!(body["error"]["details"][0]["reason"], "invalid_request");

    let missing = reqwest::Client::new()
        .post(url(&gateway, "chat:generateContent"))
        .json(&json!({}))
        .send()
        .await?;
    assert_eq!(missing.status(), 400);
    Ok(())
}

#[tokio::test]
async fn unknown_methods_answer_not_found() -> Result<(), Box<dyn Error>> {
    let (_mock, gateway) = start("mock").await?;
    for target in ["chat:countTokens", "chat"] {
        let response = reqwest::Client::new()
            .post(url(&gateway, target))
            .json(&body())
            .send()
            .await?;
        assert_eq!(response.status(), 404, "{target}");
        let body: Value = response.json().await?;
        assert_eq!(body["error"]["status"], "NOT_FOUND");
    }
    Ok(())
}

#[test]
fn request_translation_covers_system_tools_and_generation_config() -> Result<(), Box<dyn Error>> {
    let request = parse_request(
        "chat",
        false,
        &json!({
            "systemInstruction": { "parts": [{ "text": "Tu réponds en une phrase." }] },
            "contents": [
                { "role": "user", "parts": [{ "text": "Quel temps fait-il ?" }] },
                { "role": "model", "parts": [{ "functionCall": { "name": "meteo", "args": { "ville": "Dakar" } } }] },
                { "role": "user", "parts": [{ "functionResponse": { "name": "meteo", "response": { "temperature": 31 } } }] }
            ],
            "tools": [{ "functionDeclarations": [{ "name": "meteo", "description": "Météo", "parameters": { "type": "object" } }] }],
            "toolConfig": { "functionCallingConfig": { "mode": "ANY", "allowedFunctionNames": ["meteo"] } },
            "generationConfig": {
                "maxOutputTokens": 64,
                "temperature": 0.2,
                "topP": 0.9,
                "stopSequences": ["FIN"],
                "responseMimeType": "application/json"
            }
        }),
    )?;

    let roles: Vec<Role> = request
        .messages
        .iter()
        .map(|message| message.role)
        .collect();
    assert_eq!(
        roles,
        vec![Role::System, Role::User, Role::Assistant, Role::Tool]
    );
    assert!(matches!(
        &request.messages[2].content[0],
        ContentPart::ToolCall(call) if call.name == "meteo" && call.arguments["ville"] == "Dakar"
    ));
    assert!(matches!(
        &request.messages[3].content[0],
        ContentPart::ToolResult(result) if result.tool_call_id == "meteo" && result.content.contains("31")
    ));
    assert_eq!(request.tools.len(), 1);
    assert_eq!(request.tool_choice, ToolChoice::Named("meteo".to_owned()));
    assert_eq!(request.max_tokens, Some(64));
    assert_eq!(request.stop, vec!["FIN".to_owned()]);
    assert_eq!(request.response_format, Some(ResponseFormat::JsonObject));
    Ok(())
}
