# StellarTrust Service (`stellartrust-service`)

> **Serviço Reutilizável Descentralizado de Atestação, Verificação e Revogação de Credenciais e Documentos Digitais**

[![Rust](https://img.shields.io/badge/Rust-1.91%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-wasm32--unknown--unknown-654FF0?logo=webassembly)](https://webassembly.org/)
[![Stellar Soroban](https://img.shields.io/badge/Stellar-Soroban_Smart_Contracts-black?logo=stellar)](https://developers.stellar.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

## Contexto Acadêmico

* **Instituição:** Universidade Federal do Ceará (UFC) – Campus Quixadá
* **Disciplina:** QXD0068 - Reuso de Software
* **Docente:** Prof. Francisco Victor da Silva Pinheiro
* **Atividade:** Trabalho 2 - Desenvolvimento de Serviço Reutilizável (**Opção A: Serviço Reutilizável / SOA & Microsserviços**)

### Entregas (PDF)

| Documento | Descrição |
| :--- | :--- |
| [Relatório - Trabalho 2](docs/Relatorio-Trabalho-2-reuso-de-software-Josias.pdf) | Relatório completo da atividade: contexto, arquitetura, padrões de reuso aplicados e demonstração. |
| [Apresentação - StellarTrust Service (PDF)](docs/stellartrust-apresentacao.pdf) | Slides da apresentação (13 páginas, 16:9) cobrindo o serviço completo, demonstração da interface web e resultados/conclusão. |
| [Apresentação - StellarTrust Service (PPTX)](docs/stellartrust-apresentacao.pptx) | Versão PowerPoint da apresentação (13 slides, 16:9), pronta para edição e para importação no Canva (Arquivo > Importar arquivo > PPTX). |

## Visão Geral da Solução

O **StellarTrust** é um serviço genérico e independente de domínio projetado para garantir a **integridade, autenticidade e rastreabilidade temporal** de registros digitais (diplomas, certificados de extensão, laudos técnicos, comprovantes de logística reversa, entre outros) sem expor dados sensíveis em cadeia pública.

Em vez de armazenar documentos completos, o serviço registra o **hash criptográfico SHA-256** do artefato vinculado à identidade do emissor (`Address`) e ao domínio de negócio (`domain`) em um **Smart Contract escrito em Rust e compilado para WebAssembly (`wasm32v1-none`)** na blockchain **Stellar (Soroban)**.

Para viabilizar tanto o reuso nativo em blockchain quanto a integração transparente com sistemas corporativos tradicionais (Web2), o projeto é dividido em camadas desacopladas, com uma interface web de referência:

1. **Core Service On-Chain (`stellartrust.wasm`):** Contrato inteligente imutável e reutilizável tanto por outros contratos via invocação cruzada (*Cross-Contract Wasm Reuse*) quanto por clientes externos.
2. **Gateway REST Resiliente (`gateway-api`):** Microsserviço em Rust (`Axum`) que abstrai a complexidade de assinatura criptográfica e serialização XDR da Stellar, expondo uma **API REST documentada (OpenAPI / Swagger UI)** protegida pelos padrões arquiteturais **Circuit Breaker** e **Retry com Exponential Backoff**.
3. **Frontend Web (`frontend/`):** Interface em Next.js que consome o Gateway REST para registrar, verificar e revogar atestações, funcionando como cliente de referência para integração Web2.

## Arquitetura do Sistema

```text
┌──────────────────────────────────────────────────────────────────────────────┐
│                           APLICAÇÕES CONSUMIDORAS                            │
│  [Frontend Web Next.js]   [Scripts / Sistemas Web2]   [Contrato Externo]      │
└──────────────┬───────────────────────────┬────────────────────────┬──────────┘
               │ HTTP/REST (JSON)          │ HTTP/REST (JSON)       │ Cross-Contract
               ▼                           ▼                        │ (Wasm Invoke)
┌───────────────────────────────────────────────────────┐           │
│      CAMADA 2: API GATEWAY & RESILIÊNCIA (Rust/Axum)  │           │
│  • Documentação Interativa (OpenAPI 3.0 / Swagger UI) │           │
│  • Padrão Circuit Breaker (Proteção contra falhas RPC)│           │
│  • Padrão Retry + Exponential Backoff                 │           │
└──────────────────────────┬────────────────────────────┘           │
                           │ Soroban RPC (JSON-RPC / XDR)           │
                           ▼                                        ▼
┌──────────────────────────────────────────────────────────────────────────────┐
│          CAMADA 1: CORE SERVICE ON-CHAIN (Soroban Smart Contract)            │
│  • Artefato Binário: stellartrust.wasm (wasm32v1-none)                        │
│  • Interface Pública: register(), verify(), revoke()                         │
│  • Armazenamento Persistente Descentralizado (Ledger Storage + TTL)          │
└──────────────────────────────────────────────────────────────────────────────┘
```

## Estrutura do Repositório

```text
stellartrust-service/
├── Cargo.toml                     # Workspace Rust unificado
├── contracts/
│   ├── stellartrust/              # [Core] Smart Contract reutilizável (Rust -> Wasm)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs             # Lógica de registro, verificação e revogação
│   │       └── test.rs            # Testes unitários no ambiente simulado Soroban
│   └── consumer_certificates/ # [Reuso On-Chain] Contrato consumidor via Wasm import
│       ├── Cargo.toml
│       └── src/
│           └── lib.rs             # Demonstração de composição via contractimport!
├── gateway-api/                   # [Camada SOA] Microsserviço REST + Swagger + Resiliência
│   ├── Cargo.toml
│   ├── .env.example               # Variáveis de configuração (RPC URL, Contract ID, Secret Key)
│   └── src/
│       ├── main.rs                # Inicialização do servidor Axum e rotas OpenAPI
│       ├── handlers.rs            # Endpoints REST (/attestations, /verify, /revoke)
│       ├── resilience.rs          # Implementação de Circuit Breaker e Retry
│       └── stellar_client.rs      # Integração com Soroban RPC / Stellar CLI
├── frontend/                      # [Cliente Web] Interface Next.js integrada ao Gateway
│   ├── app/
│   │   ├── layout.tsx             # Layout da aplicação
│   │   └── page.tsx               # Tela de registro, verificação e revogação
│   ├── next.config.ts             # Rewrites/proxy para o gateway-api
│   └── package.json
├── examples/                      # Scripts de demonstração de reuso multi-domínio
│   ├── demo_ufc_certificados.sh   # Cenário 1: Emissão/validação de certificados acadêmicos
│   └── demo_logistica_reversa.sh  # Cenário 2: Rastreabilidade de lotes de resíduos
├── docs/                          # Entregas em PDF e documentação técnica
│   ├── Relatorio-Trabalho-2-reuso-de-software-Josias.pdf
│   ├── stellartrust-apresentacao.pdf
│   ├── evidencias-validacao/      # Evidências da execução do checklist de reuso
│   └── validacao-reuso.md         # Checklist de validação do reuso
└── README.md                      # Documentação principal do projeto
```

## Pré-requisitos e Configuração do Ambiente

Certifique-se de ter as seguintes ferramentas instaladas:

1. **Rust Toolchain** (versão 1.82 ou superior) e target WebAssembly:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   rustup target add wasm32v1-none
   ```

2. **Stellar CLI** (ferramenta oficial para compilação, otimização e deploy de contratos Soroban):
   ```bash
   cargo install --locked stellar-cli --features opt
   ```

3. **Configuração da Rede Testnet e Conta de Emissor:**
   ```bash
   # Configurar rede testnet
   stellar network add --global testnet \
     --rpc-url https://soroban-testnet.stellar.org:443 \
     --network-passphrase "Test SDF Network ; September 2015"

   # Gerar chave de identidade local e financiar via Friendbot
   stellar keys generate --global alice --network testnet
   stellar keys address alice
   ```

4. **Node.js e npm** (para o frontend web, opcional):
   ```bash
   node --version   # recomendado: 20+
   npm --version
   ```

## Compilação, Testes e Deploy (Camada WebAssembly)

### 1. Executar Testes Unitários do Smart Contract
```bash
cargo test -p stellartrust
```

### 2. Compilar o Binário WebAssembly (`.wasm`)
```bash
# Compila e otimiza o contrato para wasm32v1-none
stellar contract build --package stellartrust
```
O artefato final reutilizável será gerado em:
`target/wasm32v1-none/release/stellartrust.wasm`

### 3. Realizar Deploy na Stellar Testnet
```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/stellartrust.wasm \
  --source-account alice \
  --network testnet
```
> **Nota:** Copie o `CONTRACT_ID` retornado (ex.: `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`) para utilizá-lo tanto no contrato consumidor quanto no Gateway REST.

## Executando o Gateway REST Resiliente (Camada SOA)

1. Configure as variáveis de ambiente:
   ```bash
   cp gateway-api/.env.example gateway-api/.env
   ```
   Edite `gateway-api/.env` informando o `STELLAR_CONTRACT_ID`, a `STELLAR_RPC_URL` (`https://soroban-testnet.stellar.org`) e a chave do emissor.

2. Inicie o microsserviço:
   ```bash
   cargo run -p gateway-api
   ```

3. Acesse a **Documentação Interativa (Swagger UI)** no navegador:
   * **Swagger UI:** `http://localhost:8080/swagger-ui`
   * **Especificação OpenAPI JSON:** `http://localhost:8080/api-docs/openapi.json`
   * **Health Check & Status do Circuit Breaker:** `http://localhost:8080/health`

### Resumo dos Endpoints Disponíveis

| Método | Endpoint | Descrição |
| :--- | :--- | :--- |
| `POST` | `/api/v1/attestations` | Registra um novo hash SHA-256 vinculado a um domínio na blockchain Stellar. |
| `GET` | `/api/v1/verify/{doc_hash}` | Consulta a autenticidade, emissor, timestamp e status de revogação de um hash. |
| `POST` | `/api/v1/attestations/{doc_hash}/revoke` | Revoga uma atestação previamente emitida pelo mesmo emissor. |
| `GET` | `/health` | Retorna o estado operacional da API e o estado atual do *Circuit Breaker* (`Closed`, `Open`, `HalfOpen`). |

## Executando o Frontend Web (Next.js)

O frontend em `frontend/` é um cliente de referência que consome o Gateway REST para registrar, verificar e revogar atestações. A interface possui abas de cenários para as demos multi-domínio do projeto (UFC - Certificados de extensão e Logística Reversa - Rastreabilidade de resíduos), preenchendo domínio e payload de exemplo na mesma tela.

1. Certifique-se de que o `gateway-api` esteja rodando em `http://127.0.0.1:8080` (ou ajuste `GATEWAY_URL`).

2. Instale as dependências e inicie o frontend:
   ```bash
   cd frontend
   npm install
   npm run dev
   ```

3. Acesse a interface no navegador:
   * **Frontend:** `http://localhost:3000`

O `next.config.ts` já possui rewrites que encaminham `/api/*` para o gateway configurado em `GATEWAY_URL` (padrão: `http://127.0.0.1:8080`). Para mais detalhes, consulte [frontend/README.md](frontend/README.md).

## Demonstração de Reuso (Múltiplos Contextos)

Para evidenciar o cumprimento dos requisitos de reutilização da disciplina, o repositório inclui dois mecanismos distintos de reuso sem qualquer alteração no código do `StellarTrust`:

### 1. Reuso Binário On-Chain (Composição via WebAssembly)
O contrato `contracts/consumer_certificates` importa diretamente a interface tipada a partir do arquivo `.wasm` compilado utilizando a macro `soroban_sdk::contractimport!`:

```rust
mod trust_service {
    soroban_sdk::contractimport!(
        file = "../../target/wasm32v1-none/release/stellartrust.wasm"
    );
}
```
Dessa forma, qualquer contrato inteligente desenvolvido em Rust na rede Stellar pode reutilizar o `StellarTrust` como módulo de certificação nativo.

### 2. Reuso Off-Chain Multi-Domínio (via API REST)
Execute os scripts na pasta `examples/` para simular dois sistemas independentes consumindo a mesma instância do serviço:
```bash
# Domínio 1: Validação de Certificados de Eventos da UFC Quixadá
bash examples/demo_ufc_certificados.sh

# Domínio 2: Rastreabilidade Ambiental de Lotes de Reciclagem
bash examples/demo_logistica_reversa.sh
```

## Padrões de Reuso e Resiliência Aplicados

| Categoria | Padrão Aplicado | Implementação no Projeto |
| :--- | :--- | :--- |
| **Reuso** | *Service-Oriented Architecture (SOA)* | Encapsulamento da lógica de atestação em um serviço autônomo acessível por contratos padronizados. |
| **Reuso** | *Interface-Based Design* | Contratos explícitos via tipos XDR no Soroban e especificação OpenAPI 3.0 no Gateway REST. |
| **Reuso** | *Binary Component Reuse (Wasm)* | Exportação e importação direta do bytecode `stellartrust.wasm` entre contratos inteligentes. |
| **Resiliência** | *Circuit Breaker* | Monitoramento de falhas consecutivas na comunicação com o nó RPC da Stellar, abrindo o circuito para evitar *cascading failures*. |
| **Resiliência** | *Retry com Exponential Backoff* | Re-tentativas automáticas com atraso exponencial para lidar com latências transitórias de consenso na Testnet. |
| **Resiliência** | *Idempotência por Chave Única* | Prevenção de registros duplicados garantida deterministicamente pelo armazenamento persistente indexado por `doc_hash`. |

## Autor

* **Francisco Josias da Silva Batista** - Engenharia de Software - Universidade Federal do Ceará (Campus Quixadá)

## Licença

Este projeto é distribuído sob a licença MIT. Consulte o arquivo `LICENSE` para mais detalhes.
