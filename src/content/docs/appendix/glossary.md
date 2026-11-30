---
title: Glossary
description: The Rust, web, and database words used in the book.
---

<dl>
<dt>async</dt>
<dd>A function that can pause while waiting for I/O. Calling it returns a future; nothing runs until the future is awaited or spawned.</dd>
<dt>axum</dt>
<dd>The HTTP framework used in the book. It maps a request to a handler and turns the handler&#x27;s return value into a response.</dd>
<dt>borrow</dt>
<dd>A reference to a value without taking ownership. <code>&amp;T</code> reads; <code>&amp;mut
T</code> writes. Many readers or one writer, never both.</dd>
<dt>Askama</dt>
<dd>A template engine that compiles HTML files into Rust. Templates escape user text by default.</dd>
<dt>connection pool</dt>
<dd>A set of open database connections shared by handlers. The pool is cheap to clone; the connections are reused.</dd>
<dt>extractor</dt>
<dd>A handler argument that axum builds from the request. <code>State</code>, <code>Path</code>, <code>Query</code>, and <code>Form</code> are extractors.</dd>
<dt>form</dt>
<dd>The browser control that sends named fields in a request body. The app uses <code>application/x-www-form-urlencoded</code>.</dd>
<dt>future</dt>
<dd>A value representing work that will finish later. A future does nothing until it is awaited or spawned onto a runtime.</dd>
<dt>handler</dt>
<dd>An async function that receives extractors and returns something axum can turn into a response.</dd>
<dt>HTTP</dt>
<dd>The request/response protocol a browser and a server speak.</dd>
<dt>`IntoResponse`</dt>
<dd>The axum trait that turns a value into an HTTP response. Implement it once for <code>AppError</code> and every handler can return that error.</dd>
<dt>migration</dt>
<dd>A versioned change to a database schema. This app uses one <code>CREATE TABLE IF NOT EXISTS</code> at startup; a larger app would add migrations.</dd>
<dt>PRG</dt>
<dd>POST/redirect/GET. A successful POST answers <code>303</code> and the browser fetches the page with GET, so a refresh does not repeat the write.</dd>
<dt>query string</dt>
<dd>The part of a URL after <code>?</code>, such as <code>?filter=active</code>. serde can deserialize it into a struct.</dd>
<dt>`Result`</dt>
<dd>Rust&#x27;s success-or-failure type. <code>?</code> returns early on <code>Err</code> and converts the error through <code>From</code>.</dd>
<dt>runtime</dt>
<dd>The executor that polls futures. tokio is the runtime here.</dd>
<dt>SQLite</dt>
<dd>A database stored in one file. It needs no server process.</dd>
<dt>SQLx</dt>
<dd>An async database library. The app uses runtime queries with bound values.</dd>
<dt>state</dt>
<dd>Data shared by handlers. The app&#x27;s state is the <code>SqlitePool</code>.</dd>
<dt>status code</dt>
<dd>The three-digit result in an HTTP response. See the status code appendix.</dd>
<dt>`String` and `&amp;str`</dt>
<dd><code>String</code> owns text and can grow; <code>&amp;str</code> borrows text and cannot outlive its owner. Structs that store text use <code>String</code>.</dd>
<dt>template</dt>
<dd>An HTML file with placeholders and tags, rendered with data.</dd>
<dt>tokio</dt>
<dd>The async runtime and task API. <code>#[tokio::main]</code> starts it; <code>tokio::spawn</code> adds a task.</dd>
<dt>`Vec`</dt>
<dd>A growable list. <code>Vec&lt;Todo&gt;</code> owns its todos.</dd>
<dt>WAL</dt>
<dd>SQLite&#x27;s write-ahead log mode, which lets readers work while a writer writes.</dd>
<dt>account</dt>
<dd>a user row with an email and a password hash.</dd>
<dt>Argon2id</dt>
<dd>the password hashing algorithm used in Parts 6–7. Slow and memory-hard by design.</dd>
<dt>authentication</dt>
<dd>proving who a user is.</dd>
<dt>authorization</dt>
<dd>deciding what that user may touch.</dd>
<dt>cookie</dt>
<dd>a small value the browser stores and sends back to the same site.</dd>
<dt>CSRF</dt>
<dd>cross-site request forgery: another site makes the browser submit a form with the user&#x27;s cookie.</dd>
<dt>CSP</dt>
<dd>Content Security Policy: response headers that limit what a page may load or run.</dd>
<dt>enumeration</dt>
<dd>learning which emails or ids exist by comparing responses.</dd>
<dt>hash</dt>
<dd>a one-way fingerprint. Passwords and session tokens are stored as hashes, never plaintext.</dd>
<dt>HSTS</dt>
<dd>a header that tells browsers to use HTTPS for this site.</dd>
<dt>IDOR</dt>
<dd>insecure direct object reference: changing an id in a URL to reach another user&#x27;s data.</dd>
<dt>`HttpOnly`</dt>
<dd>a cookie flag that hides the value from JavaScript.</dd>
<dt>migration</dt>
<dd>a versioned change to a database schema.</dd>
<dt>rate limit</dt>
<dd>a cap on attempts in a time window.</dd>
<dt>reset token</dt>
<dd>a random, single-use secret that authorizes one password change.</dd>
<dt>salt</dt>
<dd>random data added before hashing so equal passwords produce different hashes.</dd>
<dt>`SameSite`</dt>
<dd>a cookie rule that limits which cross-site requests send it.</dd>
<dt>`Secure`</dt>
<dd>a cookie flag that sends the value only over HTTPS.</dd>
<dt>session</dt>
<dd>server-side state that represents a signed-in browser.</dd>
<dt>token rotation</dt>
<dd>issuing a new session token at sign-in and deleting the old one.</dd>
</dl>
