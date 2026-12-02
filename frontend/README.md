# Frontend StellarTrust

Interface web em Next.js para interagir com o StellarTrust Gateway API. Permite registrar, verificar e revogar atestações on-chain de forma visual.

## Visão geral

O frontend consome a API REST do `gateway-api` e expõe as três operações principais do serviço:

- **Registrar**: envia `issuer`, `doc_hash` e `domain` para `POST /api/v1/attestations`.
- **Verificar**: consulta `GET /api/v1/verify/{doc_hash}` e exibe o registro (emissor, domínio, timestamp, status de revogação).
- **Revogar**: envia `issuer` para `POST /api/v1/attestations/{doc_hash}/revoke`.

O campo "Texto base" gera automaticamente o SHA-256 usado como `doc_hash`.

## Cenários de demo

A interface inclui presets alinhados aos scripts de `examples/`:

- **UFC - Certificados de extensao**: domínio `UFC-QUIXADA-EXTENSAO`, payload de certificado acadêmico.
- **Logística Reversa - Rastreabilidade de residuos**: domínio `RASTREABILIDADE-RESIDUOS`, payload de lote de resíduos.

Ao selecionar um cenário, o frontend preenche domínio e texto base com timestamp atual. O botão "Novo payload" gera outro timestamp para evitar conflito `409` em reexecuções.

## Integração com o Gateway

O arquivo `next.config.ts` define rewrites para encaminhar chamadas do frontend ao gateway:

- `/api/:path*` -> `${GATEWAY_URL}/api/:path*`
- `/gateway-health` -> `${GATEWAY_URL}/health`

Por padrão, `GATEWAY_URL` é `http://127.0.0.1:8080`. Certifique-se de que o `gateway-api` esteja em execução antes de usar o frontend.

## Pré-requisitos

- Node.js 20+ (recomendado)
- npm
- Gateway API rodando localmente (ou URL acessível via `GATEWAY_URL`)

## Configuração e execução

```bash
# na pasta frontend/
cd frontend

# instalar dependências
npm install

# (opcional) apontar para outro gateway
# export GATEWAY_URL=http://127.0.0.1:8080

# iniciar em modo desenvolvimento
npm run dev
```

Acesse: [http://localhost:3000](http://localhost:3000)

## Scripts disponíveis

```bash
npm run dev    # servidor de desenvolvimento
npm run build  # build de produção
npm run start  # inicia build de produção
npm run lint   # lint com ESLint
```

## Estrutura relevante

```text
frontend/
├── app/
│   ├── layout.tsx      # layout da aplicação
│   ├── page.tsx        # tela principal (registrar/verificar/revogar)
│   └── globals.css     # estilos globais
├── next.config.ts      # rewrites/proxy para o gateway
├── package.json
└── README.md
```

## Observações

- O `doc_hash` deve ser um SHA-256 hexadecimal válido (64 caracteres).
- Em caso de `409`, o hash já foi registrado ou a atestação já foi revogada (conforme a operação).
- Em caso de `502/503`, verifique se o gateway está ativo e se o Circuit Breaker/RPC da Stellar está saudável (`/health` no gateway).