// Records the deck and seeded picks from the built npm library, for tests/deck.rs.
// From the repo root: npm run build && node rust/tests/fixtures/generate.mjs
import { writeFileSync } from "node:fs";
import { CATEGORIES, QUESTION_TYPES, pickQuestions, questions } from "../../../dist/index.js";

const save = (name, rows) =>
  writeFileSync(new URL(name, import.meta.url), rows.map((r) => r.join("\t") + "\n").join(""));

save("deck.tsv", questions.map((q) => [q.id, q.type, q.categories.join(","), q.text]));

const picks = [];
const add = (count, type, category, seed) => {
  const ids = pickQuestions(count, { type, category, seed }).map((q) => q.id);
  picks.push([count, type ?? "-", category ?? "-", seed, ids.join(",")]);
};
for (const type of [undefined, ...QUESTION_TYPES]) {
  for (const category of [undefined, ...CATEGORIES]) {
    for (const seed of ["friday", 7, "Zoë 🍍"]) add(4, type, category, seed);
  }
}
for (let seed = 0; seed < 100; seed++) add(1, undefined, undefined, seed);
for (const seed of ["", "whole deck", "日本語", -1]) add(1000, undefined, undefined, seed);
save("picks.tsv", picks);
