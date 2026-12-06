#!/usr/bin/env bash
# Preuves SDK officiels (Python, TypeScript, Go, Java, .NET) contre buNtu et le simulateur (T1.13).
set -euo pipefail

cargo build --release -p buntu-cli -p buntu-mock-provider

MOCK_LISTEN=127.0.0.1:19001 ./target/release/mock-provider &
MOCK_PID=$!
CONFIG_PATH="${TMPDIR:-/tmp}/buntu-sdk-config.toml"
cat > "${CONFIG_PATH}" <<'EOF'
[server]
listen = "127.0.0.1:19000"

[[providers]]
id = "mock"
type = "mock"
base_url = "http://127.0.0.1:19001"
keys = [{ secret = "sk-test", weight = 1 }]

[[routes]]
alias = "chat"
fallbacks = ["mock/fake-model"]
EOF

./target/release/buntu serve --config "${CONFIG_PATH}" --listen 127.0.0.1:19000 &
GATEWAY_PID=$!
trap 'kill "${MOCK_PID}" "${GATEWAY_PID}" 2>/dev/null || true' EXIT

for _ in $(seq 1 100); do
  if curl -sf http://127.0.0.1:19000/health >/dev/null; then
    break
  fi
  sleep 0.2
done

export BUNTU_BASE_URL=http://127.0.0.1:19000
python -m pytest tests/sdk/python -q
# Paquet Python `buntuu` (ADR-0010) : roues et `serve()` contre le binaire construit ci-dessus.
BUNTUU_BINARY=./target/release/buntu BUNTUU_MOCK_URL=http://127.0.0.1:19001 python -m pytest python/tests -q
# Lanceur npm `@buntuu/cli` : `serve()` et le client d'administration contre le même binaire.
(cd npx && BUNTUU_BINARY=../target/release/buntu BUNTUU_MOCK_URL=http://127.0.0.1:19001 node --test test/serve.test.mjs test/admin.test.mjs)
# Types du client d'administration (T4.4) : à jour avec `openapi.json`, puis vérifiés par tsc
# (outils déjà installés par `npm ci` dans `ui/`).
ADMIN_SCHEMA="${TMPDIR:-/tmp}/admin-schema.d.ts"
ui/node_modules/.bin/openapi-typescript openapi.json -o "${ADMIN_SCHEMA}"
cmp -s "${ADMIN_SCHEMA}" npx/admin-schema.d.ts || {
  echo "npx/admin-schema.d.ts périmé : ui/node_modules/.bin/openapi-typescript openapi.json -o npx/admin-schema.d.ts"
  exit 1
}
ui/node_modules/.bin/tsc --noEmit --strict --target es2022 --lib es2022,dom,dom.asynciterable \
  --module nodenext --moduleResolution nodenext npx/test/admin-types.ts
echo "Types du client d'administration TypeScript : OK"
(cd tests/sdk/ts && npm install --silent && node test_gateway.mjs && node test_anthropic.mjs && node test_genai.mjs)
# `-count=1` : jamais de résultat en cache, les tests appellent une passerelle externe.
(cd tests/sdk/go && go test -count=1 ./...)
(cd tests/sdk/java && mvn -q -B test && echo "SDK Java : OK")
(cd tests/sdk/dotnet && dotnet run)
