use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
struct GenerateRequest<'a> {
    model: &'a str,
    prompt: &'a str,
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct GenerateResponse {
    response: String,
}

pub fn ask(endpoint: &str, model: &str, prompt: &str) -> Result<String, String> {
    let url = format!("{endpoint}/api/generate");

    let request = GenerateRequest {
        model,
        prompt,
        stream: false,
    };

    let body = serde_json::to_value(request)
        .map_err(|error| format!("No se pudo preparar la solicitud: {error}"))?;

    let response = ureq::post(&url)
        .send_json(body)
        .map_err(|error| format!("Error consultando Ollama: {error}"))?;

    let body: GenerateResponse = response
        .into_json()
        .map_err(|error| format!("Respuesta inválida de Ollama: {error}"))?;

    Ok(body.response)
}
