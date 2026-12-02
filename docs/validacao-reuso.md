# Checklist de Validação de Reuso do gateway-api

Objetivo: evidenciar que a mesma instância do `gateway-api` (e do contrato `stellartrust`) atende a dois domínios independentes sem alteração de código.

## Resultado da execução

- **Data:** 2026-12-02
- **Ambiente:** Linux, Rust 1.100.0, target `wasm32v1-none`, Stellar CLI instalado, `curl`/`jq`/`sha256sum` disponíveis, `shellcheck` v0.10.0.
- **Gateway:** `http://localhost:8080` ativo, `GET /health` => `{"status":"ok","circuit_breaker":"Closed"}`.
- **Contratos (local):** `cargo test -p stellartrust -p consumer_certificates` => **8 testes passando** (6 do core + 2 do consumer cross-contract).
- **Cenários E2E (testnet, via gateway):** UFC e Logística Reversa concluídos com sucesso (registro 201, verify false, revoke 200, verify true).
- **Idempotência:** reenvio do mesmo `doc_hash` (UFC) retornou **HTTP 409** (`already registered`).
- **Evidências:** [`docs/evidencias-validacao/`](evidencias-validacao/) (logs, JSONs de verify antes/depois, health, trecho do OpenAPI).

## 1. Pré-requisitos

- [x] Rust toolchain + target `wasm32v1-none` instalados. _(rustc/cargo 1.100.0; `wasm32v1-none` presente)_
- [x] Stellar CLI instalado (`stellar --version`). _(instalado; comando disponível no ambiente)_
- [x] Gateway configurado a partir de `gateway-api/.env.example`:
  - [x] `STELLAR_RPC_URL` (ex.: `https://soroban-testnet.stellar.org`)
  - [x] `STELLAR_NETWORK_PASSPHRASE` (ex.: `Test SDF Network ; September 2015`)
  - [x] `STELLAR_CONTRACT_ID` (contrato `stellartrust` já deployado)
  - [x] `STELLAR_SOURCE_ACCOUNT` (conta/alias que o gateway consegue assinar)
- [x] Dependências locais: `curl`, `jq`, `sha256sum`.
- [x] Gateway em execução: `cargo run -p gateway-api` (ou binário equivalente). _(gateway já em execução durante a validação)_
- [x] Health OK: `curl -s http://localhost:8080/health` retorna `status: "ok"`. _(também `circuit_breaker: "Closed"`)_

## 2. Execução dos cenários

### Cenário 1 — UFC (Certificados)

```bash
export BASE_URL=http://localhost:8080
export ISSUER="$STELLAR_SOURCE_ACCOUNT"   # deve ser assinável pelo gateway
bash examples/demo_ufc_certificados.sh
```

- [x] **Executado em 2026-12-02** — concluído com sucesso. Log: [`evidencias-validacao/ufc.log`](evidencias-validacao/ufc.log)
  - `DOC_HASH`: `0da03c9d3042aad818e7284f922762df65ae436ea550080ce687384787964f36`
  - Domínio: `UFC-QUIXADA-EXTENSAO`

### Cenário 2 — Logística Reversa (Rastreabilidade)

```bash
export BASE_URL=http://localhost:8080
export ISSUER="$STELLAR_SOURCE_ACCOUNT"
bash examples/demo_logistica_reversa.sh
```

- [x] **Executado em 2026-12-02** — concluído com sucesso. Log: [`evidencias-validacao/logistica.log`](evidencias-validacao/logistica.log)
  - `DOC_HASH`: `7a2bf5c2685597f0b2117a78bc400bb9e2465f25132a2879a90915d02e69ae2a`
  - Domínio: `RASTREABILIDADE-RESIDUOS`

Ambos terminaram com `=== ... concluído com sucesso ===`.

## 3. Critérios de aceite (por cenário)

| Critério | UFC | Logística Reversa |
| :--- | :---: | :---: |
| Registro retorna HTTP `201` | [x] | [x] |
| Primeira verificação HTTP `200`, `revoked == false`, `domain` correto | [x] | [x] |
| Revogação retorna HTTP `200` | [x] | [x] |
| Segunda verificação HTTP `200`, `revoked == true` | [x] | [x] |
| `doc_hash` com 64 caracteres hexadecimais | [x] | [x] |
| `issuer`, `doc_hash`, `domain`, `timestamp` presentes na verificação | [x] | [x] |

