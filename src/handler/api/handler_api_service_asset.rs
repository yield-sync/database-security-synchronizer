use reqwest::Client;
use serde::Deserialize;
use serde_json::json;


#[derive(Deserialize)]
struct AssetResponse
{
	asset_id: i32,
}

/**
* Talks to service-asset, which owns the asset table.
*/
pub struct HandlerApiServiceAsset
{
	client: Client,

	/// e.g. http://service-asset.railway.internal:8080
	url: String,

	/// Sent as `Authorization: Bearer <key>`; must match service-asset's APP__SERVICE_KEY
	key: String,
}


impl HandlerApiServiceAsset
{
	pub fn new(url: String, key: String) -> Self
	{
		Self { client: Client::new(), url: url.trim_end_matches('/').to_string(), key }
	}

	/**
	* Creates the security's asset row, or updates its name, sector and industry if it already has one. Returns the
	* asset id, which is the same every time for a given CIK.
	*/
	pub async fn put_security(
		&self,
		cik: &str,
		name: &str,
		sector: &str,
		industry: &str,
	) -> Result<i32, Box<dyn std::error::Error>>
	{
		let response = self.client.post(format!("{}/asset/security", self.url)).bearer_auth(&self.key).json(
			&json!({ "cik": cik, "name": name, "sector": sector, "industry": industry })
		).send().await?;

		let status = response.status();

		if !status.is_success()
		{
			let body: String = response.text().await.unwrap_or_default();

			return Err(format!("service-asset returned {} for CIK {}: {}", status, cik, body).into());
		}

		let asset: AssetResponse = response.json().await?;

		Ok(asset.asset_id)
	}
}
