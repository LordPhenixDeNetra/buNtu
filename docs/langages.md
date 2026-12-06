# Appeler buNtu depuis n'importe quel langage

buNtu parle le protocole d'OpenAI (`/v1/chat/completions`, `/v1/embeddings`, `/v1/models`),
celui d'Anthropic (`/anthropic/v1/messages`) et celui de Google GenAI
(`/genai/v1/models/<modèle>:generateContent`, aussi en `v1beta`). **Il n'y a pas de SDK buNtu à installer** : on
garde le SDK officiel du langage et on change seulement l'adresse de base (objectif O6 du
cahier, « remplacement direct »).

Les exemples supposent une passerelle sur `http://127.0.0.1:8080` et une route `chat`
([démarrage rapide](quickstart.md)). `model` est un **alias de route** : buNtu choisit la cible
(OpenAI, Anthropic, Gemini, Ollama…) et applique la chaîne de repli. Les clés des fournisseurs
restent dans buNtu ; la clé passée par le client n'est pas encore vérifiée (clés virtuelles à
venir), une valeur quelconque convient.

| Langage | SDK | Vérifié en CI |
| --- | --- | --- |
| Python | `openai`, `anthropic` (officiels) | oui (job `sdk`) |
| TypeScript / JavaScript | `openai`, `@anthropic-ai/sdk` (officiels) | oui (job `sdk`) |
| Go | `github.com/openai/openai-go/v3` (officiel) | oui (job `sdk`) |
| Java / Kotlin | `com.openai:openai-java` (officiel) | oui (job `sdk`) |
| C# / .NET | `OpenAI` (officiel) | oui (job `sdk`) |
| Python, TypeScript (format Gemini) | `google-genai`, `@google/genai` (officiels) | oui (job `sdk`) |
| Tout autre langage | HTTP + JSON | — |

Le suivi des langages et des SDK est dans la [feuille de route SDK](feuille-de-route-sdk.md).

## Python

```sh
pip install openai
```

```python
from openai import OpenAI

client = OpenAI(base_url="http://127.0.0.1:8080/v1", api_key="local")
completion = client.chat.completions.create(
    model="chat",
    messages=[{"role": "user", "content": "Bonjour"}],
)
print(completion.choices[0].message.content)
```

Avec le SDK Anthropic, l'adresse de base est `/anthropic` :

```python
from anthropic import Anthropic

client = Anthropic(base_url="http://127.0.0.1:8080/anthropic", api_key="local")
message = client.messages.create(
    model="chat",
    max_tokens=256,
    messages=[{"role": "user", "content": "Bonjour"}],
)
print(message.content[0].text)
```

### Python, sans serveur à gérer

Le paquet `buntuu` embarque le binaire buNtu et le lance pour vous, en arrière-plan, sur un
port libre ; il l'arrête à la sortie du bloc `with` ([ADR-0010](adr/0010-no-ffi.md)).
Disponible à partir de la première release qui le publie.

```sh
pip install buntuu openai
```

```python
import buntuu
from openai import OpenAI

with buntuu.serve(config="buntu.toml") as gateway:
    client = OpenAI(base_url=gateway.base_url + "/v1", api_key="local")
    completion = client.chat.completions.create(
        model="chat",
        messages=[{"role": "user", "content": "Bonjour"}],
    )
    print(completion.choices[0].message.content)
```

La commande `buntu` (ou `python -m buntuu`) lance aussi le binaire directement. Pour un serveur
partagé, remplacez `gateway.base_url` par son adresse : le reste du code ne change pas.

### Python, API d'administration

