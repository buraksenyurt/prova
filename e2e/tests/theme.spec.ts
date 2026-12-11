import { expect, test, type Page } from "@playwright/test";
import { currentQuestionId, exams, pick, questionById, startExam, wrongChoice } from "./support";

/** Hue in degrees of a CSS color ("rgb(...)", "rgba(...)" or "#rrggbb"). */
function hue(color: string): number {
  let r: number, g: number, b: number;
  const m = color.match(/rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)/);
  if (m) {
    [r, g, b] = [Number(m[1]), Number(m[2]), Number(m[3])];
  } else {
    const hex = color.trim().replace("#", "");
    [r, g, b] = [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16));
  }
  [r, g, b] = [r / 255, g / 255, b / 255];
  const max = Math.max(r, g, b);
  const d = max - Math.min(r, g, b);
  if (d === 0) return 0;
  const h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return (h * 60 + 360) % 360;
}

function hueDistance(a: string, b: string): number {
  const d = Math.abs(hue(a) - hue(b));
  return Math.min(d, 360 - d);
}

async function token(page: Page, name: string): Promise<string> {
  return page.evaluate((n) => getComputedStyle(document.documentElement).getPropertyValue(n).trim(), name);
}

// A selected option must never look like a verdict: in every course theme and
// in light and dark mode, its color stays clearly apart from "correct" (green)
// and "wrong" (red). An exam of each themed course is checked.
const byTheme = new Map<string, (typeof exams)[number]>();
for (const exam of exams) {
  if (exam.theme && !byTheme.has(exam.theme)) byTheme.set(exam.theme, exam);
}

for (const [theme, exam] of byTheme) {
  for (const scheme of ["light", "dark"] as const) {
    test(`${theme} theme (${scheme}): a selection does not look like a verdict`, async ({ page }) => {
      await page.addInitScript((s) => localStorage.setItem("prova:theme", s), scheme);
      await startExam(page, exam, { mode: "exam", shuffleQuestions: false, shuffleChoices: false });
      await expect(page.locator("html")).toHaveAttribute("data-domain", theme);
      await expect(page.locator("html")).toHaveAttribute("data-theme", scheme);

      const q = questionById(exam, await currentQuestionId(page));
      const picked = wrongChoice(q);
      await pick(page, picked);
      // Leave the option so no hover style is mixed in, and let the border
      // transition settle before reading the color.
      await page.mouse.move(0, 0);
      const main = page.getByTestId("question").locator(`li.choice[data-choice-id="${picked}"] .choice-main`);
      const select = await token(page, "--select");
      await expect
        .poll(() => main.evaluate((el) => getComputedStyle(el).borderTopColor))
        .toBe(await page.evaluate((c) => {
          const probe = document.createElement("i");
          probe.style.color = c;
          document.body.append(probe);
          const rgb = getComputedStyle(probe).color;
          probe.remove();
          return rgb;
        }, select));
      const border = await main.evaluate((el) => getComputedStyle(el).borderTopColor);

      const ok = await token(page, "--ok");
      const bad = await token(page, "--bad");
      expect(hueDistance(border, ok), `selection ${border} vs correct ${ok}`).toBeGreaterThanOrEqual(40);
      expect(hueDistance(border, bad), `selection ${border} vs wrong ${bad}`).toBeGreaterThanOrEqual(40);
    });
  }
}
