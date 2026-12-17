use std::sync::Arc;
use sqlx::FromRow;
use super::database_connection::DatabaseConnection;


#[derive(Debug, FromRow)]
pub struct SecurityRow
{
}

pub struct TableSecurity
{
	db_connection: Arc<DatabaseConnection>,
}


impl TableSecurity
{
	pub fn new(db_connection: Arc<DatabaseConnection>) -> Self
	{
		Self { db_connection }
	}

	pub async fn get_by_cik(&self, cik: &str) -> Result<Option<SecurityRow>, Box<dyn std::error::Error>>
	{
		let row = sqlx::query_as::<_, SecurityRow>("SELECT cik FROM security WHERE cik = ?").bind(cik).fetch_optional(
			&*self.db_connection.pool()
		).await?;

		Ok(row)
	}

	/**
	* Create the asset and security rows in one transaction (stored procedure create_security, defined by
	* database-initializer). Any failure rolls both back. Returns the new asset id.
	*
	* @dev Must not run inside an open transaction: the procedure's START TRANSACTION would commit it.
	*/
	pub async fn create_row(
		&self,
		cik: &str,
		name: &str,
		business_city: &str,
		business_country: &str,
		business_state: &str,
		business_street1: &str,
		business_zip: &str,
		description: &str,
		ein: &str,
		entity_type: &str,
		phone: &str,
		sic: &str,
		website: &str,
	) -> Result<i32, Box<dyn std::error::Error>>
	{
		let (asset_id,): (i32,) = sqlx::query_as("CALL create_security(?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)").bind(
			cik
		).bind(
			name
		).bind(
			business_city
		).bind(
			business_country
		).bind(
			business_state
		).bind(
			business_street1
		).bind(
			business_zip
		).bind(
			description
		).bind(
			ein
		).bind(
			entity_type
		).bind(
			phone
		).bind(
			sic
		).bind(
			website
		).fetch_one(
			self.db_connection.pool()
		).await?;

		Ok(asset_id)
	}

	/**
	* Write the security's SEC profile, creating the security_profile row if it doesn't exist (database-initializer
	* empties that table whenever its schema changes).
	*/
	pub async fn update_row(
		&self,
		cik: &str,
		business_city: &str,
		business_country: &str,
		business_state: &str,
		business_street1: &str,
		business_zip: &str,
		description: &str,
		ein: &str,
		entity_type: &str,
		phone: &str,
		sic: &str,
		website: &str,
	) -> Result<SecurityRow, Box<dyn std::error::Error>>
	{
		sqlx::query(
			r#"
				INSERT INTO security_profile (
					business_city,
					business_country,
					business_state,
					business_street1,
					business_zip,
					description,
					ein,
					entity_type,
					phone,
					sic,
					website,
					security_cik
				)
				VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
				ON DUPLICATE KEY UPDATE
					business_city = VALUES(business_city),
					business_country = VALUES(business_country),
					business_state = VALUES(business_state),
					business_street1 = VALUES(business_street1),
					business_zip = VALUES(business_zip),
					description = VALUES(description),
					ein = VALUES(ein),
					entity_type = VALUES(entity_type),
					phone = VALUES(phone),
					sic = VALUES(sic),
					website = VALUES(website)
			"#
		).bind(
			business_city
		).bind(
			business_country
		).bind(
			business_state
		).bind(
			business_street1
		).bind(
			business_zip
		).bind(
			description
		).bind(
			ein
		).bind(
			entity_type
		).bind(
			phone
		).bind(
			sic
		).bind(
			website
		).bind(
			cik
		).execute(
			self.db_connection.pool()
		).await?;

		// Fetch and return the updated row
		let security = sqlx::query_as::<_, SecurityRow>(
			"SELECT * FROM security WHERE cik = ?"
		).bind(
	   		cik
		).fetch_one(
			self.db_connection.pool()
		).await?;

		Ok(security)
	}

	/**
	* Set the sector and industry on the security's asset row. Values missing from the sector / industry reference
	* tables fall back to "Other" so the foreign keys never fail.
	*/
	pub async fn update_asset_sector_and_industry(
		&self,
		cik: &str,
		sector: &str,
		industry: &str,
	) -> Result<(), Box<dyn std::error::Error>>
	{
		sqlx::query(
			r#"
				UPDATE asset
				INNER JOIN security ON security.asset_id = asset.id
				SET
					asset.sector = COALESCE((SELECT s.sector FROM sector s WHERE s.sector = ?), 'Other'),
					asset.industry = COALESCE((SELECT i.industry FROM industry i WHERE i.industry = ?), 'Other')
				WHERE
					security.cik = ?
			"#
		).bind(
			sector
		).bind(
			industry
		).bind(
			cik
		).execute(
			self.db_connection.pool()
		).await?;

		Ok(())
	}
}


