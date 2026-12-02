use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde::{Deserialize, Serialize};
use utoipa::{OpenApi, ToSchema};

use crate::resilience::CircuitState;
use crate::stellar_client::{
    AttestationRecordDto, AttestationTxMetadata, StellarClientError, StellarGateway,
};

#[derive(Clone)]
pub struct AppState {
    pub gateway: Arc<dyn StellarGateway>,
    pub breaker: crate::resilience::CircuitBreaker,
}

/// Corpo da requisição para registrar uma nova atestação on-chain.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(example = json!({
    "issuer": "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
    "doc_hash": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "domain": "UFC-QUIXADA-EXTENSAO"
}))]
pub struct RegisterAttestationRequest {
    /// Conta Stellar (endereço G... ou alias configurado no CLI) do emissor.
    /// Deve ser a mesma conta que o gateway consegue assinar (`STELLAR_SOURCE_ACCOUNT`).
    #[schema(example = "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")]
    pub issuer: String,
    /// Hash SHA-256 do documento/artefato, em hexadecimal (64 caracteres).
    /// Aceita com ou sem prefixo `0x`; o gateway normaliza para minúsculas.
    #[schema(example = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")]
    pub doc_hash: String,
    /// Domínio de negócio que isola o contexto da atestação (ex.: `UFC-QUIXADA-EXTENSAO`, `RASTREABILIDADE-RESIDUOS`).
    /// O mesmo contrato atende múltiplos domínios sem alteração de código.
    #[schema(example = "UFC-QUIXADA-EXTENSAO")]
    pub domain: String,
}

/// Corpo da requisição para revogar uma atestação existente.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(example = json!({
    "issuer": "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF"
}))]
pub struct RevokeAttestationRequest {
    /// Conta Stellar do emissor original da atestação. Apenas o emissor pode revogar.
    #[schema(example = "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")]
    pub issuer: String,
}

/// Resposta do endpoint de saúde do gateway.
#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    /// Status geral do serviço. `ok` indica que a API está respondendo.
    #[schema(example = "ok")]
    pub status: String,
    /// Estado atual do Circuit Breaker que protege chamadas ao Soroban RPC.
    pub circuit_breaker: CircuitState,
}

/// Resposta padrão de erro da API.
#[derive(Debug, Serialize, ToSchema)]
#[schema(example = json!({ "error": "invalid doc_hash: expected 64 hex chars" }))]
pub struct ErrorResponse {
    /// Mensagem descritiva do erro.
    #[schema(example = "invalid doc_hash: expected 64 hex chars")]
    pub error: String,
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "StellarTrust Gateway API",
        version = "1.0.0",
        description = "## Visão geral\n\nO **StellarTrust** é um serviço reutilizável e independente de domínio para **atestação, verificação e revogação** de registros digitais na blockchain **Stellar (Soroban)**.\n\nEm vez de armazenar documentos sensíveis on-chain, o serviço registra apenas o **hash criptográfico SHA-256** do artefato, vinculado ao **emissor** (`issuer`) e ao **domínio de negócio** (`domain`). Isso garante integridade, autenticidade e rastreabilidade temporal com privacidade.\n\n## Como funciona\n\n1. **Registrar (`POST /api/v1/attestations`)** - O cliente envia `issuer`, `doc_hash` (SHA-256 hex, 64 chars) e `domain`. O gateway normaliza o hash, invoca o contrato Soroban `register` e retorna metadados da transação.\n2. **Verificar (`GET /api/v1/verify/{doc_hash}`)** - Consulta o registro on-chain pelo hash. Retorna emissor, domínio, timestamp e se foi revogado (`revoked`).\n3. **Revogar (`POST /api/v1/attestations/{doc_hash}/revoke`)** - O emissor original revoga a atestação. Verificações futuras retornam `revoked: true`.\n4. **Saúde (`GET /health`)** - Exibe o status da API e o estado do Circuit Breaker.\n\n## Reuso multi-domínio\n\nA mesma instância do gateway e do contrato atende domínios distintos sem alteração de código - por exemplo, `UFC-QUIXADA-EXTENSAO` (certificados acadêmicos) e `RASTREABILIDADE-RESIDUOS` (logística reversa). O isolamento é dado pelo par `(doc_hash, domain/registro)` na camada on-chain.\n\n## Resiliência\n\n- **Circuit Breaker**: protege contra falhas em cascata do Soroban RPC (estados `Closed`, `Open`, `HalfOpen`).\n- **Retry com backoff exponencial**: re-tentativas automáticas para erros transitórios.\n- **Idempotência**: `doc_hash` duplicado retorna `409 AlreadyRegistered`.\n\n## Códigos de resposta comuns\n\n| Código | Significado |\n| --- | --- |\n| `200` | Sucesso / registro encontrado |\n| `201` | Atestação registrada |\n| `400` | `doc_hash` inválido (esperado 64 hex chars) |\n| `403` | Emissor não autorizado a revogar |\n| `404` | Atestação não encontrada |\n| `409` | Conflito: já registrado ou já revogado |\n| `502` | Erro do CLI/integração Soroban |\n| `503` | Erro transitório/RPC indisponível ou Circuit Breaker aberto |\n\n## Autor e links\n\n- **Francisco Josias da Silva Batista** - Engenharia de Software, UFC Campus Quixadá\n- **LinkedIn:** [linkedin.com/in/josias-batista](https://www.linkedin.com/in/josias-batista/)\n- **Portfólio:** [josias-batista-portfolio.vercel.app](https://josias-batista-portfolio.vercel.app)\n- **GitHub:** [github.com/josiasdev](https://github.com/josiasdev)\n",
        contact(
            name = "Francisco Josias da Silva Batista",
            url = "https://www.linkedin.com/in/josias-batista/"
        ),
        license(
            name = "MIT",
            url = "https://opensource.org/licenses/MIT"
        )
    ),
    paths(register_attestation, verify_attestation, revoke_attestation, health),
    components(schemas(RegisterAttestationRequest, RevokeAttestationRequest, HealthResponse, ErrorResponse, AttestationRecordDto, AttestationTxMetadata, CircuitState)),
    tags((name = "stellartrust", description = "Endpoints de atestação, verificação, revogação e saúde do serviço StellarTrust."))
)]
pub struct ApiDoc;

