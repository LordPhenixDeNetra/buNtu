//! Point d'entrée natif Google GenAI (T3.19, FR-API-4) :
//! `POST /genai/{v1,v1beta}/models/{model}:generateContent` et
//! `POST /genai/{v1,v1beta}/models/{model}:streamGenerateContent?alt=sse`.
//!
//! Les SDK officiels Google GenAI fonctionnent en réglant seulement leur URL de base sur
//! `http://<buntu>/genai` : ils y ajoutent `/<version>/models/<modèle>:<action>`. La version par
//! défaut des SDK 3.x est `v1` (constaté le 2026-12-05) ; `v1beta` reste accepté, même format. Le modèle est un
//! alias de route ou une cible `fournisseur/modèle` ; la requête est routée vers n'importe quel
//! fournisseur et la réponse est toujours rendue au format Gemini.
//!
//! Références officielles consultées le 2026-12-05 :
//! - `generateContent` : <https://ai.google.dev/api/generate-content>
//! - Appels de fonctions : <https://ai.google.dev/gemini-api/docs/function-calling>
//! - Flux : <https://ai.google.dev/gemini-api/docs/streaming>
//! - Erreurs : <https://ai.google.dev/gemini-api/docs/troubleshooting>
//! - SDK Python (construction des URL) : <https://github.com/googleapis/python-genai>
//!
//! L'en-tête `x-goog-api-key` du client porte la clé virtuelle (gouvernance) ; il n'est jamais
//! transmis au fournisseur, qui reçoit la clé configurée.

use std::collections::BTreeMap;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response as AxumResponse};
use buntu_core::context::RequestContext;
use buntu_core::routing;
use buntu_core::timeouts::{TimedExecutor, Timeouts};
use buntu_providers::provider::StreamState;
use buntu_schema::{
    ContentPart, GatewayError, ImageDetail, ImageSource, Message, Request, ResponseFormat, Role,
    StopReason, StreamEvent, Tool, ToolCall, ToolChoice, ToolResult, Usage,
};
use bytes::Bytes;
use serde_json::{Map, Value, json};

use crate::executor::HttpExecutor;
use crate::routes::{Journal, sse_response};
use crate::state::GatewayState;

/// `{*target}` = `<modèle>:<action>` ; le modèle peut contenir `/` (`fournisseur/modèle`).
pub async fn generate(
    State(state): State<GatewayState>,
    Path(target): Path<String>,
    Json(body): Json<Value>,
) -> AxumResponse {
    let Some((model, action)) = target.rsplit_once(':') else {
        return not_found(&target);
    };
    let stream = match action {
        "generateContent" => false,
        "streamGenerateContent" => true,
        _ => return not_found(&target),
    };
    let model = model.trim_start_matches("models/").to_owned();
    let journal = Journal::start(&state, &json!({ "model": model }));
    match run(&state, &model, stream, &body, &journal).await {
        Ok(response) => response,
        Err(error) => {
            journal.failure(None, &error);
            google_error(&error)
        }
    }
}

async fn run(
    state: &GatewayState,
    model: &str,
    stream: bool,
    body: &Value,
    journal: &Journal,
) -> Result<AxumResponse, GatewayError> {
    let request = parse_request(model, stream, body)?;
    let config = state.config.snapshot();
    let targets = routing::resolve(
        &config,
        &request.model,
        routing::required_capabilities(&request),
    )?;
    let executor = HttpExecutor::from_state(state);
    let timeouts = executor.timeouts_for(&request.model);

    if request.stream {
        return stream_response(&executor, &targets, &request, journal, timeouts).await;
    }

    let routed = state
        .fallback
        .execute(
            &targets,
            &TimedExecutor::new(&executor, timeouts),
            &RequestContext::new(journal.id.clone()),
            &request,
        )
        .await?;
    journal.success(
        &routed.provider,
        &routed.model,
        routed.attempts,
        &routed.response.usage,
    );
    let mut response = Json(to_gemini(&routed.response)).into_response();
    crate::routes::add_routed_headers(
        &mut response,
        &routed.provider,
        &routed.model,
        routed.attempts,
    );
    Ok(response)
}