`buntuu.admin` pilote buNtu sans la console (fournisseurs, clés, routes, journal,
statistiques), avec la même interface que le client TypeScript et la bibliothèque standard
seulement. Détails dans le [README du paquet](../python/README.md#api-dadministration).

```python
import os
from buntuu.admin import admin

client = admin("http://127.0.0.1:8080", token=os.environ["BUNTU_ADMIN_TOKEN"])
client.request("POST", "/admin/v1/routes", body={"alias": "chat", "fallbacks": ["openai/gpt-4o-mini"]})
for route in client.list("/admin/v1/routes"):
    print(route["alias"])
```

## TypeScript / JavaScript

```sh
npm install openai
```

```ts
import OpenAI from 'openai';

const client = new OpenAI({ baseURL: 'http://127.0.0.1:8080/v1', apiKey: 'local' });
const completion = await client.chat.completions.create({
  model: 'chat',
  messages: [{ role: 'user', content: 'Bonjour' }],
});
console.log(completion.choices[0].message.content);
```

### TypeScript / JavaScript, sans serveur à gérer

Le paquet npm `@buntuu/cli` exporte `serve()` : il télécharge le binaire signé (somme SHA-256
vérifiée), le démarre sur un port libre et l'arrête avec `stop()` ([ADR-0010](adr/0010-no-ffi.md)).
Disponible à partir de la première release qui le publie.

```ts
import { serve } from '@buntuu/cli';
import OpenAI from 'openai';

const gateway = await serve({ config: 'buntu.toml' });
const client = new OpenAI({ baseURL: `${gateway.baseUrl}/v1`, apiKey: 'local' });
const completion = await client.chat.completions.create({
  model: 'chat',
  messages: [{ role: 'user', content: 'Bonjour' }],
});
console.log(completion.choices[0].message.content);
await gateway.stop();
```

### TypeScript / JavaScript, API d'administration

`@buntuu/cli/admin` pilote buNtu sans la console (fournisseurs, clés, routes, journal,
statistiques), avec des types générés depuis `openapi.json`. Détails dans le
[README du paquet](../npx/README.md#client-de-lapi-dadministration).

```ts
import { admin } from '@buntuu/cli/admin';

const client = admin({ baseUrl: 'http://127.0.0.1:8080', token: process.env.BUNTU_ADMIN_TOKEN });
await client.request('POST', '/admin/v1/routes', { body: { alias: 'chat', fallbacks: ['openai/gpt-4o-mini'] } });
for await (const route of client.list('/admin/v1/routes')) console.log(route.alias);
```

## Go

```sh
go get github.com/openai/openai-go/v3
```

```go
package main

import (
	"context"
	"fmt"

	"github.com/openai/openai-go/v3"
	"github.com/openai/openai-go/v3/option"
)

func main() {
	client := openai.NewClient(
		option.WithBaseURL("http://127.0.0.1:8080/v1"),
		option.WithAPIKey("local"),
	)
	completion, err := client.Chat.Completions.New(context.TODO(), openai.ChatCompletionNewParams{
		Model: "chat", // alias de route buNtu (le type du SDK est une chaîne)
		Messages: []openai.ChatCompletionMessageParamUnion{
			openai.UserMessage("Bonjour"),
		},
	})
	if err != nil {
		panic(err)
	}
	fmt.Println(completion.Choices[0].Message.Content)
}
```

## Java

```xml
<dependency>
  <groupId>com.openai</groupId>
  <artifactId>openai-java</artifactId>
  <version>4.119.0</version>
</dependency>
```

```java
import com.openai.client.OpenAIClient;
import com.openai.client.okhttp.OpenAIOkHttpClient;
import com.openai.models.chat.completions.ChatCompletion;
import com.openai.models.chat.completions.ChatCompletionCreateParams;

OpenAIClient client = OpenAIOkHttpClient.builder()
    .baseUrl("http://127.0.0.1:8080/v1")
    .apiKey("local")
    .build();

ChatCompletionCreateParams params = ChatCompletionCreateParams.builder()
    .model("chat") // alias de route buNtu
    .addUserMessage("Bonjour")
    .build();
ChatCompletion completion = client.chat().completions().create(params);

completion.choices().stream()
    .flatMap(choice -> choice.message().content().stream())
    .forEach(System.out::println);
```

## C# / .NET

```sh
dotnet add package OpenAI
```

```csharp
using System.ClientModel;
using OpenAI;
using OpenAI.Chat;

ChatClient client = new(
    model: "chat", // alias de route buNtu
    credential: new ApiKeyCredential("local"),
    options: new OpenAIClientOptions { Endpoint = new Uri("http://127.0.0.1:8080/v1") });

ChatCompletion completion = client.CompleteChat("Bonjour");
Console.WriteLine(completion.Content[0].Text);
```

## Google GenAI (format Gemini)

Les SDK officiels Google GenAI fonctionnent en réglant seulement leur URL de base sur
`http://127.0.0.1:8080/genai` : ils y ajoutent `/v1/models/<modèle>:generateContent` (ou
`:streamGenerateContent`). `model` reste un alias de route ou une cible
`fournisseur/modèle` : la requête peut partir vers OpenAI, Anthropic, Ollama…, et la réponse
revient toujours au format Gemini. Les erreurs suivent le format Google
(`{"error": {"code", "message", "status"}}`), avec le code stable de buNtu dans
`details[0].reason`.

```python
from google import genai
from google.genai import types

client = genai.Client(
    api_key="local", http_options=types.HttpOptions(base_url="http://127.0.0.1:8080/genai")
)
response = client.models.generate_content(model="chat", contents="Bonjour")
print(response.text)
```

```ts
import { GoogleGenAI } from '@google/genai';

const ai = new GoogleGenAI({ apiKey: 'local', httpOptions: { baseUrl: 'http://127.0.0.1:8080/genai' } });
const response = await ai.models.generateContent({ model: 'chat', contents: 'Bonjour' });
console.log(response.text);
```

Pris en charge : texte, image (`inlineData`, `fileData`), instruction système, appels et
réponses de fonctions, `toolConfig`, `generationConfig` (`maxOutputTokens`, `temperature`,
`topP`, `stopSequences`, réponse JSON). Non pris en charge pour l'instant : `countTokens`,
`embedContent` et l'API `interactions` (réponse 404 au format Google).

## Tout autre langage (HTTP)

PHP, Ruby, Rust, Swift, Dart, Kotlin, Elixir… : un client HTTP suffit. La requête et la
réponse sont celles d'OpenAI.

```sh
curl -s http://127.0.0.1:8080/v1/chat/completions \
  -H 'content-type: application/json' \
  -d '{"model": "chat", "messages": [{"role": "user", "content": "Bonjour"}]}'
```

Ajouter `"stream": true` renvoie la réponse en flux SSE, au même format qu'OpenAI.

## API d'administration depuis un autre langage

Les clients d'administration maintenus sont TypeScript (`@buntuu/cli/admin`) et Python
(`buntuu.admin`). Pour Go, Java, C#, PHP, Rust…, générez un client depuis `openapi.json` avec
[openapi-generator](https://openapi-generator.tech/docs/generators) plutôt que de l'écrire à la
main : la spécification décrit chaque chemin, schéma et erreur, ainsi que le jeton `Bearer`.

1. Récupérer la spécification : le fichier [`openapi.json`](../openapi.json) du dépôt, ou celle
   du serveur en cours d'exécution, qui correspond à sa version :

   ```sh
   curl -s -H "Authorization: Bearer $BUNTU_ADMIN_TOKEN"      http://127.0.0.1:8080/admin/v1/openapi.json -o openapi.json
   ```

2. Générer le client (`-g go`, `java`, `csharp`, `php`, `rust`… ; liste complète :
   `openapi-generator-cli list`). Avec Docker :

   ```sh
   docker run --rm -v "$PWD:/local" openapitools/openapi-generator-cli:v7.28.0 generate      -i /local/openapi.json -g go -o /local/buntuadmin --package-name buntuadmin
   ```

   Ou avec Node et Java 11+ : `npx @openapitools/openapi-generator-cli generate -i openapi.json
   -g go -o buntuadmin --package-name buntuadmin`.

3. Passer le jeton d'administration selon le langage (voir le `README.md` généré, section
   *Authorization*). Les opérations sont regroupées par ressource : `ProvidersAPI`,
   `RoutesAPI`, `RequestsAPI`, `StatsAPI`. En Go :

   ```go
   cfg := buntuadmin.NewConfiguration()
   cfg.Servers = buntuadmin.ServerConfigurations{{URL: "http://127.0.0.1:8080"}}
   client := buntuadmin.NewAPIClient(cfg)
   ctx := context.WithValue(context.Background(), buntuadmin.ContextAccessToken, os.Getenv("BUNTU_ADMIN_TOKEN"))

   route, _, err := client.RoutesAPI.CreateRoute(ctx).
       CreateRoute(*buntuadmin.NewCreateRoute("chat", []string{"openai/gpt-4o-mini"})).Execute()
   page, _, err := client.RoutesAPI.ListRoutes(ctx).Limit(50).Execute() // suivre page.NextCursor
   ```

Ce client Go a été généré (openapi-generator 7.28.0), compilé et exécuté contre buNtu le
2026-12-06 : création et liste de routes, 404 pour une route absente, 401 sans jeton. Les
autres langages ne sont pas vérifiés en CI ; un client généré se régénère à chaque version de
buNtu, depuis l'`openapi.json` de cette version.

## Erreurs

Les erreurs ont la forme OpenAI `{"error": {"message", "type", "code"}}`. Testez `error.code`,
qui est stable ; le texte de `message` peut changer ([erreurs et dépannage](faq-errors.md)).

## Sources

SDK officiels consultés le 2026-11-30 :

- Go : <https://github.com/openai/openai-go> (`option.WithBaseURL`, `shared.ChatModel` est une
  chaîne) ;
- Java : <https://github.com/openai/openai-java> (`baseUrl`, `ChatCompletionCreateParams.Builder.model(String)`) ;
- .NET : <https://github.com/openai/openai-dotnet> (`OpenAIClientOptions.Endpoint`).

Génération de clients, consultée le 2026-12-06 : <https://openapi-generator.tech/docs/installation>
(image Docker, paquet npm) et <https://openapi-generator.tech/docs/generators/go>.
