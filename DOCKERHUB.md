# couple-quiz-questions

Game night for two, dealt by your AI assistant. This image packs an MCP server with 162 original questions in three formats: would-you-rather, newlywed-game and guess-my-answer.

> Swap `<namespace>` for the Docker Hub account that hosts the deck.

## Set up your assistant

Put this in the configuration of any MCP client that can launch a local command:

```json
{
  "mcpServers": {
    "couple-quiz-questions": {
      "command": "docker",
      "args": ["run", "-i", "--rm", "--network", "none", "<namespace>/couple-quiz-questions"]
    }
  }
}
```

`--network none` is optional. The whole deck is inside the image, so the game works without a connection.

Then ask for something like "give us three newlywed questions about food".

## Start it by hand

```sh
docker run -i --rm <namespace>/couple-quiz-questions
```

Keep the `-i`: messages arrive on standard input, and without it the server stops at once.

On Apple Silicon Macs and other arm64 machines, also pass `--platform linux/amd64` to run the game under emulation, because there is no arm64 version of this image.

## What the assistant can ask for

One tool, `get_couple_question`, with four optional settings:

| setting | effect |
|---|---|
| `type` | stick to one of the three formats |
| `category` | stick to one topic, such as `travel`, `money` or `silly` |
| `count` | deal 1 to 20 cards at once |
| `seed` | get the same cards again |

## Versions and license

Available as `0.1.0` and `latest`. Code and questions are MIT licensed; the repository is https://github.com/syncedai/couple-quiz-questions

Synced, the app from the same team, lives at https://syncedai.app/