fn map_error(err: StellarClientError) -> (StatusCode, Json<ErrorResponse>) {
    let (status, msg) = match &err {
        StellarClientError::InvalidDocHash => (StatusCode::BAD_REQUEST, err.to_string()),
        StellarClientError::AlreadyRegistered(_) => (StatusCode::CONFLICT, err.to_string()),
        StellarClientError::AlreadyRevoked(_) => (StatusCode::CONFLICT, err.to_string()),
        StellarClientError::NotFound(_) => (StatusCode::NOT_FOUND, err.to_string()),
        StellarClientError::Unauthorized(_) => (StatusCode::FORBIDDEN, err.to_string()),
        StellarClientError::Transient(_) => (StatusCode::SERVICE_UNAVAILABLE, err.to_string()),
        StellarClientError::Cli(_) | StellarClientError::UnexpectedOutput(_) => {
            (StatusCode::BAD_GATEWAY, err.to_string())
        }
    };
    (status, Json(ErrorResponse { error: msg }))
}

/// Registra uma nova atestação de documento no contrato StellarTrust.
#[utoipa::path(
    post,
    path = "/api/v1/attestations",
    tag = "stellartrust",
    summary = "Registrar atestação",
    description = "Recebe o emissor, o hash SHA-256 do documento e o domínio de negócio. O gateway normaliza o `doc_hash` (minúsculas, sem `0x`), invoca `register` no contrato Soroban e retorna os metadados da transação.\n\n**Idempotência:** se o mesmo `doc_hash` já estiver registrado, a API retorna `409`.",
    request_body = RegisterAttestationRequest,
    responses(
        (status = 201, description = "Atestação registrada com sucesso", body = AttestationTxMetadata),
        (status = 400, description = "Requisição inválida (ex.: doc_hash fora do formato SHA-256 hex de 64 chars)", body = ErrorResponse),
        (status = 409, description = "Conflito: doc_hash já registrado", body = ErrorResponse),
        (status = 502, description = "Falha na integração com Stellar CLI/contrato", body = ErrorResponse),
        (status = 503, description = "Serviço temporariamente indisponível (RPC transitório ou Circuit Breaker aberto)", body = ErrorResponse),
    )
)]
pub async fn register_attestation(
    State(state): State<AppState>,
    Json(payload): Json<RegisterAttestationRequest>,
) -> impl IntoResponse {
    match state
        .gateway
        .register(&payload.issuer, &payload.doc_hash, &payload.domain)
        .await
    {
        Ok(metadata) => (StatusCode::CREATED, Json(metadata)).into_response(),
        Err(err) => map_error(err).into_response(),
    }
}

/// Consulta a atestação on-chain pelo hash do documento.
#[utoipa::path(
    get,
    path = "/api/v1/verify/{doc_hash}",
    tag = "stellartrust",
    summary = "Verificar atestação",
    description = "Busca o registro associado ao `doc_hash` no contrato StellarTrust. Se encontrado, retorna emissor, domínio, timestamp Unix e o status de revogação.\n\nUse este endpoint para confirmar autenticidade/integridade de um documento sem expor o documento em si.",
    params(
        ("doc_hash" = String, Path, description = "Hash SHA-256 do documento em hexadecimal (64 caracteres; aceita prefixo 0x)", example = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
    ),
    responses(
        (status = 200, description = "Atestação encontrada", body = AttestationRecordDto),
        (status = 400, description = "doc_hash inválido", body = ErrorResponse),
        (status = 404, description = "Atestação não encontrada para o hash informado", body = ErrorResponse),
        (status = 502, description = "Falha na integração com Stellar CLI/contrato", body = ErrorResponse),
        (status = 503, description = "Serviço temporariamente indisponível (RPC transitório ou Circuit Breaker aberto)", body = ErrorResponse),
    )
)]
pub async fn verify_attestation(
    State(state): State<AppState>,
    Path(doc_hash): Path<String>,
) -> impl IntoResponse {
    match state.gateway.verify(&doc_hash).await {
        Ok(Some(record)) => (StatusCode::OK, Json(record)).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "attestation not found".to_string(),
            }),
        )
            .into_response(),
        Err(err) => map_error(err).into_response(),
    }
}

