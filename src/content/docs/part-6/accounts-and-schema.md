---
title: Accounts and the schema
description: Add users, connect every todo to an owner, and sign up the first account.
---

The app works for one person. The next step is the one that changes everything:
a task belongs to an account. That means a new table, a new page, and a rule
that every query must respect.

We are not bolting a login box onto the old app. We are giving the data an
owner. Once `todos.user_id` exists, authorization becomes a property of the
query, not a check someone might forget.

## New words

| Word | Meaning |
|---|---|
| schema | the tables and columns a database is allowed to contain |
| migration | a versioned change to that schema |
| row | one record in a table |
| foreign key | a column that points at a row in another table |
| unique constraint | the database refuses a duplicate value |
| hash | a one-way fingerprint of data |
| authorization | deciding what a signed-in user may touch |

## The behavior

A signup form creates a user with a normalized email and a hashed password. A
second signup with the same email fails with a generic message.

Write the test first, against a fresh database:

```rust
#[tokio::test]
async fn signup_creates_a_user_with_a_hashed_password() {
    let app = test_app().await;
    let body = signup(&app, "ada@example.com", "correct horse battery staple").await;

    assert_eq!(body.status(), StatusCode::SEE_OTHER);

    let user = db::user_by_email(&app.pool, "ada@example.com")
        .await
        .unwrap()
        .expect("user exists");

    assert_ne!(user.password_hash, "correct horse battery staple");
    assert!(user.password_hash.starts_with("$argon2"));
}
```

The `$argon2` prefix is the PHC string format: it records the algorithm and its
parameters next to the hash. The plain password is never stored.

## The schema

Two changes make the app multi-user:

```sql
CREATE TABLE users (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    email         TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at    INTEGER NOT NULL
);

CREATE TABLE todos (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    title   TEXT NOT NULL,
    done    INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX todos_user_id ON todos(user_id);
```

`REFERENCES users(id)` is a foreign key. SQLite enforces it when
`PRAGMA foreign_keys = ON` is set. `ON DELETE CASCADE` means deleting an account
also deletes its tasks, instead of leaving orphan rows.

The old single-user `todos` table has no owner. This part starts a fresh
database, `todos-auth.db`, and treats the single-user app as the previous
version. A production migration would assign old rows to an account; the
“Going deeper” section sketches it.

## Normalize the email

Email addresses are case-insensitive in practice. Store lowercase and trimmed:

```rust
pub fn normalize_email(raw: &str) -> Result<String, String> {
    let email = raw.trim().to_lowercase();
    if !email.contains('@') {
        return Err("Enter a valid email address.".to_string());
    }
    Ok(email)
}
```

The unique constraint is the real guard. Two requests can race between a
`SELECT` and an `INSERT`; the database is the only place that can settle it.
Catch the unique violation and return the same generic signup message.

## The module

Put user queries in `src/db.rs`:

```rust
pub struct User {
    pub id: i64,
    pub email: String,
    pub password_hash: String,
    pub created_at: i64,
}

pub async fn create_user(
    pool: &SqlitePool,
    email: &str,
    password_hash: &str,
    created_at: i64,
) -> sqlx::Result<i64> {
    let result = sqlx::query(
        "INSERT INTO users (email, password_hash, created_at) VALUES (?, ?, ?)",
    )
    .bind(email)
    .bind(password_hash)
    .bind(created_at)
    .execute(pool)
    .await?;
    Ok(result.last_insert_rowid())
}
```

Every value is bound. The email is normalized before it reaches this function,
and the hash is already a PHC string.

## Signup

The form has three fields: email, password, and a CSRF token. The handler:

1. validates the CSRF token,
2. normalizes the email,
3. checks the password policy,
4. hashes the password,
5. inserts the user,
6. creates a session and redirects to `/`.

Steps 5 and 6 arrive properly in the next chapters. For this step, the test can
assert the user row and the redirect. The session is the next behavior.

If the insert fails because the email exists, render the form again with the
same generic message. Do not say “that email is registered”; that turns the
signup page into a membership oracle.

## If something went wrong

**`FOREIGN KEY constraint failed`**: `PRAGMA foreign_keys = ON` is missing, or
the `user_id` points at a user that was not inserted yet.

**`UNIQUE constraint failed: users.email`**: the email exists. Return the
generic message; do not leak which field failed.

**`no such table: users`**: the database came from the first half of the book.
Use a fresh `todos-auth.db` for this part.

**`the trait bound 'User: FromRow' is not satisfied`**: derive `sqlx::FromRow`
and make the column names match the struct fields.

## Save this step

```console
$ git add src/users.rs src/web.rs templates/signup.html migrations/
$ git commit -m "Add users and signup"
```

## Going deeper

<details>
<summary>Migrating the single-user rows</summary>

A production migration would add a nullable `user_id`, create a legacy account,
assign every existing row to it, then make the column `NOT NULL`. The order
matters: add the column, backfill, then enforce. Never drop the old table in the
same migration that introduces the new one.

</details>

Accounts exist. Next, the password rules and the hashing itself.

Next: [passwords and signup](/learn-rust-web/part-6/passwords-and-signup/).
