"use client";

import { useEffect, useState } from "react";

const DEFAULT_ISSUER =
  "GDVQ7RSPCEBPDZ4OXBEDTPTMGRC3GTW5TWDTM6VNCTATHOFIHJYPL4PF";

type ActionResult = {
  ok: boolean;
  status: number;
  message: string;
  data?: unknown;
} | null;

async function sha256Hex(input: string): Promise<string> {
  const bytes = new TextEncoder().encode(input);
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(digest))
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
}

type Scenario = "ufc" | "logistica-reversa";

function buildPayload(scenario: Scenario): { payload: string; domain: string } {
  const ts = Math.floor(Date.now() / 1000);
  if (scenario === "logistica-reversa") {
    return {
      payload: `RASTREABILIDADE-RESIDUOS|lote-residuos|lote:LR-2026-0042|peso:1250kg|${ts}`,
      domain: "RASTREABILIDADE-RESIDUOS",
    };
  }
  return {
    payload: `UFC-QUIXADA-EXTENSAO|certificado-extensao|aluno:josias-batista|${ts}`,
    domain: "UFC-QUIXADA-EXTENSAO",
  };
}

const INITIAL_PAYLOAD =
  "UFC-QUIXADA-EXTENSAO|certificado-extensao|aluno:josias-batista";
const INITIAL_DOMAIN = "UFC-QUIXADA-EXTENSAO";