/// Revoga uma atestação previamente registrada.
#[utoipa::path(
    post,
    path = "/api/v1/attestations/{doc_hash}/revoke",
    tag = "stellartrust",
    summary = "Revogar atestação",
    description = "Revoga a atestação identificada pelo `doc_hash`. Apenas o **emissor original** pode revogar; tentativas com outro emissor retornam `403`.\n\nApós a revogação, `GET /api/v1/verify/{doc_hash}` passa a retornar `revoked: true`.",
    params(
        ("doc_hash" = String, Path, description = "Hash SHA-256 do documento em hexadecimal (64 caracteres; aceita prefixo 0x)", example = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
    ),
    request_body = RevokeAttestationRequest,
    responses(
        (status = 200, description = "Atestação revogada com sucesso", body = String),
        (status = 400, description = "doc_hash inválido", body = ErrorResponse),
        (status = 403, description = "Emissor não autorizado a revogar esta atestação", body = ErrorResponse),
        (status = 404, description = "Atestação não encontrada", body = ErrorResponse),
        (status = 409, description = "Conflito: atestação já revogada", body = ErrorResponse),
        (status = 502, description = "Falha na integração com Stellar CLI/contrato", body = ErrorResponse),
        (status = 503, description = "Serviço temporariamente indisponível (RPC transitório ou Circuit Breaker aberto)", body = ErrorResponse),
    )
)]
pub async fn revoke_attestation(
    State(state): State<AppState>,
    Path(doc_hash): Path<String>,
    Json(payload): Json<RevokeAttestationRequest>,
) -> impl IntoResponse {
    match state.gateway.revoke(&payload.issuer, &doc_hash).await {
        Ok(()) => (StatusCode::OK, "Atestação revogada com sucesso").into_response(),
        Err(err) => map_error(err).into_response(),
    }
}

/// Verifica saúde da API e estado do Circuit Breaker.
#[utoipa::path(
    get,
    path = "/health",
    tag = "stellartrust",
    summary = "Health check",
    description = "Retorna o status operacional do gateway e o estado atual do **Circuit Breaker** que protege as chamadas ao Soroban RPC.\n\nEstados do Circuit Breaker: `Closed` (normal), `Open` (bloqueando chamadas após falhas), `HalfOpen` (testando recuperação).",
    responses(
        (status = 200, description = "Gateway operacional", body = HealthResponse)
    )
)]
pub async fn health(State(state): State<AppState>) -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok".to_string(),
        circuit_breaker: state.breaker.state(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::routing::{get, post};
    use axum::Router;
    use std::sync::Arc;
    use tower::ServiceExt;

    struct MockGateway;

    #[async_trait::async_trait]
    impl StellarGateway for MockGateway {
        async fn register(
            &self,
            issuer: &str,
            doc_hash: &str,
            domain: &str,
        ) -> Result<AttestationTxMetadata, StellarClientError> {
            Ok(AttestationTxMetadata {
                issuer: issuer.to_string(),
                doc_hash: doc_hash.to_string(),
                domain: domain.to_string(),
                status: "submitted".to_string(),
                tx_hash: Some("a".repeat(64)),
            })
        }
        async fn verify(
            &self,
            doc_hash: &str,
        ) -> Result<Option<AttestationRecordDto>, StellarClientError> {
            if doc_hash.starts_with("00") {
                return Ok(None);
            }
            Ok(Some(AttestationRecordDto {
                issuer: "GISSUER".into(),
                doc_hash: doc_hash.into(),
                domain: "ufc-certificates".into(),
                timestamp: 123,
                revoked: false,
            }))
        }
        async fn revoke(&self, _issuer: &str, _doc_hash: &str) -> Result<(), StellarClientError> {
            Ok(())
        }
    }

    fn app() -> Router {
        let breaker = crate::resilience::CircuitBreaker::new(5, std::time::Duration::from_secs(30));
        let state = AppState {
            gateway: Arc::new(MockGateway),
            breaker,
        };
        Router::new()
            .route("/api/v1/attestations", post(register_attestation))
            .route("/api/v1/verify/{doc_hash}", get(verify_attestation))
            .route(
                "/api/v1/attestations/{doc_hash}/revoke",
                post(revoke_attestation),
            )
            .route("/health", get(health))
            .with_state(state)
    }

    #[tokio::test]
    async fn health_returns_closed_breaker() {
        let res = app()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["status"], "ok");
        assert_eq!(json["circuit_breaker"], "Closed");
    }

    #[tokio::test]
    async fn verify_returns_404_when_missing() {
        let hash = "00".repeat(32);
        let res = app()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/v1/verify/{hash}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn register_returns_201() {
        let hash = "11".repeat(32);
        let body =
            serde_json::json!({"issuer":"GISSUER","doc_hash":hash,"domain":"ufc-certificates"});
        let res = app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/attestations")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::CREATED);
    }
}
