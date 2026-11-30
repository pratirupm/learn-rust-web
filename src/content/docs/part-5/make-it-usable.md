---
title: Make it usable
description: Style the app with classless Pico CSS, label every control, and check it on a phone.
---

The app works. That is not the same as usable. A page of unlabeled controls is
hard to operate with a keyboard or a screen reader, and a table with fixed widths
falls apart on a phone.

The fix is not a design system. Pico CSS is a classless stylesheet: it styles
plain HTML elements, so the page needs semantic markup and almost no classes.
One link in the layout, and the browser does the rest.

## New words

| Word | Meaning |
|---|---|
| CSS | the language that controls appearance |
| classless | a stylesheet that styles plain elements |
| ARIA label | an accessible name for a control |
| focus | the control that receives keyboard input |
| reflow | how a page rearranges at a different width |

## The behavior

The page links Pico, every control has an accessible name, the list reflows on a
narrow screen, and user text is escaped.

The end-to-end tests check the Pico link and escaping. The accessible-name and
reflow checks are a manual pass, not an automated test:

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
#[tokio::test]
async fn index_shows_empty_state_and_form() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;

    let response = app.get("/").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.text().await.unwrap();
    assert!(body.contains("Nothing here yet."));
    assert!(body.contains("action=\"/todos\""));
    assert!(body.contains("@picocss/pico"));
}
```

The Pico assertion is a small contract: if the CDN link disappears, the page
still works but loses its layout, and the test notices.

## The layout

<!-- verify: templates/base.html -->
```html title="templates/base.html"
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{% block title %}Todo{% endblock %}</title>
  <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/@picocss/pico@2/css/pico.min.css">
</head>
<body>
  <main class="container">
    {% block content %}{% endblock %}
  </main>
</body>
</html>
```

`lang="en"` tells a screen reader which language to pronounce. The viewport meta
tag tells a phone to use its real width instead of pretending to be a desktop.
`container` is Pico's one useful class here: it centers the content and limits
the measure.

## The list

The page is a table because the data has three columns and a header row. Pico
styles tables without classes. The add form uses `role="group"` to put the input
and button on one line:

<!-- verify: templates/index.html -->
```html title="templates/index.html"
<form method="post" action="/todos">
  <div role="group">
    <input type="text" name="title" value="{{ draft }}" placeholder="What needs doing?" aria-label="New task" required maxlength="200" autofocus>
    <button type="submit">Add</button>
  </div>
</form>
```

The input has a placeholder and an `aria-label`; the label is what a screen
reader announces, and the placeholder disappears as soon as typing starts. The
`required` and `maxlength` attributes give the browser the same rules the server
enforces, which is convenient, not a replacement for the server check.

Each row has a toggle button and an actions group:

<!-- verify: templates/index.html -->
```html title="templates/index.html"
      <td>
        <form method="post" action="/todos/{{ todo.id }}/toggle">
          <button type="submit" class="{% if todo.done %}secondary{% else %}outline{% endif %}" aria-label="Toggle {{ todo.title }}">{% if todo.done %}&#10003;{% else %}&#9711;{% endif %}</button>
        </form>
      </td>
      <td>{% if todo.done %}<del>{{ todo.title }}</del>{% else %}{{ todo.title }}{% endif %}</td>
      <td>
        <form method="post" action="/todos/{{ todo.id }}/delete">
          <div role="group">
            <button type="submit" formmethod="get" formaction="/todos/{{ todo.id }}/edit" class="secondary outline">Edit</button>
            <button type="submit" class="secondary outline">Delete</button>
          </div>
        </form>
      </td>
```

The toggle button shows a check or a circle, but its `aria-label` names the task
it will change. An icon without a name is a mystery to a screen reader; an icon
with a name is a button.

The done title is wrapped in `<del>`, which carries the meaning “removed from the
list” without relying on color alone. The action form uses `formmethod="get"`
and `formaction` on the Edit button, so one form can offer a GET and a POST
without a second form or a line of JavaScript.

Pico's `secondary` and `outline` classes are the only styling decisions. The
stylesheet is still an external file; the app ships no CSS of its own.

## What it looks like

At a desktop width, the table has room to breathe:

![The todo list at desktop width](/learn-rust-web/images/todo-desktop.png)

At a phone width, the same table wraps the task text and keeps the controls
reachable:

![The todo list at phone width](/learn-rust-web/images/todo-mobile.png)

The table is tight at 390 pixels. That is honest: a three-column table on a
phone is a compromise. The important parts remain: the controls do not run off
the screen, the text wraps, and every action is a real button.

## Accessibility pass

Before calling the page done, walk through it without a mouse:

1. Press Tab from the address bar. The first control is the search box in the
   browser; the next is the new-task input.
2. Press Tab through the add button, the filter links, each toggle, Edit, and
   Delete.
3. Press Enter on a toggle. The page reloads and the item changes state.
4. Zoom the page to 200 percent. The layout reflows; no text is cut off.
5. Turn on your operating system's high-contrast or dark mode. Pico switches
   with the system preference.

If a focus ring is invisible, do not remove it. Starlight's site styles are not
the app's styles; the app only has Pico. The browser's default focus ring is the
baseline, and Pico keeps it visible.

## Run the tests

```console
$ cargo test --test e2e titles_are_html_escaped
running 1 test
test titles_are_html_escaped ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11 filtered out; finished in 0.00s

$ cargo test --test e2e index_shows_empty_state_and_form
running 1 test
test index_shows_empty_state_and_form ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11 filtered out; finished in 0.00s
```

Start the server, add a task with a long title, and resize the window. The list
should stay readable and the controls should stay clickable.

## If something went wrong

**The page has no styling**: the Pico link is missing, the CDN is unreachable, or
the browser cached an earlier response. Check the Network tab.

**A button has no accessible name**: the visible text is an icon and there is no
`aria-label`. Add one that names the action and the task.

**The actions overflow on a phone**: the table is too wide. Shorten the labels,
or move the actions below the title in a narrower layout; keep the controls
reachable.

**Dark mode looks wrong**: Pico follows the system preference. If you pinned a
theme earlier, remove the override and let the system decide.

## Save this step

```console
$ git add templates/ 
$ git commit -m "Style the app with Pico"
```

The working state is saved.

## Going deeper

<details>
<summary>Why classless CSS?</summary>

A classless stylesheet makes semantic HTML look good. That pressure is useful:
if the page needs a pile of classes to be readable, the markup probably does not
describe the content. Pico is a small, replaceable stylesheet; the book uses it
to keep the focus on Rust, not on a design system.

</details>

The app looks like something a person can use. Next, we prove it still works and
write down how to run it.

Next: [ship the app](/learn-rust-web/part-5/ship-the-app/).
