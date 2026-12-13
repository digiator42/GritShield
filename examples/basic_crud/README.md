# basic_crud

A small social-media API that demonstrates GritShield's ORM (SeaORM entities + generated repository DSL).

## Run

```sh
cd examples/basic_crud
cargo run
```

`DATABASE_URL` comes from `.env` (`sqlite://app.db?mode=rwc`). `migrations/0001_create_users_tables.sql` is applied automatically on startup. Demo data is optional: uncomment `seed_social_media_if_empty(...)` in `src/main.rs`.

Server: `http://127.0.0.1:8080`; admin UI: `/admin`.

## ORM syntax

Models — `src/models/user.rs`:

```rust
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize, GritModel)]
#[sea_orm(table_name = "users")]
pub struct Model { /* id: i64, email, username, created_at, updated_at */ }

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation, GritRelation)]
#[grit(table = "users")]
pub enum Relation { /* has_many / belongs_to */ }
```

Repository — `src/repositories/user.rs`:

```rust
#[derive(Clone, GritAdmin, GritComponent)]
#[repository(
    searchable = ["username", "email"], 
    grid_columns = ["id", "email"], 
    read_only = ["created_at"]
)]
pub struct UserRepository { pub db: DatabaseConnection }
```

Queries — `src/controllers/info.rs`:

```rust
user_repo.find_by_email("user_1@example.com").with_posts().with_comments().await?;
user_repo.find_by_email("user_1@example.com")
    .with_posts_nested(|q| q.with_comments_nested(|q| q.with_user())).await?;
post_repo.find_by_id(2).with_user().with_comments().await?;
comment_repo.find_one_by_id(1).with_user().await?;          // belongs_to on a single-record query

user_repo.find_all_sorted(vec![Sort::desc("created_at".into())]).await?;
user_repo.find_all_paginated(PageRequest::new(0, 5).with_sort(vec![Sort::asc("id".into())])).await?;

user_repo.find().where_contains(user::Column::Email, "@example.com")
    .where_gt(user::Column::Id, 3).fetch().await?;
post_repo.find_by_id_between(1, 10)
    .where_in(post::Column::UserId, vec![1, 2, 3]).fetch().await?;
user_repo.query().where_gt(user::Column::Id, 3).fetch().await?;  // standalone QueryBuilder
```

Every field also generates `find_by_*`, `find_one_by_*`, `exists_by_*`, `delete_by_*`, `count_by_*`, plus type-specific helpers like `find_by_email_like`, `find_by_id_between`, `find_by_created_at_gt`.