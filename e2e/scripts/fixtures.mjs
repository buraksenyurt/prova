// Builds the answer key the tests check the app against. Every exam in
// exams/catalog.json goes through md2quiz, the same converter the app uses,
// with its catalog id. New exams are picked up without touching the tests.
import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");
const cache = join(here, "..", ".cache");
mkdirSync(cache, { recursive: true });

const catalog = JSON.parse(readFileSync(join(root, "exams", "catalog.json"), "utf8"));
const courses = catalog.courses ?? {};

execFileSync("cargo", ["build", "--quiet", "--bin", "md2quiz"], { cwd: root, stdio: "inherit" });
const md2quiz = join(root, "target", "debug", process.platform === "win32" ? "md2quiz.exe" : "md2quiz");

const exams = catalog.exams.map((entry) => {
  const out = join(cache, `${entry.id}.json`);
  execFileSync(md2quiz, [join(root, "exams", entry.file), "--id", entry.id, "-o", out], {
    cwd: root,
    // md2quiz reports to stderr; only a failure is worth showing.
    stdio: ["ignore", "ignore", "pipe"],
  });
  const quiz = JSON.parse(readFileSync(out, "utf8"));
  return {
    id: entry.id,
    title: entry.title,
    course: entry.course ?? null,
    theme: courses[entry.course]?.theme ?? null,
    catalogQuestions: entry.questions ?? null,
    questions: quiz.questions.map((q) => ({
      id: q.id,
      answer: q.answer,
      options: q.options.map((o) => o.id),
      hasExplanation: typeof q.explanation === "string" && q.explanation.trim() !== "",
    })),
  };
});

writeFileSync(join(cache, "exams.json"), JSON.stringify({ exams }, null, 2));
console.log(`fixtures: ${exams.length} exams, ${exams.reduce((n, e) => n + e.questions.length, 0)} questions`);
