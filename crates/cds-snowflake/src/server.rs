use std::net::SocketAddr;

use axum::Router;
use axum::extract::{Form, Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use datafusion::arrow::array::ArrayRef;
use datafusion::prelude::SessionContext;
use serde::Deserialize;

use cds_world::catalog::{Catalog, INGEST_DATABASE};

use crate::error::SnowflakeError;
use crate::html;
use crate::session::open_session;

const PREVIEW_ROWS: usize = 200;
const WORKSHEET_ROWS: usize = 200;

#[derive(Clone)]
pub struct AppState {
    pub run_label: String,
    pub run_dir: std::path::PathBuf,
    pub catalog: Catalog,
    pub ctx: SessionContext,
}

pub async fn load(dir: &std::path::Path) -> Result<AppState, SnowflakeError> {
    let (ctx, catalog) = open_session(dir).await?;
    Ok(AppState {
        run_label: dir.display().to_string(),
        run_dir: dir.to_path_buf(),
        catalog,
        ctx,
    })
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(home))
        .route("/worksheet", get(home).post(worksheet_post))
        .route("/preview/{database}/{schema}/{table}", get(preview))
        .with_state(state)
}

pub async fn serve(dir: &std::path::Path, port: u16) -> Result<(), SnowflakeError> {
    let state = load(dir).await?;
    let app = router(state);
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("Snowflake at http://{address}/");
    axum::serve(listener, app)
        .await
        .map_err(|error| SnowflakeError::Message(error.to_string()))?;
    Ok(())
}

pub fn block_on_serve(dir: &std::path::Path, port: u16) -> Result<(), SnowflakeError> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    runtime.block_on(serve(dir, port))
}

async fn home(State(state): State<AppState>) -> Html<String> {
    Html(html::workbench(
        &state.run_label,
        &state.catalog,
        "",
        &context_note(),
        "",
    ))
}

async fn preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((database, schema, table)): Path<(String, String, String)>,
) -> impl IntoResponse {
    if !table_exists(&state.catalog, &database, &schema, &table) {
        let body = html::error_block("That table is not in this run.");
        return match wants_fragment(&headers) {
            true => (StatusCode::NOT_FOUND, Html(body)).into_response(),
            false => (
                StatusCode::NOT_FOUND,
                Html(html::fallback("Missing table", &body)),
            )
                .into_response(),
        };
    }
    let sql = format!(
        "SELECT * FROM {} LIMIT {PREVIEW_ROWS}",
        quote_ref(&database, &schema, &table)
    );
    match query(&state.ctx, &sql, PREVIEW_ROWS).await {
        Ok(rendered) => {
            let body = html::preview_body(&database, &schema, &table, &rendered.html);
            match wants_fragment(&headers) {
                true => Html(body).into_response(),
                false => Html(html::fallback(&table, &body)).into_response(),
            }
        }
        Err(error) => {
            let body = html::error_block(&error);
            match wants_fragment(&headers) {
                true => (StatusCode::BAD_REQUEST, Html(body)).into_response(),
                false => {
                    (StatusCode::BAD_REQUEST, Html(html::fallback(&table, &body))).into_response()
                }
            }
        }
    }
}

#[derive(Deserialize)]
struct QueryForm {
    sql: String,
}

async fn worksheet_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<QueryForm>,
) -> impl IntoResponse {
    let results = if form.sql.trim().is_empty() {
        html::message("Enter a SQL statement.")
    } else {
        match query(&state.ctx, form.sql.trim(), WORKSHEET_ROWS).await {
            Ok(rendered) => {
                let mut table = rendered.html;
                if identity_erasure(form.sql.trim(), &rendered.rows, rendered.truncated)
                    && mark_identity_erasure(&state.run_dir)
                {
                    table.push_str(html::erasure_banner());
                }
                table
            }
            Err(error) => html::error_block(&error),
        }
    };
    if wants_fragment(&headers) {
        return Html(results).into_response();
    }
    Html(html::workbench(
        &state.run_label,
        &state.catalog,
        &form.sql,
        &context_note(),
        &results,
    ))
    .into_response()
}

fn context_note() -> String {
    format!("Default context is {INGEST_DATABASE}.sfdc. Qualify other databases and schemas.")
}

