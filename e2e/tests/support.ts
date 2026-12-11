import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, type Locator, type Page } from "@playwright/test";

export interface FixtureQuestion {
  id: string;
  answer: string;
  options: string[];
  hasExplanation: boolean;
}

export interface FixtureExam {
  id: string;
  title: string;
  course: string | null;
  theme: string | null;
  catalogQuestions: number | null;
  questions: FixtureQuestion[];
}

const cacheFile = join(dirname(fileURLToPath(import.meta.url)), "..", ".cache", "exams.json");
if (!existsSync(cacheFile)) {
  throw new Error("Answer key missing: run `npm run fixtures` (or `npm test`) in e2e/ first.");
}

/** Every exam in the catalog with its answer key, produced by md2quiz. */
export const exams: FixtureExam[] = JSON.parse(readFileSync(cacheFile, "utf8")).exams;

export function questionById(exam: FixtureExam, id: string): FixtureQuestion {
  const q = exam.questions.find((q) => q.id === id);
  if (!q) throw new Error(`${exam.id}: unknown question ${id}`);
  return q;
}

/** A choice of the question that is not the correct one. */
export function wrongChoice(q: FixtureQuestion): string {
  const c = q.options.find((o) => o !== q.answer);
  if (!c) throw new Error(`${q.id}: no wrong option`);
  return c;
}

export type Mode = "practice" | "exam";

export interface StartOptions {
  mode: Mode;
  shuffleQuestions: boolean;
  shuffleChoices: boolean;
}

/** Opens an exam through its share link and starts an attempt. */
export async function startExam(page: Page, exam: FixtureExam, opts: StartOptions): Promise<void> {
  await page.goto(`./?exam=${encodeURIComponent(exam.id)}`);
  const intro = page.getByTestId("intro");
  await expect(intro).toBeVisible();
  await page.getByTestId(`mode-${opts.mode}`).click();
  await page.getByTestId("shuffle-questions").setChecked(opts.shuffleQuestions);
  await page.getByTestId("shuffle-choices").setChecked(opts.shuffleChoices);
  if (opts.mode === "exam") {
    await page.getByTestId("time-limit").fill("0");
  }
  await page.getByTestId("start").click();
  await expect(page.getByTestId("question")).toBeVisible();
}

export function currentChoices(page: Page): Locator {
  return page.getByTestId("question").locator("ol.choices");
}

export async function currentQuestionId(page: Page): Promise<string> {
  const id = await currentChoices(page).getAttribute("data-question-id");
  if (!id) throw new Error("question card without data-question-id");
  return id;
}

export function choice(page: Page, choiceId: string): Locator {
  return currentChoices(page).locator(`li.choice[data-choice-id="${choiceId}"]`);
}

export async function pick(page: Page, choiceId: string): Promise<void> {
  await choice(page, choiceId).locator(".choice-main").click();
  await expect(choice(page, choiceId)).toHaveClass(/\bselected\b/);
}

/** Moves on; resolves once the next question is on screen. */
export async function next(page: Page, fromId: string): Promise<void> {
  await page.getByTestId("next").click();
  await expect(currentChoices(page)).not.toHaveAttribute("data-question-id", fromId);
}

/** Ends the attempt from the last question and waits for the results. */
export async function finish(page: Page): Promise<void> {
  await page.getByTestId("see-results").click();
  const confirm = page.getByTestId("confirm-finish");
  const score = page.getByTestId("score");
  await expect(confirm.or(score)).toBeVisible();
  if (await confirm.isVisible()) {
    await confirm.click();
  }
  await expect(score).toBeVisible();
}

export interface Score {
  correct: number;
  wrong: number;
  empty: number;
  total: number;
}

export async function readScore(page: Page): Promise<Score> {
  const score = page.getByTestId("score");
  const n = async (name: string) => Number(await score.getAttribute(`data-${name}`));
  return { correct: await n("correct"), wrong: await n("wrong"), empty: await n("empty"), total: await n("total") };
}

/** The outcome badge of every question in the results' review list, by question id. */
export async function reviewOutcomes(page: Page): Promise<Map<string, string>> {
  const items = page.locator("article.review-item");
  const out = new Map<string, string>();
  for (const item of await items.all()) {
    const id = await item.locator("ol.choices").getAttribute("data-question-id");
    const cls = (await item.getAttribute("class")) ?? "";
    const badge = ["ok", "bad", "empty"].find((b) => cls.split(/\s+/).includes(b)) ?? "?";
    if (id) out.set(id, badge);
  }
  return out;
}