/*
* Needs a yield_sync_v1 database built by database-initializer (with its procedures):
*
*	APP__DATABASE__URL=mysql://root:password@127.0.0.1:3306/yield_sync_v1 cargo test -- --ignored --test-threads=1
*/
#[cfg(test)]
mod tests
{
	use super::*;


	async fn asset_count(table: &TableSecurity) -> i64
	{
		let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM asset").fetch_one(
			table.db_connection.pool()
		).await.unwrap();

		n
	}

	#[tokio::test]
	#[ignore]
	async fn create_row_is_atomic()
	{
		let table = TableSecurity::new(Arc::new(DatabaseConnection::new().await.unwrap()));

		sqlx::query("DELETE FROM asset WHERE id IN (SELECT asset_id FROM security WHERE cik = '9999999')").execute(
			table.db_connection.pool()
		).await.unwrap();

		let before: i64 = asset_count(&table).await;

		let asset_id: i32 = table.create_row(
			"9999999",
			"Test Corp",
			"Austin",
			"US",
			"TX",
			"1 Test Way",
			"73301",
			"A test company",
			"123456789",
			"operating",
			"555-0100",
			"1234",
			"test.example",
		).await.unwrap();

		assert!(asset_id > 0);
		assert!(table.get_by_cik("9999999").await.unwrap().is_some());
		assert_eq!(asset_count(&table).await, before + 1);

		// Same CIK again: the asset insert succeeds, the security insert fails, both roll back
		let duplicate = table.create_row(
			"9999999",
			"Test Corp Copy",
			"",
			"",
			"",
			"",
			"",
			"",
			"",
			"",
			"",
			"",
			"",
		).await;

		assert!(duplicate.is_err(), "duplicate CIK must fail");
		assert!(duplicate.unwrap_err().to_string().contains("Duplicate entry"), "original error is passed through");
		assert_eq!(asset_count(&table).await, before + 1, "no orphan asset row after the failure");

		sqlx::query("DELETE FROM asset WHERE id = ?").bind(asset_id).execute(table.db_connection.pool()).await.unwrap();
	}

	#[tokio::test]
	#[ignore]
	async fn update_row_recreates_missing_profile()
	{
		let table = TableSecurity::new(Arc::new(DatabaseConnection::new().await.unwrap()));

		sqlx::query("DELETE FROM asset WHERE id IN (SELECT asset_id FROM security WHERE cik = '9999998')").execute(
			table.db_connection.pool()
		).await.unwrap();

		let asset_id: i32 = table.create_row(
			"9999998",
			"Test Corp",
			"Austin",
			"US",
			"TX",
			"1 Test Way",
			"73301",
			"A test company",
			"123456789",
			"operating",
			"555-0100",
			"1234",
			"test.example",
		).await.unwrap();

		// What a rebuild of the SEC tables leaves behind: the security row without its profile
		sqlx::query("DELETE FROM security_profile WHERE security_cik = '9999998'").execute(
			table.db_connection.pool()
		).await.unwrap();

		table.update_row(
			"9999998",
			"Dallas",
			"US",
			"TX",
			"2 Test Way",
			"75201",
			"Moved",
			"123456789",
			"operating",
			"555-0101",
			"5678",
			"test.example",
		).await.unwrap();

		let (city, sic): (String, String) = sqlx::query_as(
			"SELECT business_city, sic FROM security_profile WHERE security_cik = '9999998'"
		).fetch_one(
			table.db_connection.pool()
		).await.unwrap();

		assert_eq!((city.as_str(), sic.as_str()), ("Dallas", "5678"));

		// A second update changes the existing row
		table.update_row(
			"9999998",
			"Houston",
			"US",
			"TX",
			"3 Test Way",
			"77001",
			"Moved again",
			"123456789",
			"operating",
			"555-0102",
			"5678",
			"test.example",
		).await.unwrap();

		let (city,): (String,) = sqlx::query_as(
			"SELECT business_city FROM security_profile WHERE security_cik = '9999998'"
		).fetch_one(
			table.db_connection.pool()
		).await.unwrap();

		assert_eq!(city, "Houston");

		sqlx::query("DELETE FROM asset WHERE id = ?").bind(asset_id).execute(table.db_connection.pool()).await.unwrap();
	}
}
