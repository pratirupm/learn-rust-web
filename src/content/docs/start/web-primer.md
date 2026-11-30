---
title: HTTP, HTML, and SQL in one page
description: The web and database words the app uses, defined before the first server.
---

You have never built a web app. This page is the vocabulary the rest of the book
assumes. It is a map, not a tutorial; every term comes back with a concrete
example when the app first uses it.

## HTTP

HTTP is the request/response protocol a browser and a server speak.

A **request** has:

- a **method**, such as `GET` (read) or `POST` (send data)
- a **path**, such as `/todos` or `/todos/7/edit`
- **headers**, named metadata such as `content-type`
- an optional **body**, the form fields or other data

A **response** has:

- a **status code**, a three-digit result
- headers, such as `location` or `set-cookie`
- a body, usually HTML

The status families:

| Code | Meaning |
|---|---|
| `200` | success |
| `303` | see another URL; the browser follows with `GET` |
| `400` | the request is malformed |
| `403` | understood and refused |
| `404` | not found |
| `405` | method not allowed |
| `422` | the data parsed but a rule failed |
| `429` | too many requests |
| `500` | the server failed |

A **form** is the browser control that sends fields. By default it sends a
`GET`; set `method="post"` to send the fields in the body. The default body
format is `application/x-www-form-urlencoded`, which looks like `title=buy+milk`.

## HTML

HTML describes a page with **elements**. An element is a **tag**, its
**attributes**, and its content:

```html
<form method="post" action="/todos">
  <input name="title" required>
  <button type="submit">Add</button>
</form>
```

- `<form>` is the element.
- `method` and `action` are attributes.
- `name="title"` is the field name the server receives.
- `required` is a browser-side rule; the server still validates.

A page has `<html>`, `<head>` (metadata and styles), and `<body>` (visible
content). Headings are `<h1>` through `<h6>`. A `<table>` has `<thead>`,
`<tbody>`, `<tr>` rows, `<th>` header cells, and `<td>` cells.

Askama escapes text inserted with `{{ value }}`, so a title containing `<` does
not become a tag.

## CSS

CSS controls appearance. A **stylesheet** is a list of rules. Pico is a
**classless** stylesheet: it styles plain elements, so the app needs almost no
classes.

```html
<link rel="stylesheet" href="/static/pico.min.css">
```

A **CDN** is a third-party server that hosts a file. The early app uses one;
the security part vendors Pico locally so a strict Content Security Policy can
forbid third-party assets.

## SQL

SQL is the language for a relational database. A **database** holds **tables**.
A table has **columns** and **rows**. A **schema** is the table/column design.

```sql
CREATE TABLE todos (
    id    INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    done  INTEGER NOT NULL DEFAULT 0
);

SELECT id, title, done FROM todos WHERE done = 0 ORDER BY id DESC;
INSERT INTO todos (title, done) VALUES (?, 0);
UPDATE todos SET done = 1 - done WHERE id = ?;
DELETE FROM todos WHERE id = ?;
```

- `PRIMARY KEY` uniquely identifies a row.
- `AUTOINCREMENT` lets the database choose the next id.
- `NOT NULL` forbids a missing value.
- `WHERE` selects rows.
- `ORDER BY` sorts.
- `?` is a **bound parameter**: the value is sent separately from the SQL, so a
  title containing a quote cannot change the query.

SQLite is a database stored in one file. SQLx is the Rust library that sends
these queries and turns rows into structs. `sqlx::query_as::<_, Todo>` uses the
`FromRow` derive to build a `Todo` from the selected columns.

## How the pieces meet

```text
browser form POST
  -> HTTP request with fields
  -> axum handler
  -> SQL query through SQLx
  -> SQLite row
  -> Askama HTML
  -> HTTP response
  -> browser renders HTML with Pico
```

You do not need to memorize this page. Come back when a word in a chapter feels
undefined; the first use there will show the concrete version.

Next: [set up your workbench](/learn-rust-web/start/setup/).
