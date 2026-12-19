/**
* Views, dropped and created again on every start so edits here always reach the database.
*
* This service has none now. Nothing read these views (server queries the tables itself, service-portfolio asks
* POST /security/batch), so they are only dropped.
*/
pub static RECREATED: &[&str] = &[
	"DROP VIEW IF EXISTS v_asset_security;",
	"DROP VIEW IF EXISTS v_security_estimated_and_actual_earnings_and_revenue;",
	"DROP VIEW IF EXISTS v_security_assets;",
	"DROP VIEW IF EXISTS v_security_common_shares_outstanding;",
	"DROP VIEW IF EXISTS v_security_entity_common_shares_outstanding;",
	"DROP VIEW IF EXISTS v_security_assets_latest;",
	"DROP VIEW IF EXISTS v_security_common_shares_outstanding_latest;",
	"DROP VIEW IF EXISTS v_security_entity_common_shares_outstanding_latest;",
	"DROP VIEW IF EXISTS v_stock;",
];
