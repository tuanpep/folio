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
            subtitle: Some("SQLite, migrations on startup, and a worker you can actually read.".into()),
            slug: "shipping-a-rust-api-without-the-ceremony".into(),
            tags: vec!["Rust".into(), "SQLite".into()],
            theme: CoverTheme::Ink,
            body: r#"The smallest useful API is the one you can boot on a laptop with no extra services. Folio keeps posts in SQLite, runs migrations when the process starts, and stores images on disk.

## What that buys you

- A draft, a schedule, and a public page share one table
- Cover cards are generated in-process, so a post is never imageless
- Social delivery is a queue with a status you can retry

```rust
let pool = db::connect(&config.database_url).await?;
db::migrate(&pool).await?;
```

The worker claims a queued row before it talks to Facebook. If the page token is missing, it still validates the Graph request and writes the payload down as a dry run. That is the whole point of being able to rehearse a publish.

Key takeaway: treat the social network as a side effect with a receipt, not as the place the essay lives.
"#
            .into(),
        },
        Sample {
            title: "The Facebook post should not be the blog post".into(),
            subtitle: Some("A hook, a few lines, a takeaway, then the link.".into()),
            slug: "the-facebook-post-should-not-be-the-blog-post".into(),
            tags: vec!["Writing".into(), "Facebook".into()],
            theme: CoverTheme::Ocean,
            body: r#"Pasting the opening section of an essay into a Page composer makes a wall of text. People scroll. The post that travels is shorter than the thing it points at.

## A shape that scans

- Open with the point, not the announcement
- Keep paragraphs to one or two sentences
- End with one takeaway and the canonical URL

When an API key is configured, Folio asks a model for that shape. When it is not, a deterministic formatter does the same job from the title, the headings, and the list items. Either way you can edit the caption before it is queued.

```text
Key takeaway: the essay stays on your site. The post is the invitation.
```

Read it on the blog, then decide what the Page should actually say.
"#
            .into(),
        },
    ]
}
