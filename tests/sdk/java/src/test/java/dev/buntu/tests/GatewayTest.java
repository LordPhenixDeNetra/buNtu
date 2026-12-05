package dev.buntu.tests;

import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.openai.client.OpenAIClient;
import com.openai.client.okhttp.OpenAIOkHttpClient;
import com.openai.core.http.StreamResponse;
import com.openai.models.chat.completions.ChatCompletion;
import com.openai.models.chat.completions.ChatCompletionChunk;
import com.openai.models.chat.completions.ChatCompletionCreateParams;
import com.openai.models.embeddings.CreateEmbeddingResponse;
import com.openai.models.embeddings.EmbeddingCreateParams;
import java.util.stream.Collectors;
import org.junit.jupiter.api.Test;

/**
 * Preuves SDK OpenAI (Java) contre buNtu + simulateur (feuille de route SDK, section 2). Le SDK
 * officiel `openai-java` est utilisé sans modification : seule l'URL de base change.
 *
 * <p>Source : https://github.com/openai/openai-java (consultée le 2026-12-05).
 */
class GatewayTest {

  private static OpenAIClient client() {
    String base = System.getenv("BUNTU_BASE_URL");
    assertNotNull(base, "BUNTU_BASE_URL est requis");
    return OpenAIOkHttpClient.builder().baseUrl(base + "/v1").apiKey("sk-test").build();
  }

  private static ChatCompletionCreateParams chat() {
    return ChatCompletionCreateParams.builder()
        .model("chat") // alias de route buNtu
        .addUserMessage("bonjour")
        .build();
  }

  @Test
  void chatCompletion() {
    ChatCompletion completion = client().chat().completions().create(chat());
    String text = completion.choices().get(0).message().content().orElse("");
    assertFalse(text.isBlank(), "réponse texte attendue");
    assertTrue(completion.usage().orElseThrow().promptTokens() > 0, "usage attendu");
  }

  @Test
  void chatCompletionStream() {
    String text;
    try (StreamResponse<ChatCompletionChunk> stream =
        client().chat().completions().createStreaming(chat())) {
      text =
          stream.stream()
              .flatMap(chunk -> chunk.choices().stream())
              .map(choice -> choice.delta().content().orElse(""))
              .collect(Collectors.joining());
    }
    assertFalse(text.isBlank(), "contenu de flux attendu");
  }

  @Test
  void embeddings() {
    CreateEmbeddingResponse response =
        client()
            .embeddings()
            .create(EmbeddingCreateParams.builder().model("chat").input("bonjour").build());
    assertFalse(response.data().isEmpty(), "vecteur attendu");
    assertFalse(response.data().get(0).embedding().isEmpty(), "vecteur attendu");
  }

  @Test
  void modelsListContainsAlias() {
    boolean found =
        client().models().list().data().stream().anyMatch(model -> model.id().equals("chat"));
    assertTrue(found, "alias `chat` attendu dans /v1/models");
  }
}