export default function Home() {
  const [scenario, setScenario] = useState<Scenario>("ufc");
  const [payloadText, setPayloadText] = useState(INITIAL_PAYLOAD);
  const [docHash, setDocHash] = useState("");
  const [issuer, setIssuer] = useState(DEFAULT_ISSUER);
  const [domain, setDomain] = useState(INITIAL_DOMAIN);

  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<ActionResult>(null);

  useEffect(() => {
    let active = true;
    if (!payloadText) return;
    sha256Hex(payloadText).then((hash) => {
      if (active) setDocHash(hash);
    });
    return () => {
      active = false;
    };
  }, [payloadText]);

  useEffect(() => {
    const preset = buildPayload("ufc");
    setPayloadText(preset.payload);
    setDomain(preset.domain);
  }, []);

  function applyScenario(next: Scenario) {
    const preset = buildPayload(next);
    setScenario(next);
    setPayloadText(preset.payload);
    setDomain(preset.domain);
    setResult(null);
  }

  async function handleRegister(e: React.FormEvent) {
    e.preventDefault();
    setLoading(true);
    setResult(null);
    try {
      const res = await fetch("/api/v1/attestations", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          issuer,
          doc_hash: docHash,
          domain,
        }),
      });
      const text = await res.text();
      let parsed: unknown = text;
      try {
        parsed = JSON.parse(text);
      } catch {
        // keep text
      }
      const apiError =
        typeof parsed === "object" && parsed !== null && "error" in parsed
          ? String((parsed as { error: unknown }).error)
          : null;
      setResult({
        ok: res.ok,
        status: res.status,
        message: res.ok
          ? "Atestação registrada com sucesso"
          : res.status === 409
            ? "Atestação já registrada para este doc_hash"
            : apiError
              ? `Erro ao registrar: ${apiError}`
              : "Erro ao registrar atestação",
        data: parsed,
      });
    } catch (err) {
      setResult({
        ok: false,
        status: 0,
        message: err instanceof Error ? err.message : "Erro de rede",
      });
    } finally {
      setLoading(false);
    }
  }

  async function handleVerify() {
    setLoading(true);
    setResult(null);
    try {
      const res = await fetch(`/api/v1/verify/${docHash}`);
      const text = await res.text();
      let parsed: unknown = text;
      try {
        parsed = JSON.parse(text);
      } catch {
        // keep text
      }
      const apiError =
        typeof parsed === "object" && parsed !== null && "error" in parsed
          ? String((parsed as { error: unknown }).error)
          : null;
      setResult({
        ok: res.ok,
        status: res.status,
        message: res.ok
          ? "Atestação encontrada"
          : res.status === 404
            ? "Atestação não encontrada para este doc_hash (registre primeiro)"
            : apiError
              ? `Erro ao verificar: ${apiError}`
              : "Erro ao verificar atestação",
        data: parsed,
      });
    } catch (err) {
      setResult({
        ok: false,
        status: 0,
        message: err instanceof Error ? err.message : "Erro de rede",
      });
    } finally {
      setLoading(false);
    }
  }

  async function handleRevoke() {
    setLoading(true);
    setResult(null);
    try {
      const res = await fetch(`/api/v1/attestations/${docHash}/revoke`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ issuer }),
      });
      const text = await res.text();
      let parsed: unknown = text;
      try {
        parsed = JSON.parse(text);
      } catch {
        // keep plain text confirmation
      }
      const apiError =
        typeof parsed === "object" && parsed !== null && "error" in parsed
          ? String((parsed as { error: unknown }).error)
          : null;
      setResult({
        ok: res.ok,
        status: res.status,
        message: res.ok
          ? "Atestação revogada com sucesso"
          : res.status === 409
            ? "Atestação já revogada"
            : res.status === 403
              ? "Emissor não autorizado a revogar esta atestação"
              : res.status === 404
                ? "Atestação não encontrada para este doc_hash"
                : apiError
                  ? `Erro ao revogar: ${apiError}`
                  : "Erro ao revogar atestação",
        data: parsed,
      });
    } catch (err) {
      setResult({
        ok: false,
        status: 0,
        message: err instanceof Error ? err.message : "Erro de rede",
      });
    } finally {
      setLoading(false);
    }
  }

  return (
    <main className="min-h-screen bg-neutral-950 text-neutral-100 p-6 md:p-10">
      <div className="mx-auto max-w-2xl space-y-6">
        <header className="border-b border-neutral-800 pb-4">
          <h1 className="text-xl font-semibold text-white">StellarTrust</h1>
          <p className="text-sm text-neutral-400">
            Registro, verificação e revogação de atestações
          </p>
        </header>

        <section className="rounded-lg border border-neutral-800 bg-neutral-900 p-5">
          <form onSubmit={handleRegister} className="space-y-4">
            <div>
              <label className="block text-xs font-medium text-neutral-300 mb-1">
                Cenario de demo
              </label>
              <div className="flex flex-wrap gap-2">
                <button
                  type="button"
                  onClick={() => applyScenario("ufc")}
                  className={`rounded px-3 py-2 text-sm font-medium border ${
                    scenario === "ufc"
                      ? "bg-blue-600 border-blue-500 text-white"
                      : "bg-neutral-950 border-neutral-700 text-neutral-300 hover:bg-neutral-800"
                  }`}
                >
                  UFC - Certificados
                </button>
                <button
                  type="button"
                  onClick={() => applyScenario("logistica-reversa")}
                  className={`rounded px-3 py-2 text-sm font-medium border ${
                    scenario === "logistica-reversa"
                      ? "bg-blue-600 border-blue-500 text-white"
                      : "bg-neutral-950 border-neutral-700 text-neutral-300 hover:bg-neutral-800"
                  }`}
                >
                  Logistica Reversa
                </button>
                <button
                  type="button"
                  onClick={() => applyScenario(scenario)}
                  className="ml-auto rounded border border-neutral-700 bg-neutral-950 px-3 py-2 text-sm text-neutral-200 hover:bg-neutral-800"
                >
                  Novo payload
                </button>
              </div>
              <p className="mt-1 text-xs text-neutral-500">
                Selecione a aba para preencher dominio e texto base; &quot;Novo payload&quot; gera timestamp novo para evitar 409.
              </p>
            </div>

            <div>
              <label className="block text-xs font-medium text-neutral-300 mb-1">
                Texto base (gera SHA-256)
              </label>
              <input
                type="text"
                value={payloadText}
                onChange={(e) => setPayloadText(e.target.value)}
                className="w-full rounded border border-neutral-700 bg-neutral-950 px-3 py-2 text-sm text-neutral-100 focus:border-blue-500 focus:outline-none"
              />
            </div>

            <div>
              <label className="block text-xs font-medium text-neutral-300 mb-1">
                doc_hash
              </label>
              <input
                type="text"
                value={docHash}
                onChange={(e) => setDocHash(e.target.value)}
                required
                className="w-full rounded border border-neutral-700 bg-neutral-950 px-3 py-2 font-mono text-xs text-blue-400 focus:border-blue-500 focus:outline-none"
              />
            </div>

            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
              <div>
                <label className="block text-xs font-medium text-neutral-300 mb-1">
                  Issuer (conta Stellar)
                </label>
                <input
                  type="text"
                  value={issuer}
                  onChange={(e) => setIssuer(e.target.value)}
                  required
                  className="w-full rounded border border-neutral-700 bg-neutral-950 px-3 py-2 font-mono text-xs text-neutral-100 focus:border-blue-500 focus:outline-none"
                />
              </div>

              <div>
                <label className="block text-xs font-medium text-neutral-300 mb-1">
                  Domínio
                </label>
                <input
                  type="text"
                  value={domain}
                  onChange={(e) => setDomain(e.target.value)}
                  required
                  className="w-full rounded border border-neutral-700 bg-neutral-950 px-3 py-2 text-sm text-neutral-100 focus:border-blue-500 focus:outline-none"
                />
              </div>
            </div>

            <div className="flex flex-wrap gap-2 pt-2">
              <button
                type="submit"
                disabled={loading || !docHash}
                className="rounded bg-blue-600 px-4 py-2 text-sm font-medium text-white hover:bg-blue-500 disabled:opacity-50"
              >
                {loading ? "Enviando..." : "Registrar"}
              </button>

              <button
                type="button"
                onClick={handleVerify}
                disabled={loading || !docHash}
                className="rounded border border-blue-700 bg-blue-950/50 px-4 py-2 text-sm font-medium text-blue-300 hover:bg-blue-900/60 disabled:opacity-50"
              >
                Verificar
              </button>

              <button
                type="button"
                onClick={handleRevoke}
                disabled={loading || !docHash}
                className="rounded border border-red-800 bg-red-950/40 px-4 py-2 text-sm font-medium text-red-300 hover:bg-red-900/50 disabled:opacity-50"
              >
                Revogar
              </button>
            </div>
          </form>
        </section>

        {result && (
          <section
            className={`rounded-lg border p-4 space-y-2 ${
              result.ok
                ? "border-blue-800 bg-neutral-900"
                : "border-red-800 bg-red-950/30"
            }`}
          >
            <div className="flex items-center justify-between text-sm">
              <span className="font-medium">{result.message}</span>
              <span className="font-mono text-xs text-neutral-400">
                HTTP {result.status}
              </span>
            </div>
            {result.data !== undefined && (
              <pre className="overflow-x-auto rounded bg-neutral-950 p-3 font-mono text-xs text-neutral-200">
                {typeof result.data === "string"
                  ? result.data
                  : JSON.stringify(result.data, null, 2)}
              </pre>
            )}
          </section>
        )}
      </div>
    </main>
  );
}
