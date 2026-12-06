// Client d'administration (T4.4) : unités avec un faux `fetch` (job `npx launcher`), puis contre
// le vrai binaire via `serve()` (job `sdk`, exige `BUNTUU_BINARY` et `BUNTUU_MOCK_URL`).
import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import adminModule from "../admin.js";
import serveModule from "../serve.js";

const { admin, AdminError } = adminModule;
const { serve } = serveModule;

function fakeFetch(responses) {
  const calls = [];
  const impl = async (url, init) => {
    calls.push({ url: String(url), ...init });
    const { status = 200, body, headers = {} } = responses.shift();
    return new Response(body === undefined ? null : JSON.stringify(body), {
      status,
      headers: { "content-type": "application/json", ...headers },
    });
  };
  return { impl, calls };
}

test("jeton, paramètres de chemin encodés, requête et corps JSON", async () => {
  const { impl, calls } = fakeFetch([{ status: 201, body: { index: 0 } }]);
  const client = admin({ baseUrl: "http://gw/", token: "secret", fetch: impl });
  const key = await client.request("POST", "/admin/v1/providers/{id}/keys", {
    path: { id: "a/b" },
    query: { dry: undefined },
    body: { secret: "sk", weight: 1 },
  });
  assert.deepEqual(key, { index: 0 });
  assert.equal(calls[0].url, "http://gw/admin/v1/providers/a%2Fb/keys");
  assert.equal(calls[0].headers.authorization, "Bearer secret");
  assert.equal(calls[0].body, JSON.stringify({ secret: "sk", weight: 1 }));
});

test("list suit next_cursor jusqu'à la dernière page", async () => {
  const { impl, calls } = fakeFetch([
    { body: { object: "list", data: [{ alias: "a" }, { alias: "b" }], next_cursor: "b" } },
    { body: { object: "list", data: [{ alias: "c" }], next_cursor: null } },
  ]);
  const client = admin({ baseUrl: "http://gw", fetch: impl });
  const aliases = [];
  for await (const route of client.list("/admin/v1/routes", { query: { limit: 2 } })) {
    aliases.push(route.alias);
  }
  assert.deepEqual(aliases, ["a", "b", "c"]);
  assert.equal(calls[0].url, "http://gw/admin/v1/routes?limit=2");
  assert.equal(calls[1].url, "http://gw/admin/v1/routes?limit=2&cursor=b");
});

test("une erreur devient AdminError avec le code stable ; 204 rend undefined", async () => {
  const { impl } = fakeFetch([
    {
      status: 404,
      body: { error: { code: "not_found", type: "not_found", message: "unknown route: x" } },
      headers: { "x-buntu-error-source": "client" },
    },
    { status: 204 },
  ]);
  const client = admin({ baseUrl: "http://gw", fetch: impl });
  await assert.rejects(
    client.request("GET", "/admin/v1/routes/{alias}", { path: { alias: "x" } }),
    (error) =>
      error instanceof AdminError &&
      error.status === 404 &&
      error.code === "not_found" &&
      error.source === "client" &&
      error.message === "unknown route: x"
  );
  assert.equal(await client.request("DELETE", "/admin/v1/routes/{alias}", { path: { alias: "x" } }), undefined);
});

const skip =
  process.env.BUNTUU_BINARY && process.env.BUNTUU_MOCK_URL
    ? false
    : "BUNTUU_BINARY et BUNTUU_MOCK_URL requis";

test("contre buNtu : créer une route, s'en servir, la lister, la supprimer", { skip }, async () => {
  const directory = mkdtempSync(join(tmpdir(), "buntuu-admin-"));
  const config = join(directory, "buntu.toml");
  writeFileSync(
    config,
    `[[providers]]
id = "mock"
type = "mock"
base_url = "${process.env.BUNTUU_MOCK_URL}"
keys = [{ secret = "sk-test", weight = 1 }]
`
  );
  const token = "t".repeat(32);
  const gateway = await serve({ config, adminToken: token });
  try {
    await assert.rejects(
      admin({ baseUrl: gateway.baseUrl }).request("GET", "/admin/v1/stats"),
      (error) => error instanceof AdminError && error.status === 401
    );

    const client = admin({ baseUrl: gateway.baseUrl, token });
    const route = await client.request("POST", "/admin/v1/routes", {
      body: { alias: "from-sdk", fallbacks: ["mock/fake-model"] },
    });
    assert.equal(route.alias, "from-sdk");

    const completion = await fetch(`${gateway.baseUrl}/v1/chat/completions`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ model: "from-sdk", messages: [{ role: "user", content: "bonjour" }] }),
    });
    assert.equal(completion.status, 200);

    const aliases = [];
    for await (const item of client.list("/admin/v1/routes", { query: { limit: 1 } })) {
      aliases.push(item.alias);
    }
    assert.ok(aliases.includes("from-sdk"), JSON.stringify(aliases));
    const providers = [];
    for await (const item of client.list("/admin/v1/providers")) {
      providers.push(item.id);
    }
    assert.deepEqual(providers, ["mock"]);

    const stats = await client.request("GET", "/admin/v1/stats");
    // Le journal s'écrit en différé : seule la forme de la réponse est stable ici.
    assert.equal(typeof stats.requests, "number", JSON.stringify(stats));

    await client.request("DELETE", "/admin/v1/routes/{alias}", { path: { alias: "from-sdk" } });
    // Statut non figé : l'API répond 400 `invalid_request` alors que `openapi.json` annonce 404.
    await assert.rejects(
      client.request("GET", "/admin/v1/routes/{alias}", { path: { alias: "from-sdk" } }),
      (error) => error instanceof AdminError && /unknown route/.test(error.message)
    );
  } finally {
    await gateway.stop();
    rmSync(directory, { recursive: true, force: true });
  }
});
