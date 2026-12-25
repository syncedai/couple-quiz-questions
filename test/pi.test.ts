import { expect, it } from "vitest";
import extension from "../src/pi.js";

const tools: any[] = [];
extension({ registerTool: (tool) => tools.push(tool) });
const [tool] = tools;

it("registers get_couple_question with only optional inputs", () => {
  expect(tools.map((t) => t.name)).toEqual(["get_couple_question"]);
  expect(Object.keys(tool.parameters.properties)).toEqual(["type", "category", "seed", "count"]);
  expect(tool.parameters.required).toBeUndefined();
});

it("deals one card by default and repeats a seeded pick", async () => {
  const deal = async (params: object) => JSON.parse((await tool.execute("1", params)).content[0].text).questions;
  expect(await deal({})).toHaveLength(1);
  const round = { type: "newlywed-game", seed: "friday", count: 3 };
  expect(await deal(round)).toHaveLength(3);
  expect(await deal(round)).toEqual(await deal(round));
});

// For "integer", pi cuts 1.5 to 1 before execute() runs; for "number" with multipleOf it rejects 1.5.
it("gives pi a schema that does not round count", () => {
  expect(tool.parameters.properties.count).toMatchObject({ type: "number", multipleOf: 1, minimum: 1, maximum: 20 });
});

it("rejects an unknown game", async () => {
  await expect(tool.execute("1", { type: "chess" })).rejects.toThrow();
});
