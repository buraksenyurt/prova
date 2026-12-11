import { expect, test } from "@playwright/test";
import {
  choice,
  currentChoices,
  currentQuestionId,
  exams,
  finish,
  next,
  pick,
  questionById,
  readScore,
  wrongChoice,
} from "./support";
import { startExam } from "./support";

// Practice mode grades every answer on the spot. Each question of each exam is
// answered once correctly and once wrongly, with questions and options shuffled.
for (const exam of exams) {
  for (const answerRight of [true, false]) {
    const label = answerRight ? "correct answers are accepted" : "wrong answers are rejected";

    test(`${exam.id}: ${label}`, async ({ page }) => {
      await startExam(page, exam, { mode: "practice", shuffleQuestions: true, shuffleChoices: true });
      const total = exam.questions.length;

      for (let i = 0; i < total; i++) {
        const qid = await currentQuestionId(page);
        const q = questionById(exam, qid);
        const picked = answerRight ? q.answer : wrongChoice(q);
        await expect(currentChoices(page).locator("li.choice")).toHaveCount(q.options.length);

        await pick(page, picked);

        const feedback = page.getByTestId("question").locator(".feedback");
        await expect(feedback, `${qid} verdict`).toHaveAttribute("data-outcome", answerRight ? "ok" : "bad");
        await expect(choice(page, q.answer), `${qid} correct option marked`).toHaveClass(/\bcorrect\b/);
        if (!answerRight) {
          await expect(choice(page, picked), `${qid} picked option marked wrong`).toHaveClass(/\bwrong\b/);
        }
        const explanation = feedback.locator(".explanation");
        if (q.hasExplanation) {
          await expect(explanation.locator(".explanation-text"), `${qid} explanation`).toBeVisible();
        } else {
          await expect(explanation.locator(".explanation-text")).toHaveCount(0);
        }

        if (i + 1 < total) {
          await next(page, qid);
        }
      }

      await finish(page);
      const score = await readScore(page);
      expect(score).toEqual({
        correct: answerRight ? total : 0,
        wrong: answerRight ? 0 : total,
        empty: 0,
        total,
      });
    });
  }
}
