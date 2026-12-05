"""Preuves SDK Google GenAI (Python) contre buNtu (T3.19, FR-API-4).

Le SDK officiel `google-genai` est utilisé sans modification : seule l'URL de base change
(`/genai`) ; il y ajoute `/v1/models/<modèle>:generateContent` (SDK 3.x). La cible peut être
n'importe quel fournisseur : la réponse est rendue au format Gemini.
Source : https://github.com/googleapis/python-genai (consultée le 2026-12-05).
"""

import os

from google import genai
from google.genai import types

BASE = os.environ["BUNTU_BASE_URL"]
client = genai.Client(
    api_key="sk-test", http_options=types.HttpOptions(base_url=f"{BASE}/genai")
)


def test_generate_content():
    response = client.models.generate_content(model="chat", contents="bonjour")
    assert response.text and response.text.strip()
    assert response.usage_metadata.prompt_token_count > 0
    assert response.candidates[0].finish_reason == types.FinishReason.STOP


def test_generate_content_stream():
    text = "".join(
        chunk.text or ""
        for chunk in client.models.generate_content_stream(model="chat", contents="bonjour")
    )
    assert text.strip()


def test_unknown_alias_raises_a_client_error():
    try:
        client.models.generate_content(model="unknown-alias", contents="bonjour")
    except genai.errors.ClientError as error:
        assert error.code == 400
    else:
        raise AssertionError("une erreur 400 était attendue")
