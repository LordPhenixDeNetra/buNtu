"""``serve()`` contre le vrai binaire buNtu et le simulateur (job CI `sdk`).

Exige ``BUNTUU_BINARY`` (binaire construit) et le simulateur sur ``BUNTUU_MOCK_URL``
(``tests/sdk/run.sh`` les fournit) ; ignoré sinon.
"""

import os
import sys
import urllib.request
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import buntuu  # noqa: E402

pytestmark = pytest.mark.skipif(
    not (os.environ.get("BUNTUU_BINARY") and os.environ.get("BUNTUU_MOCK_URL")),
    reason="BUNTUU_BINARY et BUNTUU_MOCK_URL requis",
)


def config(tmp_path):
    path = tmp_path / "buntu.toml"
    path.write_text(
        f"""
[[providers]]
id = "mock"
type = "mock"
base_url = "{os.environ['BUNTUU_MOCK_URL']}"
keys = [{{ secret = "sk-test", weight = 1 }}]

[[routes]]
alias = "chat"
fallbacks = ["mock/fake-model"]
""",
        encoding="utf-8",
    )
    return path


def test_serve_starts_answers_and_stops(tmp_path):
    from openai import OpenAI

    with buntuu.serve(config=config(tmp_path)) as gateway:
        with urllib.request.urlopen(f"{gateway.base_url}/ready") as response:
            assert response.status == 200
        client = OpenAI(base_url=gateway.base_url + "/v1", api_key="local")
        completion = client.chat.completions.create(
            model="chat", messages=[{"role": "user", "content": "bonjour"}]
        )
        assert completion.choices[0].message.content
        process = gateway.process
        workdir = gateway.log_path.parent
    assert process.poll() is not None, "la passerelle doit être arrêtée à la sortie du bloc"
    assert not workdir.exists(), "les fichiers temporaires doivent être supprimés"


def test_two_gateways_get_distinct_ports(tmp_path):
    with buntuu.serve(config=config(tmp_path)) as first, buntuu.serve(config=config(tmp_path)) as second:
        assert first.port != second.port


def test_startup_failure_reports_the_log(tmp_path):
    broken = tmp_path / "broken.toml"
    broken.write_text("[[routes]]\nalias = 1\n", encoding="utf-8")
    with pytest.raises(RuntimeError, match="buNtu exited"):
        buntuu.serve(config=broken, timeout=10)
