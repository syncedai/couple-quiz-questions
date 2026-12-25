import { describe, expect, it } from "vitest";
import { CATEGORIES, QUESTION_TYPES, listQuestions, pickQuestion, pickQuestions, questions } from "../src/index.js";

describe("deck", () => {
  it("has at least 150 questions", () => {
    expect(questions.length).toBeGreaterThanOrEqual(150);
  });

  it("has unique ids", () => {
    expect(new Set(questions.map((q) => q.id)).size).toBe(questions.length);
  });

  it("has unique texts, ignoring case and punctuation", () => {
    const texts = questions.map((q) => q.text.toLowerCase().replace(/[^a-z0-9]+/g, " ").trim());
    expect(new Set(texts).size).toBe(questions.length);
  });

  it("tags every question with a known type and known, unrepeated categories", () => {
    for (const q of questions) {
      expect(QUESTION_TYPES).toContain(q.type);
      expect(q.categories.length).toBeGreaterThan(0);
      expect(new Set(q.categories).size).toBe(q.categories.length);
      for (const c of q.categories) expect(CATEGORIES).toContain(c);
    }
  });

  it("has questions for every type and category pair", () => {
    for (const type of QUESTION_TYPES) {
      for (const category of CATEGORIES) {
        expect(listQuestions({ type, category }).length, `${type} / ${category}`).toBeGreaterThan(0);
      }
    }
  });
});

describe("listQuestions", () => {
  it("returns the whole deck without a filter", () => {
    expect(listQuestions()).toEqual(questions);
  });

  it("filters by type and category together", () => {
    const found = listQuestions({ type: "newlywed-game", category: "food" });
    expect(found).toEqual(questions.filter((q) => q.type === "newlywed-game" && q.categories.includes("food")));
  });

  it("returns a copy, so callers cannot reorder the deck", () => {
    const first = questions[0];
    listQuestions().reverse();
    expect(questions[0]).toBe(first);
  });
});

describe("picking", () => {
  it("repeats the same pick for the same seed", () => {
    expect(pickQuestions(5, { seed: "friday" })).toEqual(pickQuestions(5, { seed: "friday" }));
    expect(pickQuestion({ seed: 7 })).toEqual(pickQuestion({ seed: 7 }));
  });

  it("matches the seeded example in the README", () => {
    const picked = pickQuestions(2, { type: "would-you-rather", category: "travel", seed: "friday" });
    expect(picked.map((q) => q.id)).toEqual(["wyr-003", "wyr-009"]);
  });

  it("varies across seeds", () => {
    const ids = new Set(Array.from({ length: 50 }, (_, seed) => pickQuestion({ seed })?.id));
    expect(ids.size).toBeGreaterThan(25);
  });

  it("respects the filter", () => {
    const picked = pickQuestions(5, { type: "guess-my-answer", category: "silly", seed: 1 });
    expect(picked).toHaveLength(5);
    for (const q of picked) {
      expect(q.type).toBe("guess-my-answer");
      expect(q.categories).toContain("silly");
    }
  });

  it("never repeats a question and caps at the number available", () => {
    const picked = pickQuestions(10_000, { seed: 1 });
    expect(picked.length).toBe(questions.length);
    expect(new Set(picked.map((q) => q.id)).size).toBe(questions.length);
  });

  it("works without a seed", () => {
    expect(questions).toContain(pickQuestion());
  });

  it("rejects a bad count", () => {
    expect(() => pickQuestions(0)).toThrow(RangeError);
    expect(() => pickQuestions(1.5)).toThrow(RangeError);
  });
});
