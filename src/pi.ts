import { z } from "zod";
import { CATEGORIES, QUESTION_TYPES, pickQuestions } from "./index.js";

/** The one part of pi's ExtensionAPI used here; typed locally so the package does not have to depend on pi. */
interface Pi {
  registerTool(tool: object): void;
}

const parameters = z.object({
  type: z.enum(QUESTION_TYPES).optional().describe("Game type. Any type if left out."),
  category: z.enum(CATEGORIES).optional().describe("Topic tag. Any topic if left out."),
  seed: z
    .union([z.string(), z.number()])
    .optional()
    .describe("Same seed and filters give the same questions. Random if left out."),
  // Not int(): pi rounds "integer" arguments down instead of rejecting them.
  count: z.number().multipleOf(1).min(1).max(20).default(1).describe("How many different questions to return (1-20)."),
});

/** pi extension: registers get_couple_question, the same tool the MCP server offers. */
export default function (pi: Pi): void {
  pi.registerTool({
    name: "get_couple_question",
    label: "Get a couple quiz question",
    description:
      "Pick one or more playful quiz questions for a couple: would-you-rather, newlywed-game (answer about your partner) or guess-my-answer (your partner guesses what you'd say).",
    parameters: z.toJSONSchema(parameters, { io: "input" }),
    annotations: { readOnlyHint: true, openWorldHint: false },
    async execute(_toolCallId: string, params: unknown) {
      const { count, ...options } = parameters.parse(params);
      const result = { questions: pickQuestions(count, options) };
      return { content: [{ type: "text", text: JSON.stringify(result, null, 2) }], details: result };
    },
  });
}
