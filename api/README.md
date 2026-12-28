# Where did `/api/version` get its prefix?

Start with the [Docker and SQLite walkthrough](../README.md) if you’re
setting up the project. Run the commands below from the repository root
with the `api` container running.

## Read the route

Open [src/routes/api.rs](src/routes/api.rs). If you’ve used `Route::get()` in
PHP, the first argument will look familiar.

```rust
route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
```

- `"/version"` is the path within the API group.
- `async ||` starts an asynchronous closure. The empty pair of bars means
  this handler takes no arguments.
- `json!` builds a JSON value using the framework’s version constant.
  `Json(...)` turns that value into an HTTP response.

## Find the route group

When the application starts, [main.rs](src/main.rs) calls
`app::configure().run()`. In [src/app.rs](src/app.rs), look for these lines.

```rust
.web(routes::web::routes)
.api(routes::api::routes)
```

Registering the routes with `.api(...)` gives them the default `/api` prefix.
Ask Laravel which path it registered.

```sh
docker compose exec api laravel route:list
```

Look for `GET|HEAD` and `/api/version`. The [web routes](src/routes/web.rs)
register `/` separately. Its [welcome handler](src/http/handlers/welcome.rs)
passes the same `laravel::VERSION` to the [React page](resources/js/pages/Welcome.tsx)
through Inertia as `laravelVersion`.

## Try changing the URL

What would happen if you changed `"/version"` to `"/framework"` in
[src/routes/api.rs](src/routes/api.rs)? Predict the new URL, make that one
edit and run the [API test](tests/api.rs).

```sh
docker compose exec api cargo test --test api
```

The test still requests `/api/version`, so its `.assert_ok()` check should
fail with a 404. Change the test’s request to `/api/framework` and run it again.
Leave `.assert_json(...)` alone. You changed only the URL, so the same check
on the response body should pass.

Restore both paths when you’re done and run the full suite.

```sh
docker compose exec api cargo test -j 1
```

The `-j 1` flag limits Cargo to one build job at a time, which helps when
Docker has little memory available.

## How does Rust represent a nullable column?

Compare the [users migration](database/migrations/0001_01_01_000000_create_users_table.rs)
with the [User model](src/models/user.rs). The migration calls
`table.timestamp("email_verified_at").nullable()`. In the model, the field
has two possible states.

```rust
pub email_verified_at: Option<Timestamp>,
```

An unverified user can have `None` here. A verified user has `Some(timestamp)`.
You can see the factory set the field to `None` in `UserFactory::unverified()`.
Check the database side of the same decision with SQLite.

```sh
docker compose exec api sqlite3 -readonly storage/app/database.sqlite ".schema users"
```

Look for `email_verified_at` and compare it with `email`, which requires a
value and has a unique index.

[Back to the walkthrough](../README.md) · [Starter application license](LICENSE.md)
