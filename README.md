# couple-quiz-questions

162 quiz questions for two people who think they know each other. Use the deck from TypeScript or JavaScript, or let an AI assistant deal the cards through the bundled MCP server. It runs offline.

Three games are in the box:

| type | how it plays |
|---|---|
| `would-you-rather` | Two options, no fence-sitting. Defend your choice. |
| `newlywed-game` | Answer about your partner, then see if they agree. |
| `guess-my-answer` | Read it aloud, keep your answer secret, let your partner guess. |

Each question also carries one or more topic tags: `food`, `travel`, `home`, `romance`, `habits`, `memories`, `future`, `silly`, `money`, `entertainment`.

## Install

```sh
npm install couple-quiz-questions
```

Runs on Node 18 and up. Load it with `import`; there is no CommonJS build.

## Deal cards from your own code

```ts
import { listQuestions, pickQuestion, pickQuestions } from "couple-quiz-questions";

// Any random question
console.log(pickQuestion()?.text);

// Every newlywed-game question about food
const foodRound = listQuestions({ type: "newlywed-game", category: "food" });

// Five different questions; the same seed always deals the same five
const tonight = pickQuestions(5, { type: "guess-my-answer", seed: "friday" });
```

A question looks like this:

```json
{
  "id": "wyr-003",
  "type": "would-you-rather",
  "categories": ["food", "travel"],
  "text": "Would you rather plan a whole trip around one legendary sandwich, or around ten average desserts?"
}
```

Also exported: `questions` (the full deck), `QUESTION_TYPES`, `CATEGORIES` and the matching TypeScript types. `pickQuestions` never repeats a question within one call, and returns fewer than you asked for if the filter runs out. Seeded picks can change when a new version adds questions.

## Let an assistant host the game (MCP)

Register the server with your MCP client:

```json
{
  "mcpServers": {
    "couple-quiz-questions": {
      "command": "npx",
      "args": ["-y", "couple-quiz-questions"]
    }
  }
}
```

The server has one tool, `get_couple_question`. All inputs are optional:

| input | meaning |
|---|---|
| `type` | one of the three games above |
| `category` | one of the topic tags above |
| `seed` | text or number; repeats the same pick |
| `count` | how many questions, 1 to 20 (default 1) |

Input:

```json
{ "type": "would-you-rather", "category": "travel", "seed": "friday", "count": 2 }
```

Output (JSON, as text):

```json
{
  "questions": [
    {
      "id": "wyr-003",
      "type": "would-you-rather",
      "categories": ["food", "travel"],
      "text": "Would you rather plan a whole trip around one legendary sandwich, or around ten average desserts?"
    },
    {
      "id": "wyr-009",
      "type": "would-you-rather",
      "categories": ["travel"],
      "text": "Would you rather visit one city five times, or five cities for one rushed day each?"
    }
  ]
}
```

## Use with pi

Game night in the terminal: [pi](https://pi.dev) can load the deck as an extension.

```sh
pi install npm:couple-quiz-questions
```

Then type something like "deal us three newlywed-game cards about food". pi calls `get_couple_question`, which takes the same four inputs as the table above, and reads you the cards it gets back.

## License

MIT. The questions were written for this package and are covered by the same license.

Made by the people behind Synced (https://syncedai.app/).
