//! Exams shipped with the app.
//!
//! `exams/catalog.json` lists them; each entry points to an exam file (exam
//! Markdown or quiz JSON) next to it. Trunk copies the folder into the build,
//! so adding an exam is a new file plus a catalog entry, no code change. Later
//! the catalog URL can point to a service instead.

use std::collections::HashMap;

use serde::Deserialize;

use super::{LoadError, LoadedQuiz, LocalFuture, Origin, QuizSource, fetch_text, from_text};
use crate::dto::SchemaError;

/// Relative to the page, so it works under any base path (Pages, release zip).
pub const CATALOG_URL: &str = "exams/catalog.json";

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CatalogEntry {
    /// Must equal the quiz id inside the file (history is stored per id).
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub course: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    /// Path relative to the catalog file.
    pub file: String,
    #[serde(default)]
    pub questions: Option<usize>,
    /// `beginner`, `intermediate` or `advanced`; see [`CatalogEntry::level`].
    #[serde(default)]
    pub level: Option<String>,
    /// Estimated time to solve, in minutes.
    #[serde(default)]
    pub minutes: Option<u32>,
    /// Exam-level tags. Use the same names as the questions' `topics` so
    /// recommendations can match weak topics with exams.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Domain theme key, taken from the catalog's `courses` section; see
    /// [`CatalogEntry::theme`].
    #[serde(skip)]
    pub theme: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Beginner,
    Intermediate,
    Advanced,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Beginner, Level::Intermediate, Level::Advanced];

    pub fn key(self) -> &'static str {
        match self {
            Level::Beginner => "beginner",
            Level::Intermediate => "intermediate",
            Level::Advanced => "advanced",
        }
    }

    pub fn from_key(key: &str) -> Option<Level> {
        Level::ALL
            .into_iter()
            .find(|l| l.key() == key.trim().to_ascii_lowercase())
    }
}

/// Color theme of a subject area (course). The colors live in `style.css`
/// under `[data-domain="<key>"]`; the catalog only assigns the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainTheme {
    Java,
    CSharp,
    Ai,
    Rust,
    Default,
}

impl DomainTheme {
    pub const ALL: [DomainTheme; 5] = [
        DomainTheme::Java,
        DomainTheme::CSharp,
        DomainTheme::Ai,
        DomainTheme::Rust,
        DomainTheme::Default,
    ];

    pub fn key(self) -> &'static str {
        match self {
            DomainTheme::Java => "java",
            DomainTheme::CSharp => "csharp",
            DomainTheme::Ai => "ai",
            DomainTheme::Rust => "rust",
            DomainTheme::Default => "default",
        }
    }

    pub fn from_key(key: &str) -> Option<DomainTheme> {
        DomainTheme::ALL
            .into_iter()
            .find(|t| t.key() == key.trim().to_ascii_lowercase())
    }
}

/// Per-course settings, keyed by the course name as written in the entries.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CourseConfig {
    #[serde(default)]
    pub theme: Option<String>,
}

#[derive(Deserialize)]
struct CatalogFile {
    #[serde(default)]
    courses: HashMap<String, CourseConfig>,
    exams: Vec<CatalogEntry>,
}

pub fn parse_catalog(text: &str) -> Result<Vec<CatalogEntry>, SchemaError> {
    Ok(parse_catalog_file(text)?.exams)
}

/// Parses the catalog and copies each course's theme onto its entries.
fn parse_catalog_file(text: &str) -> Result<CatalogFile, SchemaError> {
    let mut file = serde_json::from_str::<CatalogFile>(text)?;
    for e in &mut file.exams {
        e.theme = e
            .course
            .as_deref()
            .and_then(|c| file.courses.get(c))
            .and_then(|c| c.theme.clone());
    }
    Ok(file)
}

impl CatalogEntry {
    /// Unknown values are ignored here (and rejected by the catalog test), so
    /// a typo never hides the whole catalog.
    pub fn level(&self) -> Option<Level> {
        self.level.as_deref().and_then(Level::from_key)
    }

    /// Unknown theme keys are ignored here (and rejected by the catalog test).
    pub fn theme(&self) -> Option<DomainTheme> {
        self.theme.as_deref().and_then(DomainTheme::from_key)
    }

    /// URL of the exam file, resolved against the catalog URL.
    pub fn url(&self, catalog_url: &str) -> String {
        if self.file.contains("://") || self.file.starts_with('/') {
            return self.file.clone();
        }
        let dir = catalog_url.rfind('/').map_or("", |i| &catalog_url[..=i]);
        format!("{dir}{}", self.file.trim_start_matches("./"))
    }
}

pub async fn fetch_catalog(catalog_url: &str) -> Result<Vec<CatalogEntry>, LoadError> {
    let text = fetch_text(catalog_url).await?;
    parse_catalog(&text).map_err(LoadError::Schema)
}

pub struct CatalogSource {
    pub entry: CatalogEntry,
    pub catalog_url: String,
}

