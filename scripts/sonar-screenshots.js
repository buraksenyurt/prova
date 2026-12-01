// Takes the SonarQube screenshots used in docs/CODE_QUALITY.md and the README.
//
// One-time setup (installs into .tools/, which git ignores):
//   npm install --prefix .tools playwright-core@1
//
// Usage (from the repository root):
//   SONAR_TOKEN=squ_... node scripts/sonar-screenshots.js
//
// Optional environment variables:
//   SONAR_URL       server address as seen from this machine (default http://localhost:9000)
//   SONAR_PROJECT   project key (default: sonar.projectKey in sonar-project.properties)
//   SONAR_BROWSER   installed browser channel: msedge (default), chrome, or "" for
//                   Playwright's own Chromium (npx playwright install chromium)
//   OUT_DIR         target folder (default docs/sonarqube)
//
// The token is sent as an Authorization header on every request, so it works on
// servers with sonar.forceAuthentication=true and never appears in a URL.
const fs = require('fs');
const path = require('path');

const root = path.resolve(__dirname, '..');
let chromium;
try {
  ({ chromium } = require(path.join(root, '.tools', 'node_modules', 'playwright-core')));
} catch {
  console.error('playwright-core is missing. Run once: npm install --prefix .tools playwright-core@1');
  process.exit(1);
}

const token = process.env.SONAR_TOKEN;
if (!token) {
  console.error('No token. Set SONAR_TOKEN.');
  process.exit(1);
}
const base = (process.env.SONAR_URL || 'http://localhost:9000').replace(/\/$/, '');
const project = process.env.SONAR_PROJECT ||
  (fs.readFileSync(path.join(root, 'sonar-project.properties'), 'utf8').match(/^sonar\.projectKey=(.+)$/m) || [])[1].trim();
const outDir = path.resolve(root, process.env.OUT_DIR || 'docs/sonarqube');
const channel = process.env.SONAR_BROWSER === undefined ? 'msedge' : process.env.SONAR_BROWSER;
const id = encodeURIComponent(project);

// [file, page, text whose top edge is the bottom of the image (null = fixed height), height]
const shots = [
  ['sonarqube-overview.png', `/dashboard?id=${id}&codeScope=overall`, 'Limited security analysis', 900],
  ['sonarqube-issues.png', `/project/issues?id=${id}&issueStatuses=OPEN%2CCONFIRMED`, null, 1000],
  ['sonarqube-coverage.png', `/component_measures?id=${id}&metric=coverage&view=tree&selected=${id}%3Asrc`, null, 1200],
];

(async () => {
  fs.mkdirSync(outDir, { recursive: true });
  const browser = await chromium.launch({ headless: true, ...(channel ? { channel } : {}) });
  const ctx = await browser.newContext({
    viewport: { width: 1440, height: 1200 },
    colorScheme: 'light',
    extraHTTPHeaders: { Authorization: 'Basic ' + Buffer.from(token + ':').toString('base64') },
  });
  const page = await ctx.newPage();

  for (const [file, url, cutText, height] of shots) {
    await page.goto(base + url, { waitUntil: 'networkidle' });
    await page.waitForTimeout(2000);

    // Drop the "upgrade" / "set up CI" banners so the project data starts at the top.
    await page.evaluate(() => {
      document.querySelectorAll('[role="alert"], [class*="Banner"], [class*="banner"]').forEach(e => {
        if (/latest SonarQube|set up analysis/i.test(e.textContent)) e.remove();
      });
    });
    for (const b of await page.locator('button[aria-label*="ismiss"], button[aria-label*="lose"]').all()) {
      try { if (await b.isVisible()) await b.click({ timeout: 1000 }); } catch { /* banner already gone */ }
    }
    await page.waitForTimeout(800);

    let h = height;
    if (cutText) {
      const box = await page.getByText(cutText).first().boundingBox().catch(() => null);
      if (box) h = Math.round(box.y - 24);
    }
    h = Math.min(h, 1200);
    await page.screenshot({ path: path.join(outDir, file), clip: { x: 0, y: 0, width: 1440, height: h } });
    console.log(`${path.relative(root, path.join(outDir, file))} (${h}px)`);
  }
  await browser.close();
})().catch(e => {
  console.error(e.message || e);
  process.exit(1);
});
