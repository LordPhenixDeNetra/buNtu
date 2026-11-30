// `serve()` contre le vrai binaire buNtu et le simulateur (job CI `sdk`, via tests/sdk/run.sh).
// Exige `BUNTUU_BINARY` et `BUNTUU_MOCK_URL` ; ignoré sinon (job `npx launcher`).
import assert from "node:assert/strict";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";

import packageEntry from "../serve.js";

const { serve } = packageEntry;
const skip =
  process.env.BUNTUU_BINARY && process.env.BUNTUU_MOCK_URL
    ? false
    : "BUNTUU_BINARY et BUNTUU_MOCK_URL requis";

function config(directory) {
  const path = join(directory, "buntu.toml");
  writeFileSync(
    path,
    `[[providers]]
id = "mock"
type = "mock"
base_url = "${process.env.BUNTUU_MOCK_URL}"
keys = [{ secret = "sk-test", weight = 1 }]

[[routes]]
alias = "chat"
fallbacks = ["mock/fake-model"]
`
  );
  return path;
}

test("serve démarre, répond au format OpenAI et s'arrête proprement", { skip }, async () => {
  const directory = mkdtempSync(join(tmpdir(), "buntuu-node-"));
  try {
    const gateway = await serve({ config: config(directory) });
    const ready = await fetch(`${gateway.baseUrl}/ready`);
    assert.equal(ready.status, 200);
    const response = await fetch(`${gateway.baseUrl}/v1/chat/completions`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ model: "chat", messages: [{ role: "user", content: "bonjour" }] }),
    });
    assert.equal(response.status, 200);
    const completion = await response.json();
    assert.ok(completion.choices[0].message.content, "réponse texte attendue");

    const workdir = dirname(gateway.logPath);
    await gateway.stop();
    assert.notEqual(gateway.process.exitCode ?? gateway.process.signalCode, null, "processus arrêté");
    assert.equal(existsSync(workdir), false, "fichiers temporaires supprimés");
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});

test("deux passerelles obtiennent des ports distincts", { skip }, async () => {
  const directory = mkdtempSync(join(tmpdir(), "buntuu-node-"));
  const first = await serve({ config: config(directory) });
  const second = await serve({ config: config(directory) });
  try {
    assert.notEqual(first.port, second.port);
  } finally {
    await Promise.all([first.stop(), second.stop()]);
    rmSync(directory, { recursive: true, force: true });
  }
});

test("un échec de démarrage cite le journal", { skip }, async () => {
  const directory = mkdtempSync(join(tmpdir(), "buntuu-node-"));
  const broken = join(directory, "broken.toml");
  writeFileSync(broken, "[[routes]]\nalias = 1\n");
  try {
    await assert.rejects(serve({ config: broken, timeout: 10_000 }), /buNtu exited/);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});
