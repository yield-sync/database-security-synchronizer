/**
* Views, dropped and created again on every start (in this order: later views read earlier ones) so edits here always
* reach the database. create_security is dropped: assets now come from service-asset.
*/
pub static RECREATED: &[&str] = &[
	"DROP PROCEDURE IF EXISTS create_security;",

	/*
	* Asset Security (asset, security and its SEC profile combined)
	*/
	r#"DROP VIEW IF EXISTS v_asset_security;"#,
	r#"
		CREATE VIEW v_asset_security AS
			SELECT
				a.name,
				a.industry,
				a.sector,
				a.updated_at,
				s.*,
				sp.sic,
				sp.ein,
				sp.entity_type,
				sp.website,
				sp.phone,
				sp.description,
				sp.business_street1,
				sp.business_street2,
				sp.business_city,
				sp.business_state,
				sp.business_country,
				sp.business_zip,
				sp.mailing_street1,
				sp.mailing_street2,
				sp.mailing_city,
				sp.mailing_state,
				sp.mailing_country,
				sp.mailing_zip
			FROM security s
			LEFT JOIN asset a
			ON s.asset_id = a.id
			LEFT JOIN security_profile sp
			ON sp.security_cik = s.cik
		;
	"#,

	/*
	* v_security_estimated_and_actual_earnings_and_revenue
	* Computed value
	*/
	r#"DROP VIEW IF EXISTS v_security_estimated_and_actual_earnings_and_revenue;"#,
	r#"
		CREATE VIEW v_security_estimated_and_actual_earnings_and_revenue AS
			SELECT
				s.cik AS security_cik,
				sf.accession_number,
				sf.report_date AS actual_report_date,
				fepsb.earnings_per_share AS actual_eps,
				frfcwc.including_assessed_tax AS actual_revenue_including_tax,
				frfcwc.excluding_assessed_tax AS actual_revenue_excluding_tax,
				seear.report_date AS estimated_report_date,
				seear.eps_estimated AS estimated_eps,
				seear.revenue_estimated AS estimated_revenue
			FROM security s

			LEFT JOIN
				filing sf
			ON
				s.cik = sf.security_cik

			LEFT JOIN
				filing_earnings_per_share_basic fepsb
			ON
				sf.accession_number = fepsb.filing_accession_number

			LEFT JOIN
				filing_revenue_from_contract_with_customer frfcwc
			ON
				sf.accession_number = frfcwc.filing_accession_number

			LEFT JOIN
				security_estimated_earnings_and_revenue seear
			ON
				s.cik = seear.security_cik
			AND
				sf.report_date = seear.report_date
		;
	"#,

	/*
	* Security Assets - Assets that the security has on its books
	*
	* Left join is done on filing because not EVERY security filing has this data. Doing a right join would
	* result in a lot of empty data in the rows returned.
	*/
	r#"DROP VIEW IF EXISTS v_security_assets;"#,
	r#"
		CREATE VIEW v_security_assets AS
			SELECT
				sf.security_cik,
				sf.accession_number,
				sf.report_date,
				sf.filing_date,
				sf.form,
				fa.end,
				fa.fp,
				fa.fy,
				fa.val AS assets

			FROM filing_assets fa

			LEFT JOIN
				filing sf
			ON
				fa.filing_accession_number = sf.accession_number
		;
	"#,

	/*
	* Security common shares outstanding - This is from filings reported
	*
	* Left join is done on filing because not EVERY security filing has this data. Doing a right join would
	* result in a lot of empty data in the rows returned.
	*/
	r#"DROP VIEW IF EXISTS v_security_common_shares_outstanding;"#,
	r#"
		CREATE VIEW v_security_common_shares_outstanding AS
			SELECT
				sf.security_cik,
				sf.accession_number,
				sf.report_date,
				sf.filing_date,
				sf.form,
				fcsso.end,
				fcsso.val AS shares_outstanding

			FROM filing_common_stock_shares_outstanding fcsso

			LEFT JOIN
				filing sf
			ON
				fcsso.filing_accession_number = sf.accession_number
		;
	"#,

	/*
	* Security entity common shares outstanding (from filings)
	*
	* Left join is done on filing because not EVERY security filing has this data. Doing a right join would
	* result in a lot of empty data in the rows returned.
	*/
	r#"DROP VIEW IF EXISTS v_security_entity_common_shares_outstanding;"#,
	r#"
		CREATE VIEW v_security_entity_common_shares_outstanding AS
			SELECT
				sf.security_cik,
				sf.accession_number,
				sf.report_date,
				sf.filing_date,
				sf.form,
				fecsso.end,
				fecsso.val AS shares_outstanding

			FROM filing_entity_common_stock_shares_outstanding fecsso

			LEFT JOIN
				filing sf
			ON
				fecsso.filing_accession_number = sf.accession_number
		;
	"#,

	/*
	* Security assets (latest)
	* Uses the "end" date from the filing, falling back to the filing date if not available.
	*
	* This view references the level 0 view v_security_assets and uses a window function to select the latest row per
	* security_cik.
	*/
	r#"DROP VIEW IF EXISTS v_security_assets_latest;"#,
	r#"
		CREATE VIEW v_security_assets_latest AS
			SELECT t.*
			FROM (
				SELECT
					vsa.*,
					ROW_NUMBER() OVER (
						PARTITION BY
							vsa.security_cik
						ORDER BY
						    COALESCE(vsa.end, vsa.filing_date) DESC,
						    vsa.accession_number DESC
					) AS rn
				FROM v_security_assets vsa
				WHERE vsa.assets IS NOT NULL
			) t
			WHERE t.rn = 1
		;
	"#,

	/*
	* Security common shares outstanding (latest)
	*
	* This view references the level 0 view v_security_common_shares_outstanding and uses a window function to select
	* the latest row per security_cik.
	*/
	r#"DROP VIEW IF EXISTS v_security_common_shares_outstanding_latest;"#,
	r#"
		CREATE VIEW v_security_common_shares_outstanding_latest AS
			SELECT t.*
			FROM (
				SELECT
					vss.*,
					ROW_NUMBER() OVER (
						PARTITION BY
							vss.security_cik
						ORDER BY
						    COALESCE(vss.end, vss.filing_date) DESC,
						    vss.accession_number DESC
					) AS rn
				FROM v_security_common_shares_outstanding vss
				WHERE vss.shares_outstanding IS NOT NULL
			) t
			WHERE t.rn = 1
		;
	"#,

	/*
	* Security entity common shares outstanding (latest)
	*
	* This view references the level 0 view v_security_entity_common_shares_outstanding and uses a window function to
	* select the latest row per security_cik.
	*/
	r#"DROP VIEW IF EXISTS v_security_entity_common_shares_outstanding_latest;"#,
	r#"
		CREATE VIEW v_security_entity_common_shares_outstanding_latest AS
			SELECT t.*
			FROM (
				SELECT
					vss.*,
					ROW_NUMBER() OVER (
						PARTITION BY
							vss.security_cik
						ORDER BY
						    COALESCE(vss.end, vss.filing_date) DESC,
						    vss.accession_number DESC
					) AS rn
				FROM v_security_entity_common_shares_outstanding vss
				WHERE vss.shares_outstanding IS NOT NULL
			) t
			WHERE t.rn = 1
		;
	"#,

	/*
	* Aggregated data for what is a "stock"
	*/
	r#"DROP VIEW IF EXISTS v_stock;"#,
	r#"
		CREATE VIEW v_stock AS
			SELECT
				sxt.*,
				sxt.ticker AS symbol,

				vas.*,
				vas.business_street1 AS address,
				vas.business_city AS city,
				vas.business_state AS state,
				vas.business_zip AS zip,
				vas.business_country AS country,
				vas.updated_at AS refreshed_on,

				-- Legacy-compatible placeholders
				NULL AS is_etf,

				COALESCE(
					vscsol.shares_outstanding,
					vsecsol.shares_outstanding
				) AS share_class_shares_outstanding,

				-- Not implemented yet
				NULL AS weighted_shares_outstanding

			FROM v_asset_security vas

			LEFT JOIN
				security_exchange_ticker sxt
			ON
				vas.cik = sxt.security_cik

			LEFT JOIN
				v_security_common_shares_outstanding_latest vscsol
			ON
				vscsol.security_cik = vas.cik

			LEFT JOIN
				v_security_entity_common_shares_outstanding_latest vsecsol
			ON
				vsecsol.security_cik = vas.cik

			ORDER BY vas.cik, sxt.ticker
		;
	"#,
];