// ---------------------------------------------------------------------------------------------
// Requête : Gemini -> canonique
// ---------------------------------------------------------------------------------------------

/// Traduit un `GenerateContentRequest` (JSON camelCase) en requête canonique.
pub fn parse_request(model: &str, stream: bool, body: &Value) -> Result<Request, GatewayError> {
    if model.is_empty() {
        return Err(invalid("missing model in the URL"));
    }
    let mut messages = Vec::new();

    let system = texts(
        body.get("systemInstruction")
            .and_then(|value| value.get("parts")),
    );
    if !system.is_empty() {
        messages.push(message(
            Role::System,
            vec![ContentPart::Text { text: system }],
        ));
    }

    let contents = body
        .get("contents")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("`contents` is required"))?;
    for content in contents {
        let role = match content.get("role").and_then(Value::as_str) {
            None | Some("user") => Role::User,
            Some("model") => Role::Assistant,
            Some("function") | Some("tool") => Role::Tool,
            other => return Err(invalid(format!("unknown Gemini role: {other:?}"))),
        };
        let parts = content
            .get("parts")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("`contents[].parts` is required"))?;
        // Les réponses de fonction forment un message `tool` à part, comme dans le canonique.
        let mut regular = Vec::new();
        let mut results = Vec::new();
        for part in parts {
            match parse_part(part)? {
                ContentPart::ToolResult(result) => results.push(ContentPart::ToolResult(result)),
                other => regular.push(other),
            }
        }
        if !regular.is_empty() {
            messages.push(message(role, regular));
        }
        if !results.is_empty() {
            messages.push(message(Role::Tool, results));
        }
    }

    let mut tools = Vec::new();
    for group in body
        .get("tools")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let declarations = group
            .get("functionDeclarations")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        for declaration in declarations {
            tools.push(Tool {
                name: string(declaration.get("name"))
                    .ok_or_else(|| invalid("function declaration without `name`"))?,
                description: string(declaration.get("description")),
                parameters: declaration
                    .get("parameters")
                    .or_else(|| declaration.get("parametersJsonSchema"))
                    .cloned()
                    .unwrap_or_else(|| json!({ "type": "object", "properties": {} })),
                extra: Map::new(),
            });
        }
    }

    let generation = body.get("generationConfig").cloned().unwrap_or(Value::Null);
    let schema = generation
        .get("responseSchema")
        .or_else(|| generation.get("responseJsonSchema"))
        .cloned();
    let response_format = match (
        generation.get("responseMimeType").and_then(Value::as_str),
        schema,
    ) {
        (_, Some(schema)) => Some(ResponseFormat::JsonSchema {
            name: "response".to_owned(),
            schema,
        }),
        (Some("application/json"), None) => Some(ResponseFormat::JsonObject),
        _ => None,
    };

    Ok(Request {
        model: model.to_owned(),
        messages,
        tools,
        tool_choice: parse_tool_choice(body.get("toolConfig"))?,
        max_tokens: generation
            .get("maxOutputTokens")
            .and_then(Value::as_u64)
            .map(|value| u32::try_from(value).unwrap_or(u32::MAX)),
        temperature: generation
            .get("temperature")
            .and_then(Value::as_f64)
            .map(|value| value as f32),
        top_p: generation
            .get("topP")
            .and_then(Value::as_f64)
            .map(|value| value as f32),
        stop: generation
            .get("stopSequences")
            .and_then(Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        stream,
        response_format,
        extra: Map::new(),
    })
}

