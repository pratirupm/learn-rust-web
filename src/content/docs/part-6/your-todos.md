---
title: Your todos
description: Put the signed-in user on every query and prove that one account cannot touch another.
---

Authentication answers “who are you?” Authorization answers “what may you
touch?” The second question is where most real breaches happen. A page that
faithfully checks the session can still let a signed-in user open someone
else's task by changing a number in the URL.

The defense is simple to state: every todo query includes the owner's id. A
missing row and someone else's row both return `404`.

## New words

| Word | Meaning |
|---|---|
| authentication | proving who the user is |
| authorization | deciding what that user may do |
| IDOR | insecure direct object reference: changing an id to reach another user's data |
| extractor | an axum argument that is built from the request |
| scalar query | a query that returns one column, not a struct |
| row ownership | the user id stored on the row that decides who may touch it |

## The behavior

A signed-in user sees only their own tasks. User B toggling, editing, or
deleting user A's task gets `404`, not `403`, because the server should not
confirm that the id exists.

Write the test first:

```rust
#[tokio::test]
async fn user_b_cannot_touch_user_as_todo() {
    let app = test_app().await;
    let alice = signup_and_login(&app, "alice@example.com").await;
    let todo_id = create_todo(&app, &alice, "alice's task").await;

    let bob = signup_and_login(&app, "bob@example.com").await;
    let response = bob.post(&format!("/todos/{todo_id}/toggle")).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let alice_page = alice.get("/").await.text().await.unwrap();
    assert!(alice_page.contains("alice's task"));
    assert!(!alice_page.contains("<del>alice's task</del>"));
}
```

The test uses two independent cookie jars. A single shared client would hide the
bug.

## The extractor

<!-- verify: auth:src/auth.rs -->
```rust
pub struct CurrentUser {
    pub id: i64,
    pub email: String,
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(token) = cookie_value(&parts.headers, SESSION_COOKIE) else {
            return Err(AppError::Unauthorized);
        };

        let now = now_unix();
        let token_hash = hash_token(&token);
        if let Some((id, email)) = db::session_user(&state.pool, &token_hash, now).await? {
            return Ok(Self { id, email });
        }

        // Expired rows would otherwise accumulate for every abandoned browser.
        db::delete_expired_sessions(&state.pool, now).await?;
        Err(AppError::Unauthorized)
    }
}
```

Handlers ask for `CurrentUser` and get a user or a redirect to `/login`. There is
no path where a protected handler forgets to check, because it cannot run
without the argument.

## Every query is scoped

```rust
pub async fn all(pool: &SqlitePool, user_id: i64) -> sqlx::Result<Vec<Todo>> {
    sqlx::query_as::<_, Todo>(
        "SELECT id, title, done FROM todos WHERE user_id = ? ORDER BY id DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}
```

Reads are scoped. Writes are scoped in the `WHERE` clause, not checked after the
fact:

```rust
pub async fn toggle(pool: &SqlitePool, user_id: i64, id: i64) -> sqlx::Result<bool> {
    let result = sqlx::query(
        "UPDATE todos SET done = 1 - done WHERE id = ? AND user_id = ?",
    )
    .bind(id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}
```

If the id exists but belongs to another user, `rows_affected()` is zero. The
handler returns `AppError::NotFound`. There is no separate authorization check
to forget; the ownership is part of the write.

## Never trust an id from the form

The form submits a task id. That id is user input. It is safe only because the
query includes `user_id`. Do not fetch the row and then compare owners in Rust
unless the query cannot express the rule; the database is the better place.

## Tests to keep

- user A creates a task; user B cannot see it on `/`
- user B cannot toggle it
- user B cannot edit it
- user B cannot delete it
- user A can still do all four
- deleting a user removes their tasks (`ON DELETE CASCADE`)

## If something went wrong

**User B gets `403` instead of `404`**: you checked ownership after loading the
row. Return `NotFound` for both missing and foreign rows; do not leak existence.

**The list shows every task**: `all` still has the old signature without
`user_id`. Update every caller.

**`rows_affected()` is always zero**: the `WHERE` clause binds the arguments in
the wrong order. SQLite uses `?` positionally.

**A handler does not compile without `CurrentUser`**: that is the point. Pass
the extractor and use `user.id`.

## Save this step

```console
$ git add src/auth.rs src/db.rs src/web.rs tests/auth.rs migrations/
$ git commit -m "Scope todos to the signed-in user"
```

## Going deeper

<details>
<summary>Ownership checks at the database edge</summary>

A repository function that cannot be called without a `user_id` makes the rule
hard to forget. Some teams go further and pass a `UserId` newtype instead of a
raw `i64`, so a bare integer from a form cannot be mistaken for an owner. The
book keeps `i64` for readability; the query remains the enforcement point.

</details>

Every task has an owner. Next, every form proves it came from our page.

Next: [CSRF and form intent](/learn-rust-web/part-7/csrf-and-form-intent/).
