use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::routing::get;
use axum::routing::post;
use axum::Json;
use axum::Router;
use serde::Deserialize;
use serde::Serialize;
use sqlx::MySqlPool;


/// Most CIKs one batch lookup takes (a portfolio holds at most 150 positions)
const MAX_BATCH_CIKS: usize = 500;

#[derive(Clone)]
pub struct ApiState
{
	pub db: MySqlPool,

	/// Other services send this as `Authorization: Bearer <key>`
	pub service_key: String,
}

#[derive(Deserialize)]
struct SecurityBatchRequest
{
	ciks: Vec<String>,
}

#[derive(Serialize, sqlx::FromRow)]
struct SecurityDetail
{
	cik: String,

	/// The security's main ticker (first by ticker, then exchange); null if it has none
	ticker: Option<String>,
	exchange: Option<String>,

	price: f64,
}

fn authorize(state: &ApiState, headers: &HeaderMap) -> Result<(), (StatusCode, String)>
{
	let expected_authorization: String = format!("Bearer {}", state.service_key);

	let authorization: Option<&str> = headers.get("authorization").and_then(|v| v.to_str().ok());

	if authorization != Some(expected_authorization.as_str())
	{
		return Err((StatusCode::UNAUTHORIZED, "Missing or wrong service key".to_string()));
	}

	Ok(())
}

/**
* The main ticker, exchange and price of every security in `ciks`, so service-portfolio can show a whole portfolio with
* one call. CIKs this service doesn't have are left out. Duplicates come back once.
*
* @dev A security can have several tickers (BRK-A, BRK-B). The main one is the first by ticker then exchange, so each
* security is one row. ROW_NUMBER instead of LATERAL so it also runs on MariaDB. The requested CIKs are compared as
* utf8mb4_bin: JSON_TABLE's column takes the connection's collation, which can differ from the table's and make MySQL
* refuse to compare them.
*/
async fn get_security_batch(
	State(state): State<ApiState>,
	headers: HeaderMap,
	Json(request): Json<SecurityBatchRequest>,
) -> Result<Json<Vec<SecurityDetail>>, (StatusCode, String)>
{
	authorize(&state, &headers)?;

	if request.ciks.len() > MAX_BATCH_CIKS
	{
		return Err((StatusCode::BAD_REQUEST, format!("At most {} ciks per request", MAX_BATCH_CIKS)));
	}

	if request.ciks.is_empty()
	{
		return Ok(Json(Vec::new()));
	}

	let ciks: String = serde_json::to_string(&request.ciks).map_err(
		|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to encode ciks: {}", e))
	)?;

	let rows: Vec<SecurityDetail> = sqlx::query_as(
		r#"
			SELECT
				s.cik,
				main_ticker.ticker,
				main_ticker.exchange,
				CAST(s.price_on_refresh AS DOUBLE) AS price
			FROM security s
			LEFT JOIN (
				SELECT
					sxt.security_cik,
					sxt.ticker,
					sxt.exchange,
					ROW_NUMBER() OVER (PARTITION BY sxt.security_cik ORDER BY sxt.ticker, sxt.exchange) AS rn
				FROM security_exchange_ticker sxt
			) main_ticker ON main_ticker.security_cik = s.cik AND main_ticker.rn = 1
			WHERE s.cik IN (
				SELECT requested.cik COLLATE utf8mb4_bin
				FROM JSON_TABLE(?, '$[*]' COLUMNS (cik VARCHAR(12) PATH '$')) AS requested
			)
			ORDER BY s.cik
		"#
	).bind(
		ciks
	).fetch_all(
		&state.db
	).await.map_err(
		|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to read securities: {}", e))
	)?;

	Ok(Json(rows))
}

pub fn app(state: ApiState) -> Router
{
	Router::new().route("/health", get(|| async { "ok" })).route(
		"/security/batch",
		post(get_security_batch),
	).with_state(
		state
	)
}


#[cfg(test)]
mod tests
{
	use axum::body::Body;
	use axum::http::Request;
	use sqlx::mysql::MySqlPoolOptions;
	use tower::ServiceExt;

	use super::*;
	use crate::database::database_connection::DatabaseConnection;


	const KEY: &str = "test-key";

