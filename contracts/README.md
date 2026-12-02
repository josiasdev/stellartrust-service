# Contratos Inteligentes (`contracts`)

Contratos inteligentes **Stellar Soroban** escritos em Rust e compilados para WebAssembly (`wasm32v1-none`).

## Contratos

| Contrato | Papel | Descrição |
| :--- | :--- | :--- |
| [`stellartrust`](stellartrust/README.md) | **Provedor (Core Service)** | Contrato reutilizável de registro, verificação e revogação de hashes SHA-256 com vínculo de emissor e domínio. |
| [`consumer_certificates`](consumer_certificates/README.md) | **Consumidor (Cross-Contract)** | Contrato de exemplo que consome o `stellartrust` via invocação cruzada (*Cross-Contract Wasm Reuse*) para emissão e validação de certificados. |

## Build e Testes

Na raiz do workspace:

```bash
# Rodar todos os testes unitários dos contratos
cargo test -p stellartrust -p consumer_certificates

# Compilar para WebAssembly (Soroban)
stellar contract build
```
