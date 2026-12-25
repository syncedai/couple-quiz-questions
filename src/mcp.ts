#!/usr/bin/env node
import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { z } from "zod";
import { CATEGORIES, QUESTION_TYPES, pickQuestions } from "./index.js";

const server = new McpServer({ name: "couple-quiz-questions", version: "0.1.0" });

server.registerTool(
  "get_couple_question",
  {
    title: "Get a couple quiz question",
    description:
      "Pick one or more playful quiz questions for a couple: would-you-rather, newlywed-game (answer about your partner) or guess-my-answer (your partner guesses what you'd say).",
    inputSchema: {
      type: z.enum(QUESTION_TYPES).optional().describe("Game type. Any type if left out."),
      category: z.enum(CATEGORIES).optional().describe("Topic tag. Any topic if left out."),
      seed: z
        .union([z.string(), z.number()])
        .optional()
        .describe("Same seed and filters give the same questions. Random if left out."),
      count: z.number().int().min(1).max(20).default(1).describe("How many different questions to return (1-20)."),
    },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  async ({ count, ...options }) => ({
    content: [{ type: "text", text: JSON.stringify({ questions: pickQuestions(count, options) }, null, 2) }],
  }),
);

await server.connect(new StdioServerTransport());