	async fn post_batch(db: &MySqlPool, authorization: Option<&str>, body: &str) -> (StatusCode, String)
	{
		let mut request = Request::builder().method("POST").uri("/security/batch").header(
			"content-type",
			"application/json",
		);

		if let Some(authorization) = authorization
		{
			request = request.header("authorization", authorization);
		}

		let response = app(ApiState { db: db.clone(), service_key: KEY.to_string() }).oneshot(
			request.body(Body::from(body.to_string())).unwrap()
		).await.unwrap();

		let status: StatusCode = response.status();

		let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();

		(status, String::from_utf8(bytes.to_vec()).unwrap())
	}

	fn lazy_db() -> MySqlPool
	{
		MySqlPoolOptions::new().connect_lazy("mysql://nobody@127.0.0.1:1/none").unwrap()
	}

	#[tokio::test]
	async fn batch_needs_the_service_key()
	{
		let body: &str = r#"{"ciks":["320193"]}"#;

		assert_eq!(post_batch(&lazy_db(), None, body).await.0, StatusCode::UNAUTHORIZED);
		assert_eq!(post_batch(&lazy_db(), Some("Bearer wrong"), body).await.0, StatusCode::UNAUTHORIZED);
	}

	#[tokio::test]
	async fn batch_rejects_too_many_ciks_and_answers_empty_without_the_database()
	{
		let authorization: String = format!("Bearer {}", KEY);

		let too_many: String = format!(
			"{{\"ciks\":{}}}",
			serde_json::to_string(&(1..=501).map(|i| i.to_string()).collect::<Vec<String>>()).unwrap(),
		);

		assert_eq!(post_batch(&lazy_db(), Some(&authorization), &too_many).await.0, StatusCode::BAD_REQUEST);

		let (status, body) = post_batch(&lazy_db(), Some(&authorization), r#"{"ciks":[]}"#).await;

		assert_eq!(status, StatusCode::OK);
		assert_eq!(body, "[]");
	}

	/**
	* Needs APP__DATABASE__URL pointing at a scratch database that service-asset has already set up
	*/
	#[tokio::test]
	#[ignore]
	async fn batch_returns_main_ticker_and_price_for_known_ciks_only()
	{
		dotenvy::dotenv().ok();

		let db_connection: DatabaseConnection = DatabaseConnection::new().await.unwrap();

		db_connection.prepare().await.unwrap();

		let db: &MySqlPool = db_connection.pool();

		sqlx::query("DELETE FROM asset WHERE security_cik IN ('9999981', '9999982')").execute(db).await.unwrap();

		for (cik, name) in [("9999981", "Batch Two Tickers Corp"), ("9999982", "Batch No Ticker Corp")]
		{
			let asset_id: u64 = sqlx::query(
				r#"
					INSERT INTO asset (security_cik, name, type, sector, industry)
					VALUES (?, ?, 'security', 'Other', 'Other')
				"#
			).bind(
				cik
			).bind(
				name
			).execute(
				db
			).await.unwrap().last_insert_id();

			sqlx::query("INSERT INTO security (asset_id, cik, price_on_refresh) VALUES (?, ?, 12.5)").bind(
				asset_id
			).bind(
				cik
			).execute(
				db
			).await.unwrap();
		}

		sqlx::query(
			r#"
				INSERT INTO security_exchange_ticker (security_cik, exchange, ticker)
				VALUES ('9999981', 'NYSE', 'ZZZB'), ('9999981', 'NYSE', 'ZZZA')
			"#
		).execute(
			db
		).await.unwrap();

		let (status, body) = post_batch(
			db,
			Some(&format!("Bearer {}", KEY)),
			r#"{"ciks":["9999982", "9999981", "9999981", "9999983"]}"#,
		).await;

		assert_eq!(status, StatusCode::OK, "{}", body);

		let rows: serde_json::Value = serde_json::from_str(&body).unwrap();

		assert_eq!(
			rows,
			serde_json::json!([
				{ "cik": "9999981", "ticker": "ZZZA", "exchange": "NYSE", "price": 12.5 },
				{ "cik": "9999982", "ticker": null, "exchange": null, "price": 12.5 },
			]),
			"one row per security with its first ticker, a duplicate CIK once, an unknown CIK left out",
		);

		sqlx::query("DELETE FROM asset WHERE security_cik IN ('9999981', '9999982')").execute(db).await.unwrap();
	}
}