fn parse_part(part: &Value) -> Result<ContentPart, GatewayError> {
    if let Some(text) = part.get("text").and_then(Value::as_str) {
        if part.get("thought").and_then(Value::as_bool) == Some(true) {
            return Ok(ContentPart::Reasoning {
                text: text.to_owned(),
                signature: string(part.get("thoughtSignature")),
            });
        }
        return Ok(ContentPart::Text {
            text: text.to_owned(),
        });
    }
    if let Some(inline) = part.get("inlineData") {
        return Ok(ContentPart::Image {
            source: ImageSource::Base64 {
                media_type: string(inline.get("mimeType")).unwrap_or_default(),
                data: string(inline.get("data")).unwrap_or_default(),
            },
            detail: ImageDetail::Auto,
        });
    }
    if let Some(file) = part.get("fileData") {
        return Ok(ContentPart::Image {
            source: ImageSource::Url {
                url: string(file.get("fileUri")).unwrap_or_default(),
            },
            detail: ImageDetail::Auto,
        });
    }
    if let Some(call) = part.get("functionCall") {
        let name = string(call.get("name")).unwrap_or_default();
        return Ok(ContentPart::ToolCall(ToolCall {
            // Gemini n'impose pas d'identifiant : le nom sert de corrélation (comme le
            // traducteur sortant, docs/providers/gemini.md).
            id: string(call.get("id")).unwrap_or_else(|| name.clone()),
            name,
            arguments: call.get("args").cloned().unwrap_or_else(|| json!({})),
        }));
    }
    if let Some(response) = part.get("functionResponse") {
        let name = string(response.get("name")).unwrap_or_default();
        let content = response.get("response").cloned().unwrap_or(Value::Null);
        return Ok(ContentPart::ToolResult(ToolResult {
            tool_call_id: string(response.get("id")).unwrap_or(name),
            content: match content {
                Value::String(text) => text,
                other => other.to_string(),
            },
            is_error: false,
        }));
    }
    Err(invalid(format!("unsupported Gemini part: {part}")))
}

fn parse_tool_choice(config: Option<&Value>) -> Result<ToolChoice, GatewayError> {
    let Some(calling) = config.and_then(|value| value.get("functionCallingConfig")) else {
        return Ok(ToolChoice::Auto);
    };
    let allowed: Vec<&str> = calling
        .get("allowedFunctionNames")
        .and_then(Value::as_array)
        .map(|names| names.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    match calling.get("mode").and_then(Value::as_str) {
        None | Some("AUTO") | Some("MODE_UNSPECIFIED") | Some("VALIDATED") => Ok(ToolChoice::Auto),
        Some("NONE") => Ok(ToolChoice::None),
        Some("ANY") => Ok(match allowed.as_slice() {
            [name] => ToolChoice::Named((*name).to_owned()),
            _ => ToolChoice::Required,
        }),
        Some(other) => Err(invalid(format!(
            "unknown Gemini function calling mode: {other}"
        ))),
    }
}

// ---------------------------------------------------------------------------------------------
// Réponse : canonique -> Gemini
// ---------------------------------------------------------------------------------------------

/// Rend une réponse canonique au format `GenerateContentResponse`.
pub fn to_gemini(response: &buntu_schema::Response) -> Value {
    let mut parts = Vec::new();
    if let Some(choice) = response.choices.first() {
        for part in &choice.message.content {
            if let Some(value) = gemini_part(part) {
                parts.push(value);
            }
        }
    }
    let mut candidate = json!({
        "content": { "role": "model", "parts": parts },
        "index": 0,
    });
    if let Some(reason) = &response.stop_reason {
        candidate["finishReason"] = json!(finish_reason(reason));
    }
    json!({
        "candidates": [candidate],
        "usageMetadata": usage_metadata(&response.usage),
        "modelVersion": response.model,
        "responseId": response.id,
    })
}

fn gemini_part(part: &ContentPart) -> Option<Value> {
    match part {
        ContentPart::Text { text } => Some(json!({ "text": text })),
        ContentPart::Refusal { refusal } => Some(json!({ "text": refusal })),
        ContentPart::Reasoning { text, .. } => Some(json!({ "text": text, "thought": true })),
        ContentPart::ToolCall(call) => Some(json!({
            "functionCall": { "id": call.id, "name": call.name, "args": call.arguments },
        })),
        ContentPart::Image {
            source: ImageSource::Base64 { media_type, data },
            ..
        } => Some(json!({ "inlineData": { "mimeType": media_type, "data": data } })),
        _ => None,
    }
}

/// Raisons d'arrêt Gemini (`FinishReason`) ; un appel d'outil s'arrête sur `STOP` chez Gemini.
fn finish_reason(reason: &StopReason) -> &'static str {
    match reason {
        StopReason::EndTurn | StopReason::StopSequence | StopReason::ToolCalls => "STOP",
        StopReason::MaxTokens => "MAX_TOKENS",
        StopReason::ContentFilter | StopReason::Refusal => "SAFETY",
        StopReason::Pause | StopReason::Other(_) => "OTHER",
    }
}

