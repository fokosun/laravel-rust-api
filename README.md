# A PHP developer’s first look at Laravel Rust

I wanted to see how far my PHP instincts would take me in a Laravel Rust
project. This repo goes with my *Nerding out with Laravel Rust* post. We’ll
switch the starter app to SQLite, run the migrations and see how two GET
routes return users as JSON. Docker lets you follow along without installing Rust locally.

Before we start, open [database/migrations](api/database/migrations/). There
are four files. **How many tables do you expect to see in SQLite?**

[Setup](#start-with-the-code-in-this-repo) · [SQLite](#why-does-switching-to-sqlite-involve-two-files) · [Migrations](#running-migrations) · [Your first request](#make-your-first-request) · [Handlers](#where-is-the-controller) · [Route exercise](#try-changing-the-url)

## Start with the code in this repo

You’ll need Git, a terminal, an editor and a running copy of Docker Desktop.
Clone the repo and start the container.

```sh
git clone https://github.com/fokosun/laravel-rust-api.git
cd laravel-rust-api
docker compose up -d --build
docker compose exec api laravel --version
```

The [Dockerfile](Dockerfile) supplies Rust, Cargo, Node.js, npm, SQLite and
the Laravel CLI. [Compose](docker-compose.yml) mounts this repo at `/app`
and sets the working directory to `/app/api`. Run the remaining commands
from the repo root. The `docker compose exec api` part takes you inside the
container for each command.

If you’re following the screenshots in the post, use `api` wherever you see
`app` as the service name. The project is already here, so you can skip
`laravel new`.

On a fresh clone, install the frontend dependencies and generate the application key.

```sh
docker compose exec api npm install
docker compose exec api laravel key:generate
```

Why npm for a JSON API? The starter includes a React welcome page. Vite builds
its assets. The `key:generate` command creates `api/.env` from
[`.env.example`](api/.env.example) and sets `APP_KEY`. The first Rust build
can take a few minutes.

## Where did my PHP files go?

| If you’d reach for this in PHP Laravel | Open this in the Rust app |
| --- | --- |
| `composer.json` | [api/Cargo.toml](api/Cargo.toml) |
| `config/database.php` | [api/src/config/database.rs](api/src/config/database.rs) |
| `app/Models/User.php` | [api/src/models/user.rs](api/src/models/user.rs) |
| `routes/api.php` | [api/src/routes/api.rs](api/src/routes/api.rs) |
| `app/Http/Controllers/UserController.php` | [api/src/http/handlers/users.rs](api/src/http/handlers/users.rs) |

## Why does switching to SQLite involve two files?

**At build time**, Cargo, Rust’s package manager, reads [Cargo.toml](api/Cargo.toml).
Look for the features on the `laravel-rust` dependency.

```toml
laravel-rust = { version = "0.7", features = ["database-sqlite", "redis", "sqs"] }
```

I’ve already replaced `database-postgres` with `database-sqlite` in this repo.
That tells Cargo to compile SQLite support into the application.

**At run time**, Laravel needs to know which database to open. The example
environment still points to PostgreSQL. Replace these two settings in `api/.env`.

```dotenv
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

The path is relative to `/app/api`. The `mode=rwc` option lets SQLite read,
write and create the file, so you’ll find it at `api/storage/app/database.sqlite`
after the first connection.

## Running migrations

In PHP I’d type `php artisan migrate`. The equivalent here is `laravel migrate`.
Run it, then ask SQLite to list the tables.

```sh
docker compose exec api laravel migrate
docker compose exec api sqlite3 -readonly storage/app/database.sqlite ".tables"
```

Laravel runs four migrations on a fresh database. SQLite lists **nine tables**.

```text
cache           failed_jobs     job_batches     migrations      users
cache_locks     job_batch_jobs  jobs            sessions
```

Open the [jobs migration](api/database/migrations/0001_01_01_000003_create_jobs_table.rs).
The entire file is one line.

```rust
laravel::queue::tables!();
```

The `!` tells you this is a Rust macro. That one call defines four tables.
Here’s where all nine come from.

| Source | Tables |
| --- | --- |
| [Users migration](api/database/migrations/0001_01_01_000000_create_users_table.rs) | `users` |
| [Sessions migration](api/database/migrations/0001_01_01_000001_create_sessions_table.rs) | `sessions` |
| [Cache migration](api/database/migrations/0001_01_01_000002_create_cache_table.rs) | `cache`, `cache_locks` |
| [Jobs migration](api/database/migrations/0001_01_01_000003_create_jobs_table.rs) | `jobs`, `failed_jobs`, `job_batches`, `job_batch_jobs` |
| Laravel’s record of which migrations ran | `migrations` |

Try running the migrations again, then check their status.

```sh
docker compose exec api laravel migrate
docker compose exec api laravel migrate:status
```

The second run prints `No pending migrations found.` The status command
lists the four migrations Laravel recorded the first time. That’s how it
knows what to skip.

The migration files live in a familiar place, but Rust compiles them into
the application. Look for `laravel::db::migrations!` in [src/app.rs](api/src/app.rs),
then open [build.rs](api/build.rs) to see how Cargo knows to rebuild when
the migrations folder changes.

### How does Rust represent a nullable column?

Open the [users migration](api/database/migrations/0001_01_01_000000_create_users_table.rs)
and look for the line that lets a user register before verifying their email.

```rust
table.timestamp("email_verified_at").nullable();
```

Now find the same field in the [User model](api/src/models/user.rs).

```rust
pub email_verified_at: Option<Timestamp>,
```

`Option<Timestamp>` gives Rust two ways to represent the value. An unverified
user can have `None` here. A verified user has `Some(timestamp)`. In the same
file, see how `UserFactory::unverified()` sets the field to `None`.

Check what SQLite enforces.

```sh
docker compose exec api sqlite3 -readonly storage/app/database.sqlite ".schema users"
```

Compare `email_verified_at` with `email`. The first allows `NULL`. The second
requires a value and has a unique index.

## Make your first request

```sh
docker compose exec api laravel dev
```

Keep that terminal open. The [development scripts](api/package.json) start
the HTTP server, queue worker and Vite. The server and Vite listen on
`0.0.0.0` inside the container so Docker can forward requests on ports
`8000` and `5173`.

Open [the welcome page](http://localhost:8000/) to check the server is ready.
Then run this in a second terminal from the repo root.

```sh
curl -fsS http://localhost:8000/api/users
```

An empty database returns `[]`. The migrations created the tables. If the
list is empty, run the [default seeder](api/database/seeders/mod.rs) once to
create sample users, then fetch the list again.

```sh
docker compose exec api laravel db:seed
curl -fsS http://localhost:8000/api/users
```

Find the `id` of a user in the array and use it in the next request. Here
I’m using `1`.

```sh
curl -fsS http://localhost:8000/api/users/1
```

You’ll see a single JSON object with the same six fields as the matching
list item. Both routes return `id`, `name`, `email`, `email_verified_at`,
`created_at` and `updated_at`. The [User model](api/src/models/user.rs) marks `password` and
`remember_token` with `#[serde(skip)]`. Rust’s `pub` controls access from
other modules. Serde controls which fields appear in JSON.

These examples use public routes and include email addresses. Use test data
while following along.

## Where does the API prefix come from?

Open [api/src/routes/api.rs](api/src/routes/api.rs). If you’ve used `Route::get()`
in PHP, the first argument will look familiar.

```rust
route.get("/users", users::index);
route.get("/users/{user}", users::show);
```

So why did we request `/api/users`? When the application starts,
[main.rs](api/src/main.rs) calls `app::configure().run()`. In
[src/app.rs](api/src/app.rs), look for these lines.

```rust
.web(routes::web::routes)
.api(routes::api::routes)
```

Registering routes with `.api(...)` gives them the default `/api` prefix.
Ask Laravel which path it registered.

```sh
docker compose exec api laravel route:list
```

Look for `GET|HEAD` beside `/api/users` and `/api/users/{user}`.

## Where is the controller?

In PHP Laravel I’d put `index()` and `show(User $user)` on a
[`UserController` class](https://laravel.com/php/docs/12.x/controllers#actions-handled-by-resource-controllers).
In this Rust app, the [users module](api/src/http/handlers/users.rs) groups
two async functions. Each function corresponds to one controller action.

The line `pub mod users;` in [handlers/mod.rs](api/src/http/handlers/mod.rs)
makes the module accessible to the routes. Notice that the route passes
`users::index` without parentheses. Laravel calls the function when a request
matches the route.

```rust
pub async fn index() -> laravel::Result<Json<Vec<User>>> {
    let users = User::query().order_by(User::id).get().await?;

    Ok(Json(users))
}
```

Read the return type from the inside out. `Vec<User>` holds the list.
`Json` turns it into a JSON array. `Result` accounts for a possible database
error. The `.await` waits for the query and `?` passes any error back to Laravel.

```rust
pub async fn show(user: User) -> Json<User> {
    Json(user)
}
```

Where’s the query for a single user? Just like
[route model binding in PHP](https://laravel.com/php/docs/12.x/routing#implicit-binding),
Laravel resolves `{user}` before calling the handler. For `/api/users/1`,
it looks up the user with ID `1`. If that row is missing, Laravel returns
`404`. Otherwise, `show` receives the model and returns it as a JSON object.

## Try changing the URL

What would happen if you changed only `"/users"` to `"/members"` in
[api/src/routes/api.rs](api/src/routes/api.rs)? Predict the new URL, make that
one edit and run the [API test](api/tests/api.rs).

```sh
docker compose exec api cargo test --test api
```

The two list tests still request `/api/users`, so they should fail with a
404. The single-user tests should still pass. Change the two list requests
to `/api/members` and run the tests again. The JSON assertions can stay
exactly as they are.

Restore the original paths in the routes and tests, then run the full suite.

```sh
docker compose exec api cargo test -j 1
```

The `-j 1` flag limits Cargo to one build job at a time, which helps when
Docker has little memory available.

## Stop and restart the app

When you’re done, press `Ctrl+C` in the first terminal and run `docker compose stop`.
Next time, run `docker compose up -d` followed by `docker compose exec api laravel dev`.

## License

[Project license (MIT)](LICENSE) · [Starter application license (MIT)](api/LICENSE.md)
