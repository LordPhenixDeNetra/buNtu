"""buNtu depuis Python : la passerelle lancée pour vous, en arrière-plan (ADR-0010).

Le paquet embarque le binaire signé de la release ; ``serve()`` le démarre sur un port libre,
attend qu'il soit prêt et l'arrête à la sortie. Les appels passent par les SDK officiels
(``openai``, ``anthropic``) en changeant seulement l'adresse de base::

    import buntuu
    from openai import OpenAI

    with buntuu.serve(config="buntu.toml") as gateway:
        client = OpenAI(base_url=gateway.base_url + "/v1", api_key="local")
        client.chat.completions.create(model="chat", messages=[...])
"""

from __future__ import annotations

import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

__all__ = ["Gateway", "binary_path", "serve"]

_BINARY = "buntu.exe" if sys.platform == "win32" else "buntu"


def binary_path() -> Path:
    """Chemin du binaire buNtu : ``BUNTUU_BINARY`` s'il est défini, sinon celui du paquet."""
    override = os.environ.get("BUNTUU_BINARY")
    path = Path(override) if override else Path(__file__).parent / "bin" / _BINARY
    if not path.is_file():
        raise FileNotFoundError(
            f"buNtu binary not found at {path}: install the wheel for your platform "
            "(pip install buntuu) or set BUNTUU_BINARY"
        )
    return path


def _free_port(host: str) -> int:
    # ponytail: le port peut être repris entre sa libération et le démarrage de buNtu ;
    # course négligeable en local, passer `port=` explicitement si elle gêne.
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as probe:
        probe.bind((host, 0))
        return probe.getsockname()[1]


class Gateway:
    """Une passerelle buNtu lancée par ``serve()`` ; à arrêter avec ``stop()`` ou ``with``."""

    def __init__(self, process: subprocess.Popen, host: str, port: int, workdir: Path | None,
                 log_path: Path) -> None:
        self.process = process
        self.host = host
        self.port = port
        self.log_path = log_path
        self._workdir = workdir

    @property
    def base_url(self) -> str:
        """Adresse de la passerelle, sans suffixe : ``base_url + "/v1"`` pour le SDK OpenAI."""
        return f"http://{self.host}:{self.port}"

    def stop(self, timeout: float = 5.0) -> None:
        """Arrête la passerelle (arrêt propre, puis forcé) et supprime ses fichiers temporaires."""
        if self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(timeout)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait()
        if self._workdir is not None:
            shutil.rmtree(self._workdir, ignore_errors=True)
            self._workdir = None

    def __enter__(self) -> "Gateway":
        return self

    def __exit__(self, *_exc: object) -> None:
        self.stop()


def _ready(url: str) -> bool:
    try:
        with urllib.request.urlopen(url, timeout=1) as response:
            return response.status == 200
    except (urllib.error.URLError, OSError):
        return False


def serve(
    config: str | os.PathLike | None = None,
    *,
    host: str = "127.0.0.1",
    port: int | None = None,
    database: str | os.PathLike | None = None,
    admin_token: str | None = None,
    timeout: float = 30.0,
) -> Gateway:
    """Démarre buNtu en arrière-plan et attend qu'il soit prêt (``GET /ready``).

    - ``config`` : fichier ``buntu.toml`` (facultatif).
    - ``database`` : base SQLite à garder entre deux lancements ; par défaut, une base
      temporaire supprimée à l'arrêt.
    - ``admin_token`` : jeton de l'API d'administration (32 caractères minimum).

    Les sorties de buNtu vont dans ``Gateway.log_path`` ; en cas d'échec, l'exception en cite
    la fin.
    """
    workdir = Path(tempfile.mkdtemp(prefix="buntuu-"))
    port = port or _free_port(host)
    env = dict(os.environ)
    env["BUNTU_DB_PATH"] = str(database) if database else str(workdir / "buntu.sqlite")
    if admin_token:
        env["BUNTU_ADMIN_TOKEN"] = admin_token
    command = [str(binary_path()), "serve", "--listen", f"{host}:{port}"]
    if config is not None:
        command += ["--config", str(config)]

    log_path = workdir / "buntu.log"
    with open(log_path, "wb") as log:
        process = subprocess.Popen(command, env=env, stdout=log, stderr=subprocess.STDOUT)
    gateway = Gateway(process, host, port, workdir, log_path)

    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if process.poll() is not None:
            break
        if _ready(f"{gateway.base_url}/ready"):
            return gateway
        time.sleep(0.1)

    output = log_path.read_text(encoding="utf-8", errors="replace")[-2000:]
    code = process.poll()
    gateway.stop()
    reason = f"exited with code {code}" if code is not None else f"not ready after {timeout}s"
    raise RuntimeError(f"buNtu {reason}:\n{output}")
