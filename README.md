# Laravel Rust API

This Laravel for Rust starter exposes [`GET /api/version`](api/src/routes/api.rs)
as a JSON endpoint and renders a React welcome page through Inertia. It uses
SQLite for local development.

## First run with Docker

Install Git and Docker with the Compose plugin. Make sure ports `8000` and
`5173` are available. The container includes Rust, Node.js, and SQLite.

```sh
git clone https://github.com/fokosun/laravel-rust-api.git
cd laravel-rust-api
docker compose up -d --build
docker compose exec api cargo run -- key:generate
```

The first Cargo build can take several minutes. On a fresh clone,
`key:generate` creates `api/.env` from [`.env.example`](api/.env.example)
and sets `APP_KEY`. Skip this command if you already have an application key.

### Configure SQLite

The example environment points to PostgreSQL. Replace the two database
settings in `api/.env` with the values below to use the SQLite driver enabled
in [Cargo.toml](api/Cargo.toml).

```dotenv
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

Run the migrations, install the frontend dependencies, and start development
from the repository root.

```sh
docker compose exec api cargo run -- migrate
docker compose exec api npm ci
docker compose exec api npm run dev
```

SQLite creates `api/storage/app/database.sqlite` on the first connection.
Keep the terminal open. The development script runs the HTTP server, queue
worker, and Vite together.

## Try the API

In a second terminal, request the installed framework version.

```sh
curl -fsS http://localhost:8000/api/version
```

The response matches the version pinned in [Cargo.lock](api/Cargo.lock).

```json
{"laravel":"0.7.0"}
```

Open [the welcome page](http://localhost:8000/) to check the frontend or
[`GET /up`](http://localhost:8000/up) to check the application's health.
Port `5173` serves Vite assets during development.

## Start and stop development

Compose keeps the container running. Start the development processes
separately each time you return to the project.

```sh
docker compose up -d
docker compose exec api npm run dev
```

Press `Ctrl+C` to stop the development processes, then run
`docker compose stop` to stop the container.

## Run checks

With the container running, use a second terminal at the repository root.

```sh
docker compose exec api cargo test
docker compose exec api npm run types:check
docker compose exec api npm run check
docker compose exec api npm run build
```

If Docker runs out of memory while linking the Rust tests, run
`docker compose exec api cargo test -j 1` to build one target at a time.

See the [application guide](api/README.md) for the source layout and commands
to run directly inside `api/`.

## License

[MIT](LICENSE)
