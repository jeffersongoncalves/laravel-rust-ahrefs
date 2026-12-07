![Laravel Rust Ahrefs](banners/laravel-rust-ahrefs.png)

# Laravel Rust Ahrefs

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-ahrefs?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-ahrefs/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-ahrefs/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-ahrefs/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-ahrefs?style=flat-square)](LICENSE.md)

[Ahrefs API v3](https://docs.ahrefs.com/docs/api/reference/introduction) client for [Laravel for Rust](https://laravel.com/rust): Site Explorer (domain rating, backlinks, referring domains, organic keywords, top pages) and Keywords Explorer (overview, matching terms, SERP overview).

Rust port of [jeffersongoncalves/laravel-ahrefs](https://github.com/jeffersongoncalves/laravel-ahrefs). The PHP package throws on a failed call; here it's an `Err`.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-ahrefs = { git = "https://github.com/jeffersongoncalves/laravel-rust-ahrefs" }
```

```rust
providers.add(laravel_rust_ahrefs::AhrefsServiceProvider);
```

| Env | Default | |
|---|---|---|
| `AHREFS_API_KEY` | empty | Sent as a bearer token |
| `AHREFS_BASE_URL` | `https://api.ahrefs.com/v3` | |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_ahrefs::{Ahrefs, Options};

async fn seo(ahrefs: Inject<Ahrefs>) -> laravel::Result<()> {
    let dr = ahrefs.domain_rating("laravel.com").await?;
    let links = ahrefs
        .backlinks("laravel.com", &Options { mode: Some("domain".into()), limit: Some(50), ..Options::default() })
        .await?;
    let pages = ahrefs
        .top_pages("laravel.com", &Options { country: Some("us".into()), ..Options::default() })
        .await?;
    let overview = ahrefs.keyword_overview(&["laravel", "rust"], Some("us")).await?;
    let ideas = ahrefs.keyword_suggestions("laravel", Some("us"), Some(20)).await?;
    let serp = ahrefs.serp_overview("laravel", None).await?;
    Ok(())
}
```

| Call | Options used |
|---|---|
| `domain_rating(target)` | |
| `backlinks`, `ref_domains` | `mode`, `limit` |
| `organic_keywords`, `top_pages` | `mode`, `country`, `limit` |
| `keyword_overview(keywords, country)`, `keyword_suggestions(keyword, country, limit)`, `serp_overview(keyword, country)` | |

`None` values aren't sent. Every call returns the API's JSON as `serde_json::Value`; `get` reaches any other endpoint.

## Errors

`Result<Value, AhrefsError>`: `Api { status, message, body }` with Ahrefs' `error` or `message`, `Http(..)`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
