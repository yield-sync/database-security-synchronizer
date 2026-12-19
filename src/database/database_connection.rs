use std::str::FromStr;

use sqlx::mysql::MySqlConnectOptions;
use sqlx::MySqlPool;

use crate::database_schema;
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

		let options: MySqlConnectOptions = MySqlConnectOptions::from_str(&database_url)?;

		database_schema::create_database(&options).await?;

		let pool = MySqlPool::connect_with(options).await?;

		log_info!("Database connection established");

		Ok(Self { pool })
	}

	/**
	* Creates this service's tables, seeds and views. See database_schema::prepare.
	*/
	pub async fn prepare(&self) -> Result<(), Box<dyn std::error::Error>>
	{
		database_schema::prepare(&self.pool).await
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
