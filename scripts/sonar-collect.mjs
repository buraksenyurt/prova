// Collects the result of the last SonarQube analysis into one JSON file, so
// the quality-report skill and its agents work from the same numbers.
//
// Usage (from the repository root, after scripts/sonar-scan.ps1 or .sh):
//   node scripts/sonar-collect.mjs [--wait] [--out .scannerwork/prova-quality.json]
//
//   --wait  first waits for the background task of the last scan
//           (.scannerwork/report-task.txt) to finish on the server.
//
// Environment: SONAR_TOKEN (required), SONAR_URL (default http://localhost:9000).
// No dependencies; needs Node 18+ (global fetch). The token is sent as a header
// and never written to the output.
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const args = process.argv.slice(2);
const wait = args.includes("--wait");
const outArg = args.indexOf("--out");
const out = resolve(root, outArg >= 0 ? args[outArg + 1] : ".scannerwork/prova-quality.json");

const token = process.env.SONAR_TOKEN;
if (!token) fail("No token. Set SONAR_TOKEN.");
const base = (process.env.SONAR_URL || "http://localhost:9000").replace(/\/$/, "");
const project = readFileSync(join(root, "sonar-project.properties"), "utf8").match(/^sonar\.projectKey=(.+)$/m)?.[1].trim();
if (!project) fail("sonar.projectKey not found in sonar-project.properties.");

const auth = { Authorization: "Basic " + Buffer.from(`${token}:`).toString("base64") };

async function api(path) {
  const res = await fetch(base + path, { headers: auth });
  if (!res.ok) fail(`${path} -> HTTP ${res.status}`);
  return res.json();
}

function fail(msg) {
  console.error(`sonar-collect: ${msg}`);
  process.exit(1);
}

async function waitForTask() {
  const file = join(root, ".scannerwork", "report-task.txt");
  if (!existsSync(file)) fail("No .scannerwork/report-task.txt; run the scan first.");
  const id = readFileSync(file, "utf8").match(/^ceTaskId=(.+)$/m)?.[1].trim();
  if (!id) fail("ceTaskId missing in report-task.txt.");
  for (let i = 0; i < 100; i++) {
    const { task } = await api(`/api/ce/task?id=${encodeURIComponent(id)}`);
    if (task.status === "SUCCESS") return;
    if (task.status === "FAILED" || task.status === "CANCELED") fail(`analysis task ${id} ended ${task.status}`);
    await new Promise((r) => setTimeout(r, 3000));
  }
  fail(`analysis task ${id} did not finish in 5 minutes`);
}

/** Every file under dir (recursively) whose name ends with ext. */
function files(dir, ext) {
  if (!existsSync(dir)) return [];
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? files(join(dir, e.name), ext) : e.name.endsWith(ext) ? [join(dir, e.name)] : [],
  );
}

const count = (paths, re) => paths.reduce((n, p) => n + (readFileSync(p, "utf8").match(re) ?? []).length, 0);

if (wait) await waitForTask();

const id = encodeURIComponent(project);
const metricKeys = [
  "alert_status", "bugs", "vulnerabilities", "code_smells", "security_hotspots",
  "sqale_index", "sqale_debt_ratio", "coverage", "duplicated_lines_density",
  "ncloc", "files", "functions", "ncloc_language_distribution",
  "reliability_rating", "security_rating", "sqale_rating", "security_review_rating",
  "new_coverage", "new_duplicated_lines_density", "new_violations",
].join(",");

const [status, analyses, gate, measures, tree, open, fresh] = await Promise.all([
  api("/api/system/status"),
  api(`/api/project_analyses/search?project=${id}&ps=1`),
  api(`/api/qualitygates/project_status?projectKey=${id}`),
  api(`/api/measures/component?component=${id}&metricKeys=${metricKeys}`),
  api(`/api/measures/component_tree?component=${id}&metricKeys=coverage,ncloc&qualifiers=DIR,FIL&ps=500`),
  api(`/api/issues/search?componentKeys=${id}&resolved=false&ps=500`),
  api(`/api/issues/search?componentKeys=${id}&resolved=false&inNewCodePeriod=true&ps=500`),
]);

const value = (m) => m.value ?? m.period?.value ?? null;
const issue = (i) => ({
  key: i.key,
  rule: i.rule,
  file: i.component.split(":").slice(1).join(":"),
  line: i.line ?? null,
  message: i.message,
  effort: i.effort ?? null,
  impacts: (i.impacts ?? []).map((x) => `${x.softwareQuality}/${x.severity}`),
});

const clippy = existsSync(join(root, "clippy.json"))
  ? (readFileSync(join(root, "clippy.json"), "utf8").match(/"reason":"compiler-message"/g) ?? []).length
  : null;

const snapshot = {
  generatedAt: new Date().toISOString(),
  server: status.version,
  project,
  analysis: analyses.analyses[0]
    ? { date: analyses.analyses[0].date, revision: analyses.analyses[0].revision ?? null }
    : null,
  gate: {
    status: gate.projectStatus.status,
    conditions: gate.projectStatus.conditions.map((c) => ({
      metric: c.metricKey,
      status: c.status,
      comparator: c.comparator,
      threshold: c.errorThreshold,
      actual: c.actualValue,
    })),
  },
  measures: Object.fromEntries(measures.component.measures.map((m) => [m.metric, value(m)])),
  coverage: tree.components
    .map((c) => ({
      path: c.path,
      kind: c.qualifier === "DIR" ? "dir" : "file",
      ...Object.fromEntries(c.measures.map((m) => [m.metric, value(m)])),
    }))
    .sort((a, b) => a.path.localeCompare(b.path)),
  issues: open.issues.map(issue),
  newIssues: fresh.issues.map(issue),
  clippyWarnings: clippy,
  tests: {
    unit: count(files(join(root, "src"), ".rs"), /#\[test\]/g),
    integration: count(files(join(root, "tests"), ".rs"), /#\[test\]/g),
    e2eFiles: files(join(root, "e2e", "tests"), ".spec.ts").length,
  },
};

writeFileSync(out, JSON.stringify(snapshot, null, 2) + "\n");
const m = snapshot.measures;
console.log(
  `gate ${snapshot.gate.status} · coverage ${m.coverage}% (new ${m.new_coverage ?? "-"}%) · ` +
    `issues ${snapshot.issues.length} (new ${snapshot.newIssues.length}) · → ${out}`,
);
