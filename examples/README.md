# Exemplos de Reuso (`examples`)

Scripts de demonstração ponta a ponta que exercitam o reuso do `gateway-api` e do contrato `stellartrust` em diferentes domínios de negócio sem alterar código-fonte.

## Scripts Disponíveis

| Script | Domínio (`domain`) | Cenário Demonstrado |
| :--- | :--- | :--- |
| [`demo_ufc_certificados.sh`](demo_ufc_certificados.sh) | `UFC-QUIXADA-EXTENSAO` | Emissão, verificação e revogação de certificados acadêmicos de extensão. |
| [`demo_logistica_reversa.sh`](demo_logistica_reversa.sh) | `RASTREABILIDADE-RESIDUOS` | Registro, verificação e revogação de comprovantes de lotes de logística reversa. |

Ambos os scripts executam o mesmo fluxo completo via HTTP/REST:
1. Geração de hash SHA-256 único para o payload do domínio.
2. Registro da atestação (`POST /api/v1/attestations`).
3. Verificação positiva (`GET /api/v1/verify/{doc_hash}`).
4. Revogação da atestação (`POST /api/v1/attestations/{doc_hash}/revoke`).
5. Verificação confirmando o status revogado.

## Pré-requisitos

- `gateway-api` em execução (padrão: `http://localhost:8080`).
- `curl` e `jq` instalados no ambiente.
- Variável `ISSUER` (ou `STELLAR_SOURCE_ACCOUNT`) definida com a conta emissora configurada no gateway.

## Como Executar

```bash
export ISSUER="G..." # ou use STELLAR_SOURCE_ACCOUNT já exportado
./examples/demo_ufc_certificados.sh
./examples/demo_logistica_reversa.sh
```

Para apontar para outro endereço do gateway, defina `BASE_URL`:

```bash
BASE_URL="http://localhost:8080" ISSUER="G..." ./examples/demo_ufc_certificados.sh
```
