// Preuves SDK Anthropic (TypeScript/Node) contre buNtu + simulateur (T1.14, feuille de route SDK).
// Le SDK officiel `@anthropic-ai/sdk` est utilisé sans modification : seule l'URL de base change.
// Source : https://github.com/anthropics/anthropic-sdk-typescript (consultée le 2026-11-30).
import assert from "node:assert/strict";
import Anthropic from "@anthropic-ai/sdk";

const base = process.env.BUNTU_BASE_URL;
if (!base) {
  throw new Error("BUNTU_BASE_URL est requis");
}
const client = new Anthropic({ baseURL: `${base}/anthropic`, apiKey: "sk-test" });
const messages = [{ role: "user", content: "bonjour" }];

const message = await client.messages.create({ model: "chat", max_tokens: 64, messages });
assert.equal(message.type, "message");
assert.ok(
  message.content.some((block) => block.type === "text" && block.text.trim()),
  "bloc texte attendu",
);
assert.ok(message.usage.input_tokens > 0, "usage attendu");

const stream = await client.messages.create({ model: "chat", max_tokens: 64, messages, stream: true });
let streamed = "";
for await (const event of stream) {
  if (event.type === "content_block_delta" && event.delta.type === "text_delta") {
    streamed += event.delta.text;
  }
}
assert.ok(streamed.trim().length > 0, "contenu de flux attendu");

console.log("SDK Anthropic TypeScript : OK");
