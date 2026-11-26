//! Snowflake simulation: a browser catalog and a SQL worksheet over DataFusion.
//!
//! See [[docs/adr/0002-queryable-warehouse-and-facade-apps]],
//! [[docs/adr/0006-datafusion-and-rbt]], [[docs/adr/0007-axum-server-rendered-html]],
//! and [[docs/adr/0009-harborline-warehouse-layout]].

mod error;
mod html;
mod server;
mod session;

pub use error::SnowflakeError;
pub use server::{block_on_serve, load, router};

#[cfg(test)]
mod tests {
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use cds_world::{HarborlineProfile, generate_harborline};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn worksheet_reads_bronze_and_the_home_page_lists_databases() {
        let dir = tempfile::tempdir().unwrap();
        let run = dir.path().join("harborline");
        generate_harborline(
            &HarborlineProfile {
                seed: 7,
                months: 1,
                volume_divisor: 40,
            },
            &run,
        )
        .unwrap();
        let state = load(&run).await.unwrap();
        let count = state
            .ctx
            .sql("SELECT count(*) AS n FROM account")
            .await
            .unwrap()
            .collect()
            .await
            .unwrap();
        assert!(!count.is_empty());
        let events = state
            .ctx
            .sql("SELECT count(*) AS n FROM hbl_analytics_prod_ingest.web.event")
            .await
            .unwrap()
            .collect()
            .await
            .unwrap();
        assert!(!events.is_empty());

        let app = router(state);
        let response = app
            .clone()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body = String::from_utf8(body.to_vec()).unwrap();
        assert!(body.contains("hbl_analytics_prod_ingest"));
        assert!(body.contains("hbl_analytics_dev_mart"));
        assert!(body.contains("hbl_analytics_prod_mart"));
        assert!(body.contains("width: 15vw"));
        assert!(body.contains(r#"id="explorer""#));
        assert!(body.contains(r#"id="tab-sql""#));
        assert!(body.contains(r#"data-key="sql""#));
        assert!(body.contains("Bronze extracts. Every lesson reads this database."));
        assert!(body.contains("<details>"));
        assert!(!body.contains("<details open"));
        assert!(body.contains(r#"data-table="account""#));

        let preview = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/preview/hbl_analytics_prod_ingest/sfdc/product")
                    .header("x-workbench", "fragment")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(preview.status(), StatusCode::OK);
        let preview = preview.into_body().collect().await.unwrap().to_bytes();
        let preview = String::from_utf8(preview.to_vec()).unwrap();
        assert!(preview.contains("first 200 rows"));
        assert!(preview.contains("Relay"));

        let worksheet = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/worksheet")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .header("x-workbench", "fragment")
                    .body(Body::from("sql=SELECT+name+FROM+product+LIMIT+1"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(worksheet.status(), StatusCode::OK);
        let worksheet = worksheet.into_body().collect().await.unwrap().to_bytes();
        let worksheet = String::from_utf8(worksheet.to_vec()).unwrap();
        assert!(worksheet.contains("Relay"));
        assert!(!worksheet.contains("<html"));
    }
}
