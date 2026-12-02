# Contrato `stellartrust`

Contrato inteligente **Core Service** do StellarTrust na rede **Stellar (Soroban)**. Armazena atestações imutáveis de documentos digitais a partir do seu hash SHA-256 (`BytesN<32>`), sem expor dados sensíveis on-chain.

## Interface Pública

| Função | Descrição |
| :--- | :--- |
| `register` | Registra um novo `doc_hash` vinculado ao `issuer` (`Address`) e ao `domain`. |
| `verify` | Consulta um `doc_hash` e retorna `Option<AttestationRecord>` com os metadados da atestação. |
| `revoke` | Revoga uma atestação existente (exigindo autorização do `issuer` original). |

## Estrutura

```text
stellartrust/
├── Cargo.toml
├── src/
│   └── lib.rs
└── test_snapshots/
```

## Testes

```bash
cargo test -p stellartrust
```
