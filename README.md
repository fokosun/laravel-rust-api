# A PHP developer’s first look at Laravel Rust

I wanted to see how far my PHP instincts would take me in a Laravel Rust
project. This repo goes with my *Nerding out with Laravel Rust* post. We’ll
switch the starter app to SQLite, run the migrations and follow a request to
`GET /api/version`. Docker lets you follow along without installing Rust locally.

Before we start, open [database/migrations](api/database/migrations/). There
are four files. **How many tables do you expect to see in SQLite?**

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

For a closer look at one column, [trace a nullable timestamp from SQLite to Rust](api/README.md#how-does-rust-represent-a-nullable-column).

## Make your first request

```sh
docker compose exec api laravel dev
```

Keep that terminal open. The [development scripts](api/package.json) start
the HTTP server, queue worker and Vite. The server and Vite listen on
`0.0.0.0` inside the container so Docker can forward requests on ports
`8000` and `5173`.

Open [the welcome page](http://localhost:8000/) and look for the Laravel
version. Then run this in a second terminal.

```sh
curl -fsS http://localhost:8000/api/version
```

```json
{"laravel":"0.7.0"}
```

That’s the framework version. Compare it with the CLI version you printed
at the beginning. The welcome page and the API agree because both read
`laravel::VERSION`.

**Where does the `/api` prefix come from?** The [route](api/src/routes/api.rs)
only says `/version`. [Follow the request through the Rust code](api/README.md)
and try changing the route with a test to guide you.

When you’re done, press `Ctrl+C` in the first terminal and run `docker compose stop`.
Next time, run `docker compose up -d` followed by `docker compose exec api laravel dev`.

## License

[MIT](LICENSE)