fn wants_fragment(headers: &HeaderMap) -> bool {
    headers
        .get("x-workbench")
        .and_then(|value| value.to_str().ok())
        == Some("fragment")
}

fn table_exists(catalog: &Catalog, database: &str, schema: &str, table: &str) -> bool {
    catalog.databases.iter().any(|item| {
        item.name == database
            && item.schemas.iter().any(|item| {
                item.name == schema && item.tables.iter().any(|item| item.name == table)
            })
    })
}

struct RenderedQuery {
    html: String,
    rows: Vec<Vec<String>>,
    truncated: bool,
}

/// The identity-erasure trophy: the SQL names `DELETED`, and the result is either
/// the 33 scrubbed rows or a one-cell count of 33. A truncated grid does not count.
pub(crate) fn identity_erasure(sql: &str, rows: &[Vec<String>], truncated: bool) -> bool {
    if truncated || !sql.to_ascii_uppercase().contains("DELETED") {
        return false;
    }
    let counted = rows.len() == 1 && rows[0].len() == 1 && rows[0][0] == "33";
    let listed = rows.len() == 33
        && rows
            .iter()
            .any(|row| row.iter().any(|cell| cell == "DELETED"));
    counted || listed
}

fn mark_identity_erasure(run_dir: &std::path::Path) -> bool {
    let meta = run_dir.join("meta");
    if std::fs::create_dir_all(&meta).is_err() {
        return false;
    }
    std::fs::write(meta.join("identity-erasure.found"), "33\n").is_ok()
}

async fn query(ctx: &SessionContext, sql: &str, cap: usize) -> Result<RenderedQuery, String> {
    let frame = ctx.sql(sql).await.map_err(|error| error.to_string())?;
    let frame = frame
        .limit(0, Some(cap))
        .map_err(|error| error.to_string())?;
    let batches = frame.collect().await.map_err(|error| error.to_string())?;
    if batches.is_empty() {
        return Ok(RenderedQuery {
            html: html::message("No rows."),
            rows: Vec::new(),
            truncated: false,
        });
    }
    let schema = batches[0].schema();
    let columns: Vec<String> = schema
        .fields()
        .iter()
        .map(|field| field.name().clone())
        .collect();
    let mut rows = Vec::new();
    for batch in &batches {
        if rows.len() >= cap {
            break;
        }
        let columns: Vec<ArrayRef> = batch.columns().to_vec();
        rows.extend(html::cells(&columns, cap - rows.len()));
    }
    let truncated = rows.len() >= cap;
    let html = html::result_table(&columns, &rows, cap, truncated);
    Ok(RenderedQuery {
        html,
        rows,
        truncated,
    })
}

fn quote_ref(database: &str, schema: &str, table: &str) -> String {
    format!(
        "{}.{}.{}",
        quote_ident(database),
        quote_ident(schema),
        quote_ident(table)
    )
}

fn quote_ident(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::identity_erasure;

    fn row(cells: &[&str]) -> Vec<String> {
        cells.iter().map(|cell| (*cell).to_string()).collect()
    }

    #[test]
    fn identity_erasure_matches_the_thirty_three_rows_or_the_count() {
        let listed: Vec<Vec<String>> = (0..33).map(|_| row(&["DELETED", "acct"])).collect();
        assert!(identity_erasure(
            "select name from account where name = 'DELETED'",
            &listed,
            false
        ));
        assert!(identity_erasure(
            "select count(*) as n where name = 'deleted'",
            &[row(&["33"])],
            false
        ));
        assert!(!identity_erasure(
            "select name from account",
            &listed,
            false
        ));
        assert!(!identity_erasure(
            "select name from account where name = 'DELETED'",
            &listed,
            true
        ));
        assert!(!identity_erasure(
            "select count(*) as n where name = 'DELETED'",
            &[row(&["32"])],
            false
        ));
        assert!(!identity_erasure(
            "select count(*) as n where name = 'DELETED'",
            &[row(&["33", "extra"])],
            false
        ));
        let short: Vec<Vec<String>> = (0..32).map(|_| row(&["DELETED"])).collect();
        assert!(!identity_erasure(
            "select name where name = 'DELETED'",
            &short,
            false
        ));
    }
}
