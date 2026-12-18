mod migration;
mod seed;
mod view;

use sqlx::MySqlPool;

use crate::log_info;


/**
* Creates this service's tables (migrations run once each), seeds sec_filing_info and recreates its views.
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
