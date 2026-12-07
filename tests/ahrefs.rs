use laravel::config::Env;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_rust_ahrefs::{Ahrefs, AhrefsConfig, AhrefsError, Options};
use serde_json::json;

fn ahrefs() -> Ahrefs {
    Ahrefs::new(AhrefsConfig {
        token: "key".into(),
        ..AhrefsConfig::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn builds_queries() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "domain_rating": { "domain_rating": 91 } }));
            let ahrefs = ahrefs();
            let dr = ahrefs.domain_rating("laravel.com").await?;
            assert_eq!(dr["domain_rating"]["domain_rating"], 91);
            ahrefs
                .backlinks("laravel.com", &Options { mode: Some("domain".into()), country: Some("us".into()), limit: Some(5) })
                .await?;
            ahrefs
                .top_pages("laravel.com", &Options { country: Some("br".into()), ..Options::default() })
                .await?;
            ahrefs.keyword_overview(&["laravel", "rust"], Some("us")).await?;

            let sent = http.sent();
            assert_eq!(sent[0].url(), "https://api.ahrefs.com/v3/site-explorer/domain-rating?target=laravel.com");
            assert_eq!(sent[0].header("authorization"), Some("Bearer key"));
            assert_eq!(
                sent[1].url(),
                "https://api.ahrefs.com/v3/site-explorer/backlinks?target=laravel.com&mode=domain&limit=5"
            );
            assert_eq!(sent[2].url(), "https://api.ahrefs.com/v3/site-explorer/top-pages?target=laravel.com&country=br");
            assert_eq!(
                sent[3].url(),
                "https://api.ahrefs.com/v3/keywords-explorer/overview?keywords=laravel%2Crust&country=us"
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn reports_errors() {
    app()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response()
                    .status(403)
                    .json(json!({ "error": "Insufficient plan" })),
            );
            match ahrefs().serp_overview("laravel", None).await {
                Err(AhrefsError::Api {
                    status, message, ..
                }) => {
                    assert_eq!((status, message.as_str()), (403, "Insufficient plan"));
                }
                other => panic!("{other:?}"),
            }
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
