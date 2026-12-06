"use strict";

/**
 * Client de l'API d'administration (T4.4, FR-EXT-5) : fournisseurs, clés, routes, journal et
 * statistiques sans la console. Les chemins et les types viennent de `openapi.json`
 * (`admin-schema.d.ts`, généré par openapi-typescript) ; aucune dépendance à l'exécution.
 *
 *   const { admin } = require("@buntuu/cli/admin");
 *   const client = admin({ baseUrl: "http://127.0.0.1:8080", token: process.env.BUNTU_ADMIN_TOKEN });
 *   await client.request("POST", "/admin/v1/routes", { body: { alias: "chat", fallbacks: ["openai/gpt-4o-mini"] } });
 *   for await (const route of client.list("/admin/v1/routes")) console.log(route.alias);
 */

/** Erreur de l'API : `code` est le code stable de buNtu (`not_found`, `invalid_request`…). */
class AdminError extends Error {
  constructor(status, error, source) {
    super(error.message);
    this.name = "AdminError";
    this.status = status;
    this.code = error.code;
    this.type = error.type;
    this.source = source;
  }
}

/** `/admin/v1/providers/{id}` + `{ id: "a/b" }` → `/admin/v1/providers/a%2Fb`. */
function fillPath(template, values = {}) {
  return template.replace(/\{(\w+)\}/g, (_, name) => {
    if (values[name] === undefined) {
      throw new TypeError(`missing path parameter: ${name}`);
    }
    return encodeURIComponent(String(values[name]));
  });
}

/**
 * Options : `baseUrl` (ex. `gateway.baseUrl` de `serve()`), `token` (jeton d'administration),
 * `fetch` (implémentation de remplacement, pour les tests ou un proxy).
 */
function admin({ baseUrl, token, fetch: fetchImpl = fetch } = {}) {
  if (!baseUrl) {
    throw new TypeError("baseUrl is required");
  }
  const root = String(baseUrl).replace(/\/+$/, "");

  /** Un appel. `path` : paramètres du chemin ; `query` : paramètres d'URL ; `body` : JSON. */
  async function request(method, template, { path, query, body } = {}) {
    const url = new URL(root + fillPath(template, path));
    for (const [name, value] of Object.entries(query ?? {})) {
      if (value !== undefined && value !== null) {
        url.searchParams.set(name, String(value));
      }
    }
    const headers = { accept: "application/json" };
    if (token) {
      headers.authorization = `Bearer ${token}`;
    }
    if (body !== undefined) {
      headers["content-type"] = "application/json";
    }
    const response = await fetchImpl(url, {
      method,
      headers,
      body: body === undefined ? undefined : JSON.stringify(body),
    });
    const text = await response.text();
    const isJson = (response.headers.get("content-type") ?? "").includes("json");
    const data = text && isJson ? JSON.parse(text) : undefined;
    if (!response.ok) {
      const error = data?.error ?? { code: "http_error", type: "http_error", message: text || response.statusText };
      throw new AdminError(response.status, error, response.headers.get("x-buntu-error-source"));
    }
    return data;
  }

  /** Parcourt toutes les pages d'une liste (`next_cursor`) et rend les éléments un par un. */
  async function* list(template, { path, query } = {}) {
    let cursor;
    do {
      const page = await request("GET", template, { path, query: { ...query, cursor } });
      yield* page.data;
      cursor = page.next_cursor;
    } while (cursor);
  }

  return { request, list };
}

module.exports = { admin, AdminError };
