---
title: HTTP status codes
description: The status codes the app returns and why each one is chosen.
---

A status code is a three-digit answer to “what happened?” The first digit is the
family: `2xx` success, `3xx` somewhere else, `4xx` the request is wrong, `5xx`
the server failed.

| Code | Name | Used for |
|---|---|---|
| `200` | OK | A page or the health check rendered normally |
| `303` | See Other | A successful form POST; the browser follows with GET |
| `400` | Bad Request | `?filter=lol`; the query cannot be parsed |
| `403` | Forbidden | A POST without a valid CSRF token |
| `404` | Not Found | A path, task id, or another user's task |
| `405` | Method Not Allowed | `GET /todos`; the path exists but only accepts POST |
| `422` | Unprocessable Entity | The form parsed but a value breaks a rule |
| `429` | Too Many Requests | Too many login or reset attempts |
| `500` | Internal Server Error | A database or template failure |

## 303 and the refresh button

Without a redirect, refreshing a page after a POST asks the browser to send the
POST again. `303 See Other` tells the browser “the result is at this other URL,
fetch it with GET.” The refresh then repeats a harmless GET.

## 400 and 422

Both mean the input is wrong. The split in this app:

- `400`: the query string could not be deserialized. A form body failure is
  `422`; a wrong content type is `415`.
- `422`: the request parsed, but the values break a rule (empty title, title too
  long). The shape is fine; the content is not.

The distinction is useful in tests: a `400` points at the extractor, a `422`
points at the validation function.

## 404 and 405

A `404` says the resource is not there. A `405` says the path is there but the
method is not allowed. If `GET /todos` returned `404`, a caller would think the
route was missing; `405` says “try POST.”

For another user's task, return `404`, not `403`. A `403` confirms that the id
exists, which is an information leak. The task is not visible to this user, so
“not found” is the honest answer.

## 403 and 429

A `403` means “I understood you and I refuse.” A missing CSRF token is the
common case. A `429` means “slow down”; the response should include a
`Retry-After` header when the wait is known.

## 500

The client gets a short message. The terminal gets the real error through
`tracing`. That split keeps paths, SQL, and internal types out of the browser
while preserving the details you need to fix the bug.
