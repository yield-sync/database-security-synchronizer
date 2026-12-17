use sqlx::MySqlPool;

use crate::database::database_schema;
use crate::{ log_info };


pub struct DatabaseConnection
{
	pool: MySqlPool,
}


impl DatabaseConnection
{
	pub async fn new() -> Result<Self, Box<dyn std::error::Error>>
	{
		let database_url = std::env::var("APP__DATABASE__URL").map_err(
			|_| "APP__DATABASE__URL environment variable not set"
		)?;

		log_info!("Creating connection to Database..");

		let pool = MySqlPool::connect(&database_url).await?;

		log_info!("Database connection established");

		Ok(Self { pool })
	}

	/**
	* Creates this service's tables (migrations run once each), seeds sec_filing_info and recreates its views.
	*
	* @dev Needs service-asset to have run first: security points at asset.
	*/
	pub async fn prepare(&self) -> Result<(), Box<dyn std::error::Error>>
	{
		let (asset_ready,): (i64,) = sqlx::query_as(
			r#"
				SELECT COUNT(*)
				FROM information_schema.columns
				WHERE table_schema = DATABASE() AND table_name = 'asset' AND column_name = 'security_cik'
			"#
		).fetch_one(
			&self.pool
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
			&self.pool
		).await?;

		let applied: Vec<(String,)> = sqlx::query_as("SELECT name FROM service_security_schema_migration").fetch_all(
			&self.pool
		).await?;

		for (name, statements) in database_schema::MIGRATIONS
		{
			if applied.iter().any(|(applied_name,)| applied_name == name)
			{
				continue;
			}

			log_info!("Applying migration {}..", name);

			for statement in statements.iter()
			{
				sqlx::raw_sql(statement).execute(&self.pool).await.map_err(
					|e| format!("Migration {} failed: {}", name, e)
				)?;
			}

			sqlx::query("INSERT INTO service_security_schema_migration (name) VALUES (?)").bind(name).execute(
				&self.pool
			).await?;
		}

		for statement in database_schema::SEED.iter().chain(database_schema::RECREATED.iter())
		{
			sqlx::raw_sql(statement).execute(&self.pool).await?;
		}

		Ok(())
	}

	pub async fn close(&self) -> Result<(), Box<dyn std::error::Error>>
	{
		log_info!("Closing connection to Database..");

		self.pool.close().await;

		Ok(())
	}

	pub fn pool(&self) -> &MySqlPool
	{
		&self.pool
	}
}
