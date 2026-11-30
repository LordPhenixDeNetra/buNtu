// Preuves SDK OpenAI (Go) contre buNtu + simulateur (feuille de route SDK, section 2).
// Le SDK officiel `openai-go` est utilisé sans modification : seule l'URL de base change.
//
// Source : https://github.com/openai/openai-go (consultée le 2026-11-30).
package sdk

import (
	"context"
	"os"
	"strings"
	"testing"

	"github.com/openai/openai-go/v3"
	"github.com/openai/openai-go/v3/option"
)

func client(t *testing.T) openai.Client {
	t.Helper()
	base := os.Getenv("BUNTU_BASE_URL")
	if base == "" {
		t.Fatal("BUNTU_BASE_URL est requis")
	}
	return openai.NewClient(option.WithBaseURL(base+"/v1"), option.WithAPIKey("sk-test"))
}

func messages() []openai.ChatCompletionMessageParamUnion {
	return []openai.ChatCompletionMessageParamUnion{openai.UserMessage("bonjour")}
}

func TestChatCompletion(t *testing.T) {
	api := client(t)
	completion, err := api.Chat.Completions.New(context.Background(), openai.ChatCompletionNewParams{
		Model:    "chat", // alias de route buNtu
		Messages: messages(),
	})
	if err != nil {
		t.Fatal(err)
	}
	if len(completion.Choices) == 0 || completion.Choices[0].Message.Content == "" {
		t.Fatal("réponse texte attendue")
	}
	if completion.Usage.PromptTokens <= 0 {
		t.Fatal("usage attendu")
	}
}

func TestChatCompletionStream(t *testing.T) {
	api := client(t)
	stream := api.Chat.Completions.NewStreaming(context.Background(), openai.ChatCompletionNewParams{
		Model:    "chat",
		Messages: messages(),
	})
	var text strings.Builder
	for stream.Next() {
		for _, choice := range stream.Current().Choices {
			text.WriteString(choice.Delta.Content)
		}
	}
	if err := stream.Err(); err != nil {
		t.Fatal(err)
	}
	if strings.TrimSpace(text.String()) == "" {
		t.Fatal("contenu de flux attendu")
	}
}

func TestEmbeddings(t *testing.T) {
	api := client(t)
	embeddings, err := api.Embeddings.New(context.Background(), openai.EmbeddingNewParams{
		Model: "chat",
		Input: openai.EmbeddingNewParamsInputUnion{OfString: openai.String("bonjour")},
	})
	if err != nil {
		t.Fatal(err)
	}
	if len(embeddings.Data) == 0 || len(embeddings.Data[0].Embedding) == 0 {
		t.Fatal("vecteur attendu")
	}
}

func TestModelsListContainsAlias(t *testing.T) {
	api := client(t)
	page, err := api.Models.List(context.Background())
	if err != nil {
		t.Fatal(err)
	}
	for _, model := range page.Data {
		if model.ID == "chat" {
			return
		}
	}
	t.Fatal("alias `chat` attendu dans /v1/models")
}
