import { deck } from "./deck.js";

export const QUESTION_TYPES = ["would-you-rather", "newlywed-game", "guess-my-answer"] as const;
export type QuestionType = (typeof QUESTION_TYPES)[number];

export const CATEGORIES = [
  "food",
  "travel",
  "home",
  "romance",
  "habits",
  "memories",
  "future",
  "silly",
  "money",
  "entertainment",
] as const;
export type Category = (typeof CATEGORIES)[number];

export interface Question {
  readonly id: string;
  readonly type: QuestionType;
  readonly categories: readonly Category[];
  readonly text: string;
}

export interface QuestionFilter {
  type?: QuestionType;
  category?: Category;
}

export interface PickOptions extends QuestionFilter {
  /** Same seed + same filter = same pick. Leave out for a random pick. */
  seed?: string | number;
}

/** The whole deck. */
export const questions: readonly Question[] = deck;

/** Questions matching the filter, in deck order. No filter returns every question. */
export function listQuestions(filter: QuestionFilter = {}): Question[] {
  return questions.filter(
    (q) =>
      (filter.type === undefined || q.type === filter.type) &&
      (filter.category === undefined || q.categories.includes(filter.category)),
  );
}

/** Picks up to `count` different questions (fewer if the filter matches fewer). */
export function pickQuestions(count: number, options: PickOptions = {}): Question[] {
  if (!Number.isInteger(count) || count < 1) {
    throw new RangeError("count must be a whole number of 1 or more");
  }
  const pool = listQuestions(options);
  const random = options.seed === undefined ? Math.random : seededRandom(options.seed);
  const size = Math.min(count, pool.length);
  // Partial Fisher-Yates shuffle: only the first `size` slots are needed.
  for (let i = 0; i < size; i++) {
    const j = i + Math.floor(random() * (pool.length - i));
    [pool[i], pool[j]] = [pool[j], pool[i]];
  }
  return pool.slice(0, size);
}

/** Picks one question, or undefined if nothing matches the filter. */
export function pickQuestion(options: PickOptions = {}): Question | undefined {
  return pickQuestions(1, options)[0];
}

// FNV-1a hash of the seed feeding a mulberry32 generator.
function seededRandom(seed: string | number): () => number {
  let state = 0x811c9dc5;
  for (const char of String(seed)) {
    state = Math.imul(state ^ char.codePointAt(0)!, 0x01000193);
  }
  return () => {
    state = (state + 0x6d2b79f5) | 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
