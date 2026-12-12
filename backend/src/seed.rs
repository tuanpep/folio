use crate::cover::{render_cover_png, CoverOptions, CoverTheme};
use crate::db::{self, NewPost};
use crate::error::AppError;
use crate::media;
use crate::state::AppState;

pub async fn seed_if_empty(state: &AppState) -> Result<(), AppError> {
    if db::count_posts(&state.db).await? > 0 {
        return Ok(());
    }
    for sample in samples() {
        let png = render_cover_png(&CoverOptions {
            title: sample.title.clone(),
            subtitle: sample.subtitle.clone(),
            tag: sample.tags.first().cloned(),
            theme: sample.theme,
            brand: state.config.site_name.clone(),
            background: None,
        })
        .map_err(AppError::internal)?;
        let cover = media::save_bytes(&state.config.media_dir, &png, "png").await?;
        let post = db::insert_post(
            &state.db,
            NewPost {
                title: sample.title,
                subtitle: sample.subtitle,
                slug: Some(sample.slug),
                body_markdown: sample.body,
                excerpt: None,
                cover_image_url: Some(cover),
                tags: sample.tags,
                theme: sample.theme.as_str().into(),
                allow_empty_body: false,
            },
        )
        .await?;
        db::mark_published(&state.db, &post.id).await?;
    }
    tracing::info!("seeded two sample posts");
    Ok(())
}

struct Sample {
    title: String,
    subtitle: Option<String>,
    slug: String,
    body: String,
    tags: Vec<String>,
    theme: CoverTheme,
}

fn samples() -> [Sample; 2] {
    [
        Sample {
            title: "Shipping a Rust API without the ceremony".into(),
            subtitle: Some("SQLite, migrations on startup, and a process you can actually read.".into()),
            slug: "shipping-a-rust-api-without-the-ceremony".into(),
            tags: vec!["Rust".into(), "SQLite".into()],
            theme: CoverTheme::Ink,
            body: r#"The smallest useful API is the one you can boot on a laptop with no extra services. Folio keeps posts in SQLite, runs migrations when the process starts, and stores images on disk.

## What that buys you

- A draft and a public page share one table
- Cover cards are generated in-process, so a post is never imageless
- The bot API uses the same posts the site already renders

```rust
let pool = db::connect(&config.database_url).await?;
db::migrate(&pool).await?;
```

Key takeaway: the essay lives in one row. Everything else is a view of that row.
"#
            .into(),
        },
        Sample {
            title: "A cover should be ready before the headline is".into(),
            subtitle: Some("1200 by 630, drawn from the title when you do not upload one.".into()),
            slug: "a-cover-should-be-ready-before-the-headline-is".into(),
            tags: vec!["Writing".into(), "Design".into()],
            theme: CoverTheme::Ocean,
            body: r#"An essay without an image looks unfinished in a feed and in a link preview. Folio draws a 1200×630 card from the title, the subtitle, and the first tag.

## A shape that scans

- Lead with the point, not the announcement
- Keep the subtitle to one sentence
- Let the cover carry the title when the photo is still missing

```text
ink, ocean, ember, forest, dusk
```

The same card is the Open Graph image. Upload a photo when you have one; until then the generated card is enough.
"#
            .into(),
        },
    ]
}
