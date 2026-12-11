import { expect, test } from "@playwright/test";
import { exams } from "./support";

// Every exam in the catalog opens from its share link without converter
// warnings, with as many questions as the catalog and the answer key say.
for (const exam of exams) {
  test(`${exam.id} opens cleanly`, async ({ page }) => {
    await page.goto(`./?exam=${encodeURIComponent(exam.id)}`);
    const intro = page.getByTestId("intro");
    await expect(intro).toBeVisible();
    await expect(intro).toHaveAttribute("data-question-count", String(exam.questions.length));
    if (exam.catalogQuestions !== null) {
      expect(exam.questions.length).toBe(exam.catalogQuestions);
    }
    await expect(page.getByTestId("warnings")).toHaveCount(0);
    await expect(page.getByTestId("start")).toBeEnabled();
  });
}
