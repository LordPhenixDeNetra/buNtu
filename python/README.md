# buntuu

[buNtu](https://github.com/LordPhenixDeNetra/buNtu) depuis Python, sans serveur à gérer : ce
paquet embarque le binaire signé de la passerelle et le démarre pour vous.

```sh
pip install buntuu openai
```

```python
import buntuu
from openai import OpenAI

with buntuu.serve(config="buntu.toml") as gateway:
    client = OpenAI(base_url=gateway.base_url + "/v1", api_key="local")
    completion = client.chat.completions.create(
        model="chat",  # alias de route défini dans buntu.toml
        messages=[{"role": "user", "content": "Bonjour"}],
    )
    print(completion.choices[0].message.content)
```

- `serve()` démarre buNtu sur un port libre, attend qu'il soit prêt et l'arrête à la sortie du
  bloc `with`. La base est temporaire, sauf si vous passez `database="buntu.sqlite"`.
- La commande `buntu` (ou `python -m buntuu`) lance le binaire directement :
  `buntu serve --config buntu.toml`.
- Plateformes : Linux x86-64 et ARM64, macOS ARM64, Windows x86-64.

## API d'administration

`buntuu.admin` pilote buNtu sans la console : fournisseurs, clés, routes, journal des requêtes,
statistiques. Bibliothèque standard seulement ; les réponses sont des `dict` au format
d'`openapi.json`.

```python
import os
from buntuu.admin import admin, AdminError

client = admin("http://127.0.0.1:8080", token=os.environ["BUNTU_ADMIN_TOKEN"])
client.request("POST", "/admin/v1/routes", body={"alias": "chat", "fallbacks": ["openai/gpt-4o-mini"]})
provider = client.request("GET", "/admin/v1/providers/{id}", params={"id": "openai"})

# Listes paginées : list() suit next_cursor et rend les éléments un par un.
for entry in client.list("/admin/v1/requests", query={"status": 500}):
    print(entry["id"], entry["model"])

try:
    client.request("DELETE", "/admin/v1/routes/{alias}", params={"alias": "chat"})
except AdminError as error:
    print(error.status, error.code, error.message)
```

- `request(méthode, chemin, params=..., query=..., body=...)` : `params` remplit le chemin
  (`{id}`, `{alias}`) ; une réponse 204 rend `None`.
- `AdminError` : `status`, `code` (code stable de buNtu, par exemple `not_found`), `type`,
  `message`, `source` (en-tête `x-buntu-error-source`).
- Avec `serve()` : `admin(gateway.base_url, token)`, où `token` est l'`admin_token` passé à
  `serve()`.

Pour un serveur partagé (Docker, production), remplacez `gateway.base_url` par son adresse : le
reste du code ne change pas. Documentation :
[appeler buNtu depuis n'importe quel langage](https://github.com/LordPhenixDeNetra/buNtu/blob/main/docs/langages.md).
Licence Apache 2.0.
