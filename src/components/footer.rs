use leptos::prelude::*;

use crate::build_info::{VERSION, commit, commit_url, release_url, short_commit};
use crate::i18n::use_i18n;

/// A quiet line at the bottom of every page: version (links to its release
/// notes) and, for CI builds, the commit it was built from.
#[component]
pub fn AppFooter() -> impl IntoView {
    let i18n = use_i18n();
    let full = commit();
    let commit_link = full.and_then(|id| {
        short_commit(id).map(|short| {
            view! {
                " · "
                <a
                    href=commit_url(id)
                    target="_blank"
                    rel="noopener"
                    title=move || i18n.t().build_commit
                >
                    <code>{short}</code>
                </a>
            }
        })
    });
    view! {
        <footer class="app-footer">
            <div
                class="container footer-inner"
                data-testid="version"
                data-version=VERSION
                data-commit=full.and_then(short_commit).unwrap_or_default()
            >
                <a href=release_url() target="_blank" rel="noopener" title=move || i18n.t().release_notes>
                    "Prova v"
                    {VERSION}
                </a>
                {commit_link}
            </div>
        </footer>
    }
}
