import { expect, test } from "@playwright/test";
import {
  currentQuestionId,
  exams,
  finish,
  next,
  pick,
  questionById,
  readScore,
  reviewOutcomes,
  startExam,
  wrongChoice,
} from "./support";

type Plan = "all-correct" | "all-wrong" | "mixed";

/** What to do with the i-th question shown: answer right, wrong, or skip it. */
function decide(plan: Plan, i: number): "ok" | "bad" | "empty" {
  if (plan === "all-correct") return "ok";
  if (plan === "all-wrong") return "bad";
  return (["ok", "bad", "ok", "empty"] as const)[i % 4];
}

// Exam simulation shows nothing until the end; the results must then count
// exactly the right answers, whatever order questions and options came in.
for (const exam of exams) {
  for (const plan of ["all-correct", "all-wrong", "mixed"] as const) {
    test(`${exam.id}: exam scores ${plan}`, async ({ page }) => {
      await startExam(page, exam, { mode: "exam", shuffleQuestions: true, shuffleChoices: true });
      const total = exam.questions.length;
      const expected = new Map<string, string>();

      for (let i = 0; i < total; i++) {
        const qid = await currentQuestionId(page);
        const q = questionById(exam, qid);
        const action = decide(plan, i);
        expected.set(qid, action);
        if (action !== "empty") {
          await pick(page, action === "ok" ? q.answer : wrongChoice(q));
        }
        // No verdict may leak before the exam is over.
        await expect(page.getByTestId("question").locator(".feedback")).toHaveCount(0);
        await expect(page.getByTestId("question").locator("li.choice.correct, li.choice.wrong")).toHaveCount(0);
        if (i + 1 < total) {
          await next(page, qid);
        }
      }

      await finish(page);
      const count = (o: string) => [...expected.values()].filter((v) => v === o).length;
      expect(await readScore(page)).toEqual({ correct: count("ok"), wrong: count("bad"), empty: count("empty"), total });
      expect(await reviewOutcomes(page)).toEqual(expected);
    });
  }
}

test("an unfinished exam survives a reload", async ({ page }) => {
  const exam = exams.find((e) => e.questions.length >= 4) ?? exams[0];
  await startExam(page, exam, { mode: "exam", shuffleQuestions: true, shuffleChoices: true });
  const answered: string[] = [];
  for (let i = 0; i < 3; i++) {
    const qid = await currentQuestionId(page);
    await pick(page, questionById(exam, qid).answer);
    answered.push(qid);
    await next(page, qid);
  }

  await page.goto("./");
  await page.getByTestId("resume").click();
  await expect(page.getByTestId("question")).toBeVisible();
  await expect(page.locator(".qmap-item.answered")).toHaveCount(3);
});
