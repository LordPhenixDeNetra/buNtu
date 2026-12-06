"""Client d'administration (T4.4) : unités contre un petit serveur HTTP local, puis contre le vrai
binaire via ``serve()`` (job CI `sdk`, exige ``BUNTUU_BINARY`` et ``BUNTUU_MOCK_URL``)."""

import json
import os
import sys
import threading
import urllib.request
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import buntuu  # noqa: E402
from buntuu.admin import AdminError, admin  # noqa: E402


@pytest.fixture
def fake():
    """Serveur qui rejoue ``responses`` (statut, corps, en-têtes) et note les requêtes reçues."""
    state = {"responses": [], "calls": []}

    class Handler(BaseHTTPRequestHandler):
        def handle_one(self):
            length = int(self.headers.get("content-length") or 0)
            state["calls"].append(
                {
                    "method": self.command,
                    "path": self.path,
                    "authorization": self.headers.get("authorization"),
                    "body": self.rfile.read(length) if length else None,
                }
            )
            status, body, headers = state["responses"].pop(0)
            payload = json.dumps(body).encode() if body is not None else b""
            self.send_response(status)
            self.send_header("content-type", "application/json")
            self.send_header("content-length", str(len(payload)))
            for name, value in headers.items():
                self.send_header(name, value)
            self.end_headers()
            self.wfile.write(payload)

        do_GET = do_POST = do_DELETE = do_PATCH = handle_one

        def log_message(self, *_args):
            pass

    server = HTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    state["url"] = f"http://127.0.0.1:{server.server_port}"
    yield state
    server.shutdown()


def test_token_encoded_path_query_and_json_body(fake):
    fake["responses"].append((201, {"index": 0}, {}))
    client = admin(fake["url"] + "/", token="secret")
    key = client.request(
        "POST",
        "/admin/v1/providers/{id}/keys",
        params={"id": "a/b"},
        query={"dry": None},
        body={"secret": "sk", "weight": 1},
    )
    assert key == {"index": 0}
    call = fake["calls"][0]
    assert call["path"] == "/admin/v1/providers/a%2Fb/keys"
    assert call["authorization"] == "Bearer secret"
    assert json.loads(call["body"]) == {"secret": "sk", "weight": 1}


def test_list_follows_next_cursor(fake):
    fake["responses"] += [
        (200, {"object": "list", "data": [{"alias": "a"}, {"alias": "b"}], "next_cursor": "b"}, {}),
        (200, {"object": "list", "data": [{"alias": "c"}], "next_cursor": None}, {}),
    ]
    client = admin(fake["url"])
    aliases = [route["alias"] for route in client.list("/admin/v1/routes", query={"limit": 2})]
    assert aliases == ["a", "b", "c"]
    assert [call["path"] for call in fake["calls"]] == [
        "/admin/v1/routes?limit=2",
        "/admin/v1/routes?limit=2&cursor=b",
    ]


def test_errors_raise_admin_error_and_204_returns_none(fake):
    fake["responses"] += [
        (
            404,
            {"error": {"code": "not_found", "type": "invalid_request_error", "message": "not found: x"}},
            {"x-buntu-error-source": "client"},
        ),
        (204, None, {}),
    ]
    client = admin(fake["url"])
    with pytest.raises(AdminError) as raised:
        client.request("GET", "/admin/v1/routes/{alias}", params={"alias": "x"})
    error = raised.value
    assert (error.status, error.code, error.source, error.message) == (404, "not_found", "client", "not found: x")
    assert client.request("DELETE", "/admin/v1/routes/{alias}", params={"alias": "x"}) is None


def test_missing_path_parameter_is_refused_before_sending():
    with pytest.raises(TypeError, match="missing path parameter: id"):
        admin("http://127.0.0.1:9").request("GET", "/admin/v1/providers/{id}")


@pytest.mark.skipif(
    not (os.environ.get("BUNTUU_BINARY") and os.environ.get("BUNTUU_MOCK_URL")),
    reason="BUNTUU_BINARY et BUNTUU_MOCK_URL requis",
)
def test_against_buntu_create_use_list_and_delete_a_route(tmp_path):
    config = tmp_path / "buntu.toml"
    config.write_text(
        f"""
[[providers]]
id = "mock"
type = "mock"
base_url = "{os.environ['BUNTUU_MOCK_URL']}"
keys = [{{ secret = "sk-test", weight = 1 }}]
""",
        encoding="utf-8",
    )
    token = "t" * 32
    with buntuu.serve(config, admin_token=token) as gateway:
        with pytest.raises(AdminError) as raised:
            admin(gateway.base_url).request("GET", "/admin/v1/stats")
        assert raised.value.status == 401

        client = admin(gateway.base_url, token)
        route = client.request(
            "POST", "/admin/v1/routes", body={"alias": "from-sdk", "fallbacks": ["mock/fake-model"]}
        )
        assert route["alias"] == "from-sdk"

        completion = urllib.request.Request(
            gateway.base_url + "/v1/chat/completions",
            data=json.dumps({"model": "from-sdk", "messages": [{"role": "user", "content": "bonjour"}]}).encode(),
            headers={"content-type": "application/json"},
        )
        with urllib.request.urlopen(completion) as response:
            assert response.status == 200

        aliases = [item["alias"] for item in client.list("/admin/v1/routes", query={"limit": 1})]
        assert "from-sdk" in aliases
        assert [item["id"] for item in client.list("/admin/v1/providers")] == ["mock"]
        # Le journal s'écrit en différé : seule la forme de la réponse est stable ici.
        assert isinstance(client.request("GET", "/admin/v1/stats")["requests"], int)

        client.request("DELETE", "/admin/v1/routes/{alias}", params={"alias": "from-sdk"})
        with pytest.raises(AdminError) as raised:
            client.request("GET", "/admin/v1/routes/{alias}", params={"alias": "from-sdk"})
        assert (raised.value.status, raised.value.code) == (404, "not_found")
