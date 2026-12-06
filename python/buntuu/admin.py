"""Client de l'API d'administration (T4.4, FR-EXT-5) : fournisseurs, clés, routes, journal et
statistiques sans la console. Bibliothèque standard seulement ; les réponses sont des ``dict``
au format de ``openapi.json``. Même interface que ``@buntuu/cli/admin`` en TypeScript::

    from buntuu.admin import admin, AdminError

    client = admin("http://127.0.0.1:8080", token=os.environ["BUNTU_ADMIN_TOKEN"])
    client.request("POST", "/admin/v1/routes", body={"alias": "chat", "fallbacks": ["openai/gpt-4o-mini"]})
    for route in client.list("/admin/v1/routes"):
        print(route["alias"])
"""

from __future__ import annotations

import json
import re
import urllib.error
import urllib.parse
import urllib.request
from typing import Any, Iterator, Mapping

__all__ = ["AdminClient", "AdminError", "admin"]


class AdminError(Exception):
    """Erreur de l'API : ``code`` est le code stable de buNtu (``not_found``, ``invalid_request``…)."""

    def __init__(self, status: int, error: Mapping[str, Any], source: str | None) -> None:
        super().__init__(error.get("message", ""))
        self.status = status
        self.code = error.get("code")
        self.type = error.get("type")
        self.message = error.get("message", "")
        #: En-tête ``x-buntu-error-source`` (``client``, ``gateway``, ``provider``) s'il est présent.
        self.source = source


def _fill_path(template: str, values: Mapping[str, Any] | None) -> str:
    """``/admin/v1/providers/{id}`` + ``{"id": "a/b"}`` → ``/admin/v1/providers/a%2Fb``."""

    def replace(match: re.Match) -> str:
        name = match.group(1)
        if not values or values.get(name) is None:
            raise TypeError(f"missing path parameter: {name}")
        return urllib.parse.quote(str(values[name]), safe="")

    return re.sub(r"\{(\w+)\}", replace, template)


class AdminClient:
    """Client de ``/admin/v1/*`` ; créé par ``admin()``."""

    def __init__(self, base_url: str, token: str | None = None, timeout: float = 30.0) -> None:
        if not base_url:
            raise TypeError("base_url is required")
        self.base_url = base_url.rstrip("/")
        self.token = token
        self.timeout = timeout

    def request(
        self,
        method: str,
        path: str,
        *,
        params: Mapping[str, Any] | None = None,
        query: Mapping[str, Any] | None = None,
        body: Any = None,
    ) -> Any:
        """Un appel. ``params`` : paramètres du chemin ; ``query`` : paramètres d'URL ;
        ``body`` : JSON. Rend la réponse décodée, ou ``None`` pour un 204."""
        url = self.base_url + _fill_path(path, params)
        pairs = {name: value for name, value in (query or {}).items() if value is not None}
        if pairs:
            url += "?" + urllib.parse.urlencode(pairs)
        headers = {"accept": "application/json"}
        if self.token:
            headers["authorization"] = f"Bearer {self.token}"
        data = None
        if body is not None:
            headers["content-type"] = "application/json"
            data = json.dumps(body).encode()
        request = urllib.request.Request(url, data=data, headers=headers, method=method)
        try:
            with urllib.request.urlopen(request, timeout=self.timeout) as response:
                return _decode(response.read(), response.headers.get("content-type"))
        except urllib.error.HTTPError as error:
            text = error.read()
            decoded = _decode(text, error.headers.get("content-type"))
            detail = decoded.get("error") if isinstance(decoded, dict) else None
            if not isinstance(detail, dict):
                message = text.decode(errors="replace") or error.reason
                detail = {"code": "http_error", "type": "http_error", "message": message}
            raise AdminError(error.code, detail, error.headers.get("x-buntu-error-source")) from None

    def list(
        self,
        path: str,
        *,
        params: Mapping[str, Any] | None = None,
        query: Mapping[str, Any] | None = None,
    ) -> Iterator[Any]:
        """Parcourt toutes les pages d'une liste (``next_cursor``) et rend les éléments un par un."""
        cursor = None
        while True:
            page = self.request("GET", path, params=params, query={**(query or {}), "cursor": cursor})
            yield from page["data"]
            cursor = page.get("next_cursor")
            if not cursor:
                return


def _decode(raw: bytes, content_type: str | None) -> Any:
    if raw and "json" in (content_type or ""):
        return json.loads(raw)
    return None


def admin(base_url: str, token: str | None = None, *, timeout: float = 30.0) -> AdminClient:
    """Client de l'API d'administration. ``base_url`` : adresse de buNtu, par exemple
    ``gateway.base_url`` de ``serve()`` ; ``token`` : jeton d'administration."""
    return AdminClient(base_url, token, timeout)
