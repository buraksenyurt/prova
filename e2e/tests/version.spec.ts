import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";

const cargoToml = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "..", "..", "Cargo.toml"), "utf8");
const version = cargoToml.match(/^version\s*=\s*"([^"]+)"/m)?.[1];

// The footer names the build: the Cargo.toml version and, for CI builds, the
// commit (PROVA_COMMIT is set for both the build and the tests there).
test("footer shows the version and commit of this build", async ({ page }) => {
  expect(version, "version in Cargo.toml").toBeTruthy();
  await page.goto("./");
  const footer = page.getByTestId("version");
  await expect(footer).toHaveAttribute("data-version", version!);
  await expect(footer).toContainText(`v${version}`);
  await expect(footer.locator("a").first()).toHaveAttribute("href", new RegExp(`/releases/tag/v${version!.replace(/\./g, "\\.")}$`));

  const commit = process.env.PROVA_COMMIT?.trim().slice(0, 7);
  if (commit) {
    await expect(footer).toHaveAttribute("data-commit", commit);
    await expect(footer.locator("code")).toHaveText(commit);
  }
});
