//! Developer IDE: the student's editor for a lesson.
//!
//! The context tab and the pebbles are the brief. A pebble can contain ordered steps.
//! Progress is the lesson files. Snowflake stays the warehouse.
//! See [[docs/adr/0017-lesson-git-and-marts]].
//! See [[docs/adr/0016-alpine-and-htmx]].
//! See [[docs/adr/0015-curriculum-directories]].
//! See [[docs/adr/0014-lesson-steps]].
//! See [[docs/adr/0013-developer-ide]].
//! See [[docs/adr/0007-axum-server-rendered-html]].

mod error;
mod git;
mod html;
mod lesson;
mod server;
mod steps;

pub use error::IdeError;
pub use server::{AppState, IdeConfig, SNOWFLAKE_URL, block_on_serve, router};
