"use strict";

/**
 * `serve()` (ADR-0010, feuille de route SDK §3) : buNtu lancé pour vous depuis Node, en
 * arrière-plan, sur un port libre ; arrêté par `stop()`. Même contrat que `buntuu.serve()` en
 * Python. Le binaire est celui du lanceur (`ensureBinary` : somme SHA-256 vérifiée, cache).
 *
 *   const { serve } = require("@buntuu/cli");
 *   const gateway = await serve({ config: "buntu.toml" });
 *   // new OpenAI({ baseURL: `${gateway.baseUrl}/v1`, apiKey: "local" })
 *   await gateway.stop();
 */

const { spawn } = require("node:child_process");
const { closeSync, mkdtempSync, openSync, readFileSync, rmSync } = require("node:fs");
const { createServer } = require("node:net");
const { tmpdir } = require("node:os");
const { join } = require("node:path");

const { ensureBinary } = require("./cli.js");

/** Port libre attribué par le système. */
function freePort(host) {
  // ponytail: le port peut être repris entre sa libération et le démarrage de buNtu ;
  // course négligeable en local, passer `port` explicitement si elle gêne.
  return new Promise((resolve, reject) => {
    const probe = createServer();
    probe.once("error", reject);
    probe.listen(0, host, () => {
      const { port } = probe.address();
      probe.close(() => resolve(port));
    });
  });
}

async function isReady(url) {
  try {
    const response = await fetch(url, { signal: AbortSignal.timeout(1000) });
    return response.status === 200;
  } catch {
    return false;
  }
}

/**
 * Démarre buNtu et attend `GET /ready`.
 *
 * Options : `config` (fichier `buntu.toml`), `host` (défaut `127.0.0.1`), `port` (défaut :
 * libre), `database` (base SQLite à garder ; défaut : temporaire, supprimée à l'arrêt),
 * `adminToken` (32 caractères minimum), `timeout` (ms, défaut 30 000), `binary` (chemin d'un
 * binaire déjà présent ; défaut : `BUNTUU_BINARY`, sinon téléchargement vérifié).
 */
async function serve(options = {}) {
  const host = options.host ?? "127.0.0.1";
  const port = options.port ?? (await freePort(host));
  const timeout = options.timeout ?? 30_000;
  const binary = options.binary ?? process.env.BUNTUU_BINARY ?? (await ensureBinary());

  const workdir = mkdtempSync(join(tmpdir(), "buntuu-"));
  const logPath = join(workdir, "buntu.log");
  const env = { ...process.env, BUNTU_DB_PATH: options.database ?? join(workdir, "buntu.sqlite") };
  if (options.adminToken) {
    env.BUNTU_ADMIN_TOKEN = options.adminToken;
  }
  const args = ["serve", "--listen", `${host}:${port}`];
  if (options.config) {
    args.push("--config", String(options.config));
  }

  const log = openSync(logPath, "w");
  const child = spawn(binary, args, { env, stdio: ["ignore", log, log] });
  closeSync(log);
  let exited = false;
  const exitPromise = new Promise((resolve) => {
    child.once("exit", (code) => {
      exited = true;
      resolve(code);
    });
  });
  // Filet de sécurité : la passerelle ne survit jamais au processus Node.
  const killOnExit = () => child.kill();
  process.once("exit", killOnExit);

  const baseUrl = `http://${host}:${port}`;
  const gateway = {
    host,
    port,
    baseUrl,
    logPath,
    process: child,
    /** Arrête la passerelle (arrêt propre, puis forcé) et supprime ses fichiers temporaires. */
    async stop(graceMs = 5000) {
      process.removeListener("exit", killOnExit);
      if (!exited) {
        child.kill("SIGTERM");
        const timer = setTimeout(() => child.kill("SIGKILL"), graceMs);
        await exitPromise;
        clearTimeout(timer);
      }
      rmSync(workdir, { recursive: true, force: true });
    },
  };
  if (Symbol.asyncDispose) {
    gateway[Symbol.asyncDispose] = () => gateway.stop();
  }

  const deadline = Date.now() + timeout;
  while (Date.now() < deadline && !exited) {
    if (await isReady(`${baseUrl}/ready`)) {
      return gateway;
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }

  const output = readFileSync(logPath, "utf8").slice(-2000);
  const reason = exited ? `exited with code ${child.exitCode}` : `not ready after ${timeout} ms`;
  await gateway.stop();
  throw new Error(`buNtu ${reason}:\n${output}`);
}

module.exports = { serve };
