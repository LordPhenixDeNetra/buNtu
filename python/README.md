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

Pour un serveur partagé (Docker, production), remplacez `gateway.base_url` par son adresse : le
reste du code ne change pas. Documentation :
[appeler buNtu depuis n'importe quel langage](https://github.com/LordPhenixDeNetra/buNtu/blob/main/docs/langages.md).
Licence Apache 2.0.
