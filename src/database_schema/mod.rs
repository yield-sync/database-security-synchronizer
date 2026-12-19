mod migration;
mod seed;
mod view;

use sqlx::MySqlPool;

use crate::log_info;


/**
* Creates this service's tables (migrations run once each), seeds sec_filing_info and drops its retired views.
*
* @dev Needs service-asset to have run first: security points at asset.
*/
pub async fn prepare(db: &MySqlPool) -> Result<(), Box<dyn std::error::Error>>
{
	let (asset_ready,): (i64,) = sqlx::query_as(
		r#"
			SELECT COUNT(*)
			FROM information_schema.columns
			WHERE table_schema = DATABASE() AND table_name = 'asset' AND column_name = 'security_cik'
		"#
	).fetch_one(
		db
	).await?;

	if asset_ready == 0
	{
		return Err("asset.security_cik doesn't exist yet. Start service-asset first.".into());
	}

	sqlx::query(
		r#"
			CREATE TABLE IF NOT EXISTS service_security_schema_migration (
				name VARCHAR(255) NOT NULL PRIMARY KEY,
				applied_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
			)
		"#
	).execute(
		db
	).await?;

	let applied: Vec<(String,)> = sqlx::query_as("SELECT name FROM service_security_schema_migration").fetch_all(
		db
	).await?;

	for (name, statements) in migration::MIGRATIONS
	{
		if applied.iter().any(|(applied_name,)| applied_name == name)
		{
			continue;
		}

		log_info!("Applying migration {}..", name);

		for statement in statements.iter()
		{
			sqlx::raw_sql(statement).execute(db).await.map_err(
				|e| format!("Migration {} failed: {}", name, e)
			)?;
		}

		sqlx::query("INSERT INTO service_security_schema_migration (name) VALUES (?)").bind(name).execute(
			db
		).await?;
	}

	for statement in seed::SEED.iter().chain(view::RECREATED.iter())
	{
		sqlx::raw_sql(statement).execute(db).await?;
	}

	Ok(())
}


/**
* Needs APP__DATABASE__URL pointing at a scratch database that service-asset has already set up
*/
#[cfg(test)]
mod tests
{
	use super::*;


	#[tokio::test]
	#[ignore]
	async fn prepare_drops_the_retired_views()
	{
		dotenvy::dotenv().ok();

		let db: MySqlPool = MySqlPool::connect(&std::env::var("APP__DATABASE__URL").unwrap()).await.unwrap();

		prepare(&db).await.unwrap();

		sqlx::query("CREATE OR REPLACE VIEW v_stock AS SELECT 1 AS id").execute(&db).await.unwrap();
		sqlx::query("CREATE OR REPLACE VIEW v_asset_security AS SELECT 1 AS id").execute(&db).await.unwrap();

		prepare(&db).await.unwrap();

		let (count,): (i64,) = sqlx::query_as(
			r#"
				SELECT COUNT(*)
				FROM information_schema.views
				WHERE table_schema = DATABASE()
				AND (table_name IN ('v_asset_security', 'v_stock') OR table_name LIKE 'v\_security\_%')
			"#
		).fetch_one(
			&db
		).await.unwrap();

		assert_eq!(count, 0);
	}
}