Evidências JSON: [`ufc_verify1.json`](evidencias-validacao/ufc_verify1.json), [`ufc_verify2.json`](evidencias-validacao/ufc_verify2.json), [`lr_verify1.json`](evidencias-validacao/lr_verify1.json), [`lr_verify2.json`](evidencias-validacao/lr_verify2.json).

## 4. Critérios de reuso / isolamento

- [x] Os dois cenários usam o mesmo `BASE_URL` e a mesma instância do gateway. _(ambos executados contra `http://localhost:8080` com o gateway ativo)_
- [x] Nenhum código de `gateway-api/` ou `contracts/` foi alterado para suportar um domínio específico. _(validação executada sem alterações de código; apenas execução dos scripts existentes)_
- [x] Os domínios (`UFC-QUIXADA-EXTENSAO` e `RASTREABILIDADE-RESIDUOS`) coexistem sem colisão: hashes distintos ⇒ registros independentes.
- [x] Reexecutar um registro com o mesmo `doc_hash` resulta em `409 AlreadyRegistered` (idempotência por `doc_hash`), comportamento esperado. _(testado com reenvio do hash UFC: HTTP 409, `already registered`)_
- [x] A revogação de um domínio não afeta o estado de outro domínio. _(cada atestado tem seu próprio `doc_hash`/estado; fluxos independentes verificados em ambos os domínios)_

## 5. Evidências a coletar (entrega acadêmica)

- [x] Saída completa dos dois scripts (logs de terminal). — [`ufc.log`](evidencias-validacao/ufc.log), [`logistica.log`](evidencias-validacao/logistica.log)
- [x] Respostas JSON de `/api/v1/verify/{doc_hash}` antes e depois da revogação para cada cenário. — [`ufc_verify1.json`](evidencias-validacao/ufc_verify1.json), [`ufc_verify2.json`](evidencias-validacao/ufc_verify2.json), [`lr_verify1.json`](evidencias-validacao/lr_verify1.json), [`lr_verify2.json`](evidencias-validacao/lr_verify2.json)
- [x] Swagger UI (`/swagger-ui`) ou `openapi.json` demonstrando contrato único. — gateway servindo `/api-docs/openapi.json` (trecho salvo em [`openapi-head.txt`](evidencias-validacao/openapi-head.txt)); Swagger UI disponível em `http://localhost:8080/swagger-ui` durante a execução.
- [x] `GET /health` mostrando estado do Circuit Breaker (ex.: `Closed`). — [`health.json`](evidencias-validacao/health.json)

## 6. Validação sintática local (sem rede)

```bash
bash -n examples/demo_ufc_certificados.sh
bash -n examples/demo_logistica_reversa.sh
command -v shellcheck >/dev/null && shellcheck examples/demo_ufc_certificados.sh examples/demo_logistica_reversa.sh || true
```

- [x] `bash -n examples/demo_ufc_certificados.sh` — OK.
- [x] `bash -n examples/demo_logistica_reversa.sh` — OK.
- [x] `shellcheck examples/demo_ufc_certificados.sh examples/demo_logistica_reversa.sh` — OK (ShellCheck v0.10.0, sem achados).

## 7. Troubleshooting

- **401/403 ou `unauthorized`:** o `ISSUER` informado não corresponde à conta que o gateway consegue assinar (`STELLAR_SOURCE_ACCOUNT`). Ajuste `ISSUER` para a chave pública da conta de origem.
- **404 em verify:** hash não registrado ou normalizado de forma diferente (verifique 64 hex chars, sem prefixo `0x`).
- **502/503:** falha de RPC ou Circuit Breaker aberto — verifique `/health` e conectividade com a testnet.
- **409 em registro:** hash já registrado em execução anterior; o script já evita isso incluindo timestamp no payload. Comportamento confirmado na validação (HTTP 409).
