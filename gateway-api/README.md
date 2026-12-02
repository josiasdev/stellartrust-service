# Gateway API (`gateway-api`)

Microsserviço HTTP/REST em Rust (`Axum`) que atua como fachada Web2 para o contrato inteligente `stellartrust` na rede **Stellar (Soroban)**, abstraindo assinatura de transações, serialização XDR e tolerância a falhas.

## Responsabilidades

- Expor endpoints REST em JSON para registro, verificação e revogação de atestações.
- Documentar a API automaticamente via **OpenAPI / Swagger UI** (`utoipa`).
- Proteger chamadas ao nó RPC da Stellar com **Circuit Breaker** e **Retry com Exponential Backoff** (`src/resilience.rs`).

## Estrutura

```text
gateway-api/
├── Cargo.toml
├── .env.example
└── src/
    ├── main.rs            # Bootstrap do servidor Axum, rotas e Swagger UI
    ├── handlers.rs        # Handlers HTTP, DTOs e especificação OpenAPI
    ├── resilience.rs      # Circuit Breaker e Retry com Exponential Backoff
    └── stellar_client.rs  # Integração com a CLI/RPC Stellar Soroban
```

## Configuração

Copie o arquivo de exemplo e preencha as variáveis de ambiente:

```bash
cp .env.example .env
```

| Variável | Padrão | Descrição |
| :--- | :--- | :--- |
| `STELLAR_RPC_URL` | `https://soroban-testnet.stellar.org` | URL do nó RPC Soroban |
| `STELLAR_NETWORK_PASSPHRASE` | `Test SDF Network ; September 2015` | Passphrase da rede Stellar |
| `STELLAR_CONTRACT_ID` | *(vazio)* | ID do contrato `stellartrust` implantado |
| `STELLAR_SOURCE_ACCOUNT` | *(vazio)* | Identidade Stellar CLI ou chave pública emissora |
| `GATEWAY_BIND` | `0.0.0.0:8080` | Endereço e porta de escuta HTTP |
| `CB_FAILURE_THRESHOLD` | `5` | Falhas consecutivas para abrir o Circuit Breaker |
| `CB_OPEN_TIMEOUT_SECS` | `30` | Tempo (s) em estado aberto antes de tentar `Half-Open` |
| `RETRY_MAX_ATTEMPTS` | `3` | Número máximo de tentativas por operação |
| `RETRY_BASE_DELAY_MS` | `500` | Atraso base (ms) do *Exponential Backoff* |

## Execução

```bash
cargo run -p gateway-api
```

Após iniciar, a documentação interativa estará disponível em:

- **Swagger UI:** `http://localhost:8080/swagger-ui`
- **OpenAPI JSON:** `http://localhost:8080/api-docs/openapi.json`

## Endpoints Principais

| Método | Rota | Descrição |
| :--- | :--- | :--- |
| `GET` | `/health` | Healthcheck do serviço e estado do Circuit Breaker |
| `POST` | `/api/v1/attestations` | Registra uma nova atestação (`doc_hash`, `domain`, etc.) |
| `GET` | `/api/v1/verify/{doc_hash}` | Verifica a autenticidade e status de um hash |
| `POST` | `/api/v1/attestations/{doc_hash}/revoke` | Revoga uma atestação existente |

## Testes

```bash
cargo test -p gateway-api
```
