# service-security

Pulls company data from SEC EDGAR (submissions and company facts) into the shared `yield_sync_v1` database once a
day, and answers other services' lookups of that data (see API).

## Who owns which tables

Every Yield Sync service shares one MySQL 8 database (`yield_sync_v1`). Each service creates and changes only its own
tables, listed here. It can read the others, but never changes them.

| Service | Owns |
|---|---|
| server | `user`, `user_recovery`, `user_verification` |
| service-asset | `asset`, `sector`, `industry` |
| service-security | `security`, `security_profile`, `security_exchange_ticker`, `security_estimated_earnings_and_revenue`, `filing`, the `filing_*` tables, `sec_filing_info`, `sec_submission_file_hash`, and the `v_asset_security`, `v_security_*` and `v_stock` views |
| service-cryptocurrency | `cryptocurrency`, `cryptocurrency_platform`, `query_cryptocurrency`, the `v_asset_cryptocurrency` view and the `create_cryptocurrency` procedure |
| service-portfolio | `portfolio`, `portfolio_allocation_sector`, `position` and its triggers |
| service-candle | `asset_candle` and the `v_candle_*` views |

The code that actually creates each service's tables is its migrations file.

## What it owns

These tables, views and seed data, created by this service on start by `database_schema::prepare`
(`src/database_schema/mod.rs`). Migrations are recorded in `service_security_schema_migration`.

- `security`, `security_exchange_ticker`, `security_estimated_earnings_and_revenue`
- `filing` and the `filing_*` value tables, `sec_filing_info` (seeded on every start), `sec_submission_file_hash`
- the `v_asset_security`, `v_security_*` and `v_stock` views (dropped and recreated on every start)

```
src/database_schema/
	mod.rs         prepare() (runs on start)
	migration.rs   the numbered migrations (SQL)
	seed.rs        sec_filing_info, written on every start
	view.rs        the views, dropped and recreated on every start
```

## Assets come from service-asset

Each security's `asset` row belongs to service-asset. On every sync this service calls `POST /asset/security` with the
CIK, name, and the sector and industry from the SIC code, and stores the returned `asset_id` on the `security` row.
The call is safe to repeat: the same CIK always gets the same asset.

## API

The API starts with the service and keeps answering while a sync runs. It doesn't start with `--once`.

### `GET /health`

Returns `ok`. Needs no key.

### `POST /security/batch`

Looks up many securities at once (service-portfolio uses it to show a portfolio). Needs
`Authorization: Bearer <APP__SERVICE_KEY>` (wrong or missing: 401).

Body: `{ "ciks": ["320193", "789019"] }`, at most 500. Response, one entry per security found (unknown CIKs are left
out, duplicates come back once):

```json
[
	{ "cik": "320193", "ticker": "AAPL", "exchange": "Nasdaq", "price": 254.49 },
	{ "cik": "789019", "ticker": "MSFT", "exchange": "Nasdaq", "price": 483.16 }
]
```

`ticker` is the security's main ticker: a company with several (BRK-A, BRK-B) gets the first by ticker, then exchange.
`ticker` and `exchange` are null if it has none. `price` is `price_on_refresh`. 400 if there are more than 500 CIKs.

## Deploy order

service-asset first. This service checks for `asset.security_cik` on start and exits with an error if it's missing.

## Configuration

See `.env.example`. `APP__SERVICE_ASSET__URL` and `APP__SERVICE_ASSET__KEY` are required (the key must match
service-asset's `APP__SERVICE_KEY`). `APP__SERVICE_KEY` is required unless you run with `--once`: it's the key other
services send to the API, and service-portfolio's `APP__SERVICE_SECURITY__KEY` must be the same value. `PORT` is the
API's port (default `8080`).

## Tests

```sh
cargo test
```

The database tests are ignored by default. Point `APP__DATABASE__URL` at a scratch database that service-asset has
already set up, then run:

```sh
cargo test -- --include-ignored --test-threads=1
```

## How it works

1. Upon running the application, the code will check that the zip files are older than 24 hours. If so, it should than rename `companyfacts.zip` to `old.companyfacts.zip` and download the new one using the `handler_api_sec.rs`

*Please avoid extracting the zips to the physical drive as this will take up a lot of disk space*

2. After downloading the zips, the handler `companyfacts_handler.rs` should have a function called `process_companyfacts` that opens the `companyfacts.zip` file and `old.companyfacts.zip` and compare each file to see if they have updated or not. If they have, it should update the database with the new information.

3. It should also do the same for `submissions.zip`

## How to Run

### Regular Run

cargo run --release

### Immediate Run

`cargo run --release`
`cargo run --release -- --skip-run-immediately`

## Formatting

There's no auto-formatter. `.editorconfig` covers the basics: tabs for indentation, LF line endings, a trailing newline,
no trailing whitespace, and a 120-character line guide for `.rs` files.
