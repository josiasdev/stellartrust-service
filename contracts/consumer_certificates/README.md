# Contrato `consumer_certificates`

Contrato consumidor de exemplo que demonstra o **reuso on-chain via invocação cruzada** (*Cross-Contract Wasm Reuse*) do contrato [`stellartrust`](../stellartrust/README.md) no domínio de certificados acadêmicos.

## Interface Pública

| Função | Descrição |
| :--- | :--- |
| `issue_certificate` | Emite um certificado delegando o registro do hash ao contrato `stellartrust`. |
| `validate_certificate` | Valida um certificado consultando o contrato `stellartrust`. |

## Estrutura

```text
consumer_certificates/
├── Cargo.toml
├── src/
│   └── lib.rs
└── test_snapshots/
```

## Testes

```bash
cargo test -p consumer_certificates
```
