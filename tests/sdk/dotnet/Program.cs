// Preuves SDK OpenAI (.NET) contre buNtu + simulateur (feuille de route SDK, section 2).
// Le SDK officiel `OpenAI` est utilisé sans modification : seule l'adresse de base change.
// Source : https://github.com/openai/openai-dotnet (README et sources, consultés le 2026-12-05).
using System.ClientModel;
using OpenAI;
using OpenAI.Chat;
using OpenAI.Embeddings;
using OpenAI.Models;

string baseUrl = Environment.GetEnvironmentVariable("BUNTU_BASE_URL")
    ?? throw new InvalidOperationException("BUNTU_BASE_URL est requis");
var credential = new ApiKeyCredential("sk-test");
var options = new OpenAIClientOptions { Endpoint = new Uri($"{baseUrl}/v1") };

void Check(bool condition, string message)
{
    if (!condition) throw new Exception(message);
}

// « chat » est un alias de route buNtu, pas un modèle OpenAI.
var chat = new ChatClient("chat", credential, options);

ChatCompletion completion = chat.CompleteChat("bonjour").Value;
Check(completion.Content.Count > 0 && !string.IsNullOrWhiteSpace(completion.Content[0].Text), "réponse texte attendue");
Check(completion.Usage.InputTokenCount > 0, "usage attendu");

var streamed = new System.Text.StringBuilder();
foreach (StreamingChatCompletionUpdate update in chat.CompleteChatStreaming("bonjour"))
{
    foreach (ChatMessageContentPart part in update.ContentUpdate)
    {
        streamed.Append(part.Text);
    }
}
Check(!string.IsNullOrWhiteSpace(streamed.ToString()), "contenu de flux attendu");

var embeddings = new EmbeddingClient("chat", credential, options);
OpenAIEmbedding embedding = embeddings.GenerateEmbedding("bonjour").Value;
Check(embedding.ToFloats().Length > 0, "vecteur attendu");

var models = new OpenAIModelClient(credential, options);
Check(models.GetModels().Value.Any(model => model.Id == "chat"), "alias `chat` attendu dans /v1/models");

Console.WriteLine("SDK .NET : OK");
