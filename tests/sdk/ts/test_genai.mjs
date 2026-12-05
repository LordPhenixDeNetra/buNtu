// Preuves SDK Google GenAI (TypeScript/Node) contre buNtu (T3.19, FR-API-4).
// Le SDK officiel `@google/genai` est utilisé sans modification : seule `httpOptions.baseUrl`
// change (`/genai`) ; il y ajoute `/v1/models/<modèle>:generateContent` (SDK 3.x).
// Source : https://github.com/googleapis/js-genai (consultée le 2026-12-05).
import assert from "node:assert/strict";
import { GoogleGenAI } from "@google/genai";

const base = process.env.BUNTU_BASE_URL;
if (!base) {
  throw new Error("BUNTU_BASE_URL est requis");
}
const ai = new GoogleGenAI({ apiKey: "sk-test", httpOptions: { baseUrl: `${base}/genai` } });

const response = await ai.models.generateContent({ model: "chat", contents: "bonjour" });
assert.ok(response.text?.trim(), "réponse texte attendue");
assert.ok(response.usageMetadata?.promptTokenCount > 0, "usage attendu");

const stream = await ai.models.generateContentStream({ model: "chat", contents: "bonjour" });
let streamed = "";
for await (const chunk of stream) {
  streamed += chunk.text ?? "";
}
assert.ok(streamed.trim().length > 0, "contenu de flux attendu");

console.log("SDK Google GenAI TypeScript : OK");
