// Vérification des types du client d'administration (`tsc --noEmit`, job CI `sdk`) : un appel
// faux doit être refusé à la compilation. Jamais exécuté.
import { admin, AdminError, type Schemas } from "../admin.js";

async function check(): Promise<void> {
  const client = admin({ baseUrl: "http://127.0.0.1:8080", token: "x".repeat(32) });

  const route: Schemas["RouteView"] = await client.request("POST", "/admin/v1/routes", {
    body: { alias: "chat", fallbacks: ["mock/fake-model"] },
  });
  const provider = await client.request("GET", "/admin/v1/providers/{id}", { path: { id: "mock" } });
  const page = await client.request("GET", "/admin/v1/requests", { query: { limit: 10, status: 200 } });
  const removed: undefined = await client.request("DELETE", "/admin/v1/routes/{alias}", { path: { alias: "chat" } });
  const stats = await client.request("GET", "/admin/v1/stats");
  for await (const item of client.list("/admin/v1/routes")) {
    const alias: string = item.alias;
    void alias;
  }
  void [route, provider.id, page.data, removed, stats.requests];

  // @ts-expect-error chemin inconnu
  await client.request("GET", "/admin/v1/nothing");
  // @ts-expect-error méthode non prise en charge par ce chemin
  await client.request("POST", "/admin/v1/stats");
  // @ts-expect-error paramètre de chemin manquant
  await client.request("GET", "/admin/v1/providers/{id}");
  // @ts-expect-error corps requis
  await client.request("POST", "/admin/v1/routes");
  // @ts-expect-error champ obligatoire absent du corps
  await client.request("POST", "/admin/v1/routes", { body: { alias: "chat" } });
  // @ts-expect-error `stats` n'est pas une liste paginée
  client.list("/admin/v1/stats");

  try {
    await client.request("GET", "/admin/v1/stats");
  } catch (error) {
    if (error instanceof AdminError) {
      const code: string = error.code;
      void code;
    }
  }
}

void check;