fn usage_metadata(usage: &Usage) -> Value {
    json!({
        "promptTokenCount": usage.input_tokens,
        "candidatesTokenCount": usage.output_tokens,
        "totalTokenCount": usage.input_tokens.saturating_add(usage.output_tokens),
        "cachedContentTokenCount": usage.cached_input_tokens,
        "thoughtsTokenCount": usage.reasoning_tokens,
    })
}

// ---------------------------------------------------------------------------------------------
// Flux : chaque `data:` est un `GenerateContentResponse` partiel
// ---------------------------------------------------------------------------------------------

async fn stream_response(
    executor: &HttpExecutor,
    targets: &[routing::Target],
    request: &Request,
    journal: &Journal,
    timeouts: Timeouts,
) -> Result<AxumResponse, GatewayError> {
    let opened = executor
        .open_first_stream(targets, request, timeouts)
        .await?;
    let (provider, target, mut chunks) = (opened.provider, opened.target, opened.chunks);
    let id = journal.id.clone();
    let model = target.model.clone();
    let journal = journal.clone();
    let logged = target.clone();

    let stream = async_stream::stream! {
        let mut stream_state = StreamState::new();
        let mut usage = Usage::default();
        let mut stop: Option<StopReason> = None;
        let mut failed = None;
        // Gemini envoie un appel de fonction en une fois : les fragments sont rassemblés.
        let mut calls: BTreeMap<u32, (String, String, String)> = BTreeMap::new();

        while let Some(next) = chunks.next().await {
            let events = match next.and_then(|data| provider.parse_stream_chunk(&mut stream_state, data)) {
                Ok(events) => events,
                Err(error) => {
                    yield Ok::<Bytes, std::convert::Infallible>(sse(&error_body(&error)));
                    failed = Some(error);
                    break;
                }
            };
            for event in events {
                match event {
                    StreamEvent::ContentDelta { part, .. } => {
                        if let Some(value) = gemini_part(&part) {
                            yield Ok(sse(&chunk(&id, &model, vec![value], None, None)));
                        }
                    }
                    StreamEvent::ToolCallDelta { index, id: call_id, name, arguments_delta } => {
                        let entry = calls.entry(index).or_default();
                        if let Some(value) = call_id {
                            entry.0 = value;
                        }
                        if let Some(value) = name {
                            entry.1 = value;
                        }
                        if let Some(value) = arguments_delta {
                            entry.2.push_str(&value);
                        }
                    }
                    StreamEvent::Usage { usage: counted } => usage = counted,
                    StreamEvent::Stop { reason } => stop = Some(reason),
                    StreamEvent::Start { .. } | StreamEvent::Done => {}
                }
            }
        }

        if failed.is_none() {
            let parts = calls
                .into_values()
                .map(|(call_id, name, arguments)| {
                    let args = serde_json::from_str::<Value>(&arguments).unwrap_or_else(|_| json!({}));
                    json!({ "functionCall": { "id": call_id, "name": name, "args": args } })
                })
                .collect();
            let reason = finish_reason(stop.as_ref().unwrap_or(&StopReason::EndTurn));
            yield Ok(sse(&chunk(&id, &model, parts, Some(reason), Some(&usage))));
        }
        match failed {
            Some(error) => journal.failure(Some(&logged), &error),
            None => journal.success(&logged.provider, &logged.model, 1, &usage),
        }
    };

    Ok(sse_response(axum::body::Body::from_stream(stream), &target))
}