impl QuizSource for CatalogSource {
    fn load(&self) -> LocalFuture<Result<LoadedQuiz, LoadError>> {
        let url = self.entry.url(&self.catalog_url);
        let title = self.entry.title.clone();
        let id = self.entry.id.clone();
        Box::pin(async move {
            let text = fetch_text(&url).await?;
            from_text(text, Origin::Catalog { id, title, url })
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn entry_urls() {
        let e = CatalogEntry {
            id: "x".into(),
            title: "X".into(),
            course: None,
            description: None,
            file: "./a.md".into(),
            questions: None,
            level: Some("Intermediate".into()),
            minutes: None,
            tags: vec![],
            theme: None,
        };
        assert_eq!(e.level(), Some(Level::Intermediate));
        assert_eq!(e.url("exams/catalog.json"), "exams/a.md");
        assert_eq!(e.url("catalog.json"), "a.md");
    }

    #[test]
    fn course_themes_reach_entries() {
        let text = r#"{
            "courses": { "Java": { "theme": "Java" }, "Misc": {} },
            "exams": [
                { "id": "a", "title": "A", "course": "Java", "file": "a.md" },
                { "id": "b", "title": "B", "course": "Misc", "file": "b.md" },
                { "id": "c", "title": "C", "file": "c.md" }
            ]
        }"#;
        let list = parse_catalog(text).unwrap();
        assert_eq!(list[0].theme(), Some(DomainTheme::Java));
        assert_eq!(list[1].theme(), None);
        assert_eq!(list[2].theme(), None);
        // The section is optional.
        let plain = parse_catalog(r#"{ "exams": [] }"#).unwrap();
        assert!(plain.is_empty());
    }

    /// Every course in the `courses` section must exist and use a known theme.
    #[test]
    fn shipped_course_themes_are_valid() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/exams/catalog.json");
        let file = parse_catalog_file(&std::fs::read_to_string(path).unwrap()).unwrap();
        for (course, cfg) in &file.courses {
            assert!(
                file.exams.iter().any(|e| e.course.as_deref() == Some(course)),
                "courses: {course:?} matches no exam's course"
            );
            if let Some(t) = &cfg.theme {
                assert!(
                    DomainTheme::from_key(t).is_some(),
                    "{course}: unknown theme {t:?} (java/csharp/ai/rust/default)"
                );
            }
        }
    }

    /// Every shipped exam must load without warnings, with answers, and with
    /// the id and question count the catalog promises. Runs in CI on each push.
    #[test]
    fn shipped_exams_are_valid() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/exams/");
        let catalog =
            parse_catalog(&std::fs::read_to_string(format!("{root}catalog.json")).unwrap())
                .unwrap();
        assert!(!catalog.is_empty());
        let mut ids = HashSet::new();
        for entry in &catalog {
            assert!(ids.insert(entry.id.clone()), "duplicate id {}", entry.id);
            if let Some(l) = &entry.level {
                assert!(
                    Level::from_key(l).is_some(),
                    "{}: unknown level {l:?} (beginner/intermediate/advanced)",
                    entry.id
                );
            }
            assert!(
                entry.minutes.is_none_or(|m| m > 0),
                "{}: minutes must be positive",
                entry.id
            );
            assert!(
                entry.tags.iter().all(|t| !t.trim().is_empty()),
                "{}: empty tag",
                entry.id
            );
            let text = std::fs::read_to_string(format!("{root}{}", entry.file))
                .unwrap_or_else(|e| panic!("{}: {e}", entry.file));
            // Exactly the path the app takes when a catalog card is clicked.
            let origin = Origin::Catalog {
                id: entry.id.clone(),
                title: entry.title.clone(),
                url: entry.url(CATALOG_URL),
            };
            let loaded =
                from_text(text, origin).unwrap_or_else(|e| panic!("{}: {e:?}", entry.file));
            assert!(
                loaded.warnings.is_empty(),
                "{}: {:?}",
                entry.file,
                loaded.warnings
            );
            let parsed = loaded.parsed;
            // Leftovers of a broken HTML comment would show up as text.
            let texts = parsed
                .quiz
                .description
                .iter()
                .chain(parsed.quiz.questions.iter().map(|q| &q.stem));
            for t in texts {
                assert!(
                    !t.contains("<!--") && !t.contains("-->"),
                    "{}: stray HTML comment in {t:?}",
                    entry.file
                );
            }
            assert_eq!(
                parsed.quiz.id, entry.id,
                "{}: id must match the catalog",
                entry.file
            );
            let key = parsed
                .key
                .unwrap_or_else(|| panic!("{}: no answers", entry.file));
            assert_eq!(key.len(), parsed.quiz.questions.len());
            if let Some(n) = entry.questions {
                assert_eq!(
                    parsed.quiz.questions.len(),
                    n,
                    "{}: question count",
                    entry.file
                );
            }
            // Images referenced with relative paths must exist in the folder.
            let file_dir = entry.file.rfind('/').map_or("", |i| &entry.file[..=i]);
            for q in &parsed.quiz.questions {
                for (i, _) in q.stem.match_indices("](./") {
                    let rest = &q.stem[i + 4..];
                    let path = &rest[..rest.find(')').unwrap()];
                    assert!(
                        std::path::Path::new(&format!("{root}{file_dir}{path}")).exists(),
                        "{}: missing {path}",
                        entry.file
                    );
                }
            }
        }
    }
}
