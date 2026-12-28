# Laravel for Rust application

Start with the [Docker setup and API example](../README.md). Compose mounts
this directory at `/app/api`. To run the commands below, open a shell from the
repository root with `docker compose exec api sh`.

## Where to make changes

| Task | Files |
| --- | --- |
| Add a JSON endpoint under `/api` | [API routes](src/routes/api.rs) and [API tests](tests/api.rs) |
| Change the welcome page | [Web routes](src/routes/web.rs), [Inertia handler](src/http/handlers/welcome.rs), and [React page](resources/js/pages/Welcome.tsx) |
| Configure middleware, authentication, or the health check | [Application configuration](src/app.rs) |
| Change the user model or factory | [User model](src/models/user.rs) |
| Add tables or seed development data | [Migrations](database/migrations/) and [seeders](database/seeders/mod.rs) |

## Development commands

Run these from the application directory after [configuring SQLite](../README.md#configure-sqlite).

| Command | What it does |
| --- | --- |
| `cargo run -- route:list` | List registered routes and their HTTP methods. |
| `cargo run -- migrate` | Apply pending database migrations. |
| `npm run dev` | Start the server, queue worker, and Vite together. |
| `npm run dev:server` | Start only the HTTP server to work on JSON endpoints. |
| `cargo test --test api` | Run the version endpoint test. |
| `cargo test --test welcome` | Check that the welcome page renders. |

The [test configuration](src/testing.rs) refreshes the database for tests
and uses in-memory sessions and cache. Run `cargo test` for the full suite.

## License

The Laravel for Rust starter application is distributed under the
[MIT license](LICENSE.md).