fn chunk(
    id: &str,
    model: &str,
    parts: Vec<Value>,
    finish: Option<&str>,
    usage: Option<&Usage>,
) -> Value {
    let mut candidate = json!({ "content": { "role": "model", "parts": parts }, "index": 0 });
    if let Some(reason) = finish {
        candidate["finishReason"] = json!(reason);
    }
    let mut value = json!({ "candidates": [candidate], "modelVersion": model, "responseId": id });
    if let Some(usage) = usage {
        value["usageMetadata"] = usage_metadata(usage);
    }
    value
}

fn sse(data: &Value) -> Bytes {
    Bytes::from(format!("data: {data}\r\n\r\n"))
}

// ---------------------------------------------------------------------------------------------
// Erreurs au format Google (`google.rpc.Status`), lues par les SDK GenAI
// ---------------------------------------------------------------------------------------------

/// `status` Google pour un statut HTTP.
fn rpc_status(code: u16) -> &'static str {
    match code {
        400 => "INVALID_ARGUMENT",
        401 => "UNAUTHENTICATED",
        402 | 429 => "RESOURCE_EXHAUSTED",
        403 => "PERMISSION_DENIED",
        404 => "NOT_FOUND",
        502 | 503 => "UNAVAILABLE",
        504 => "DEADLINE_EXCEEDED",
        _ => "INTERNAL",
    }
}

/// Corps d'erreur ; `details[].reason` porte le code stable de buNtu (`error.code`).
fn error_body(error: &GatewayError) -> Value {
    let code = error.http_status();
    json!({
        "error": {
            "code": code,
            "message": error.to_string(),
            "status": rpc_status(code),
            "details": [{
                "@type": "type.googleapis.com/google.rpc.ErrorInfo",
                "reason": error.code(),
                "domain": "buntu",
            }],
        }
    })
}

fn google_error(error: &GatewayError) -> AxumResponse {
    let status =
        StatusCode::from_u16(error.http_status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let mut response = (status, Json(error_body(error))).into_response();
    let headers = response.headers_mut();
    if let Ok(source) = HeaderValue::from_str(error.source()) {
        headers.insert("x-buntu-error-source", source);
    }
    if let Some(retry_after) = error.retry_after()
        && let Ok(value) = HeaderValue::from_str(&retry_after.as_secs().to_string())
    {
        headers.insert(header::RETRY_AFTER, value);
    }
    response
}

fn not_found(target: &str) -> AxumResponse {
    let body = json!({
        "error": {
            "code": 404,
            "message": format!("unknown GenAI method `{target}` (expected `<model>:generateContent` or `<model>:streamGenerateContent`)"),
            "status": "NOT_FOUND",
        }
    });
    let mut response = (StatusCode::NOT_FOUND, Json(body)).into_response();
    response
        .headers_mut()
        .insert("x-buntu-error-source", HeaderValue::from_static("client"));
    response
}

// ---------------------------------------------------------------------------------------------
// Outils
// ---------------------------------------------------------------------------------------------

fn message(role: Role, content: Vec<ContentPart>) -> Message {
    Message {
        role,
        content,
        name: None,
        extra: Map::new(),
    }
}

fn string(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).map(str::to_owned)
}

fn texts(parts: Option<&Value>) -> String {
    parts
        .and_then(Value::as_array)
        .map(|parts| {
            parts
                .iter()
                .filter_map(|part| part.get("text").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

fn invalid(message: impl Into<String>) -> GatewayError {
    GatewayError::InvalidRequest {
        message: message.into(),
    }
}
