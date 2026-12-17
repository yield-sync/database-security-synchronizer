/**
* Numbered migrations for the tables this service owns. Each runs once and is recorded in
* service_security_schema_migration. Never edit one that has been deployed; add a new one instead.
*/
pub static MIGRATIONS: &[(&str, &[&str])] = &[
	(
		"0001_initial_tables",
		&[
			r#"
				CREATE TABLE IF NOT EXISTS sec_filing_info (
					table_name VARCHAR(64) NOT NULL,
					column_name VARCHAR(64) NOT NULL,
					taxonomy VARCHAR(16) NOT NULL,
					tag VARCHAR(255) NOT NULL,
					unit VARCHAR(32) NOT NULL,
					PRIMARY KEY (table_name, column_name),
					UNIQUE KEY uq_sec_tag (taxonomy, tag, unit)
				)
			"#,
			r#"
				CREATE TABLE IF NOT EXISTS sec_submission_file_hash (
					id BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
					submission_file_name VARCHAR(255) NOT NULL UNIQUE,
					hash BINARY(64) NOT NULL
				) ENGINE=InnoDB;
			"#,
			r#"
				CREATE TABLE IF NOT EXISTS security (
					asset_id INT NOT NULL UNIQUE,
					FOREIGN KEY (asset_id) REFERENCES asset(id) ON DELETE CASCADE,

					cik VARCHAR(12) NOT NULL PRIMARY KEY,

					-- SEC Info
					sic VARCHAR(12) NULL DEFAULT NULL,
					ein VARCHAR(12) NULL DEFAULT NULL,
					entity_type VARCHAR(255) NULL DEFAULT NULL,
					ipo_date DATE,

					-- Company Info
					ceo VARCHAR(255) NULL DEFAULT NULL,
					full_time_employees INT NOT NULL DEFAULT 0,
					website VARCHAR(255) NULL DEFAULT NULL,
					phone VARCHAR(255) NULL DEFAULT NULL,
					description TEXT NULL DEFAULT NULL,

					-- -- Business Address
					business_street1 VARCHAR(255) NULL DEFAULT NULL,
					business_street2 VARCHAR(255) NULL DEFAULT NULL,
					business_city VARCHAR(255) NULL DEFAULT NULL,
					business_state VARCHAR(255) NULL DEFAULT NULL,
					business_country VARCHAR(255) NULL DEFAULT NULL,
					business_zip VARCHAR(255) NULL DEFAULT NULL,

					-- -- Mailing Address
					mailing_street1 VARCHAR(255) NULL DEFAULT NULL,
					mailing_street2 VARCHAR(255) NULL DEFAULT NULL,
					mailing_city VARCHAR(255) NULL DEFAULT NULL,
					mailing_state VARCHAR(255) NULL DEFAULT NULL,
					mailing_country VARCHAR(255) NULL DEFAULT NULL,
					mailing_zip VARCHAR(255) NULL DEFAULT NULL,

					-- Internal Info
					price_on_refresh DECIMAL(12, 6) NOT NULL DEFAULT 0,

					-- Indexes
					INDEX idx_cik (cik),
					INDEX idx_asset_id (asset_id),
					INDEX idx_industry (entity_type)
				);
			"#,
			r#"
				CREATE TABLE IF NOT EXISTS security_exchange_ticker (
					security_cik VARCHAR(12) NOT NULL,
					FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,

					exchange VARCHAR(10) NOT NULL,

					ticker VARCHAR(10) NOT NULL,

					UNIQUE KEY uniq_exchange_ticker (exchange, ticker)
				);
			"#,
			r#"
				CREATE TABLE IF NOT EXISTS security_estimated_earnings_and_revenue (
					security_cik VARCHAR(12) NOT NULL,
					FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,

					report_date DATE NOT NULL,

					eps_estimated DECIMAL(12,6) DEFAULT NULL,

					revenue_estimated BIGINT DEFAULT NULL,

					UNIQUE KEY security_cik_report_date (security_cik, report_date)
				);
			"#,
			r#"
				CREATE TABLE IF NOT EXISTS filing (
					security_cik VARCHAR(12) NOT NULL,
					FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,

					accession_number VARCHAR(20) NOT NULL PRIMARY KEY,

					form VARCHAR(32) NOT NULL,

					filing_date DATE NOT NULL,

					report_date DATE NULL,

					acceptance DATETIME NOT NULL,

					-- Indexes
					INDEX idx_filing_form (form),
					INDEX idx_filing_filing_date (filing_date),
					INDEX idx_filing_report_date (report_date),
					INDEX idx_filing_cik_report_date (security_cik, report_date)
				);
			"#,
			r#"
				CREATE TABLE IF NOT EXISTS filing_assets (
					filing_accession_number VARCHAR(20) NOT NULL,
					FOREIGN KEY (filing_accession_number) REFERENCES filing(
						accession_number
					) ON DELETE CASCADE,

					end DATE NOT NULL,

					fp VARCHAR(2) NOT NULL,

					fy VARCHAR(4) NOT NULL,

					val DECIMAL(20,2) NOT NULL,

					-- Constraints
					UNIQUE KEY filing_accession_number_filed_end (
						filing_accession_number,
						end
					),

					INDEX idx_end (end)
				);
			"#,
			r#"
				CREATE TABLE IF NOT EXISTS filing_common_stock_shares_outstanding (
					filing_accession_number VARCHAR(20) NOT NULL PRIMARY KEY,

					FOREIGN KEY (filing_accession_number) REFERENCES filing(
						accession_number
					) ON DELETE CASCADE,

					end DATE NOT NULL,

					fp VARCHAR(2) NOT NULL,

					fy VARCHAR(4) NOT NULL,

					val DECIMAL(20,2) NOT NULL
				);
			"#,
			r#"
				CREATE TABLE IF NOT EXISTS filing_earnings_per_share_basic (
					filing_accession_number VARCHAR(20) NOT NULL PRIMARY KEY,
					FOREIGN KEY (filing_accession_number) REFERENCES filing(
						accession_number
					) ON DELETE CASCADE,

					earnings_per_share DECIMAL(12,6) DEFAULT NULL
				);
			"#,
			r#"
				CREATE TABLE IF NOT EXISTS filing_entity_common_stock_shares_outstanding (
					filing_accession_number VARCHAR(20) NOT NULL PRIMARY KEY,
					FOREIGN KEY (filing_accession_number) REFERENCES filing(
						accession_number
					) ON DELETE CASCADE,

					end DATE NOT NULL,

					fp VARCHAR(2) NOT NULL,

					fy VARCHAR(4) NOT NULL,

					val DECIMAL(20,2) NOT NULL
				);
			"#,
			r#"
				CREATE TABLE IF NOT EXISTS filing_liabilities (
					filing_accession_number VARCHAR(20) NOT NULL,
					FOREIGN KEY (filing_accession_number) REFERENCES filing(
						accession_number
					) ON DELETE CASCADE,

					end DATE NOT NULL,

					fp VARCHAR(2) NOT NULL,

					fy VARCHAR(4) NOT NULL,

					val DECIMAL(20,2) NOT NULL,

					-- Constraints
					UNIQUE KEY filing_accession_number_filed_end (
						filing_accession_number,
						end
					),

					INDEX idx_end (end)
				);
			"#,
			r#"
				CREATE TABLE IF NOT EXISTS filing_revenue_from_contract_with_customer (
					filing_accession_number VARCHAR(20) NOT NULL PRIMARY KEY,
					FOREIGN KEY (filing_accession_number) REFERENCES filing(
						accession_number
					) ON DELETE CASCADE,

					-- Companies usually report one of the two concepts; the other is NULL
					excluding_assessed_tax DECIMAL(20,2) NULL DEFAULT NULL,
					including_assessed_tax DECIMAL(20,2) NULL DEFAULT NULL
				);
			"#,
		],
	),
	(
		"0002_move_sec_profile_to_security_profile",
		&[
			r#"
				CREATE TABLE IF NOT EXISTS security_profile (
					security_cik VARCHAR(12) NOT NULL PRIMARY KEY,
					FOREIGN KEY (security_cik) REFERENCES security(cik) ON DELETE CASCADE,
					sic VARCHAR(12) NULL DEFAULT NULL,
					ein VARCHAR(12) NULL DEFAULT NULL,
					entity_type VARCHAR(255) NULL DEFAULT NULL,
					website VARCHAR(255) NULL DEFAULT NULL,
					phone VARCHAR(255) NULL DEFAULT NULL,
					description TEXT NULL DEFAULT NULL,
					-- Business Address
					business_street1 VARCHAR(255) NULL DEFAULT NULL,
					business_street2 VARCHAR(255) NULL DEFAULT NULL,
					business_city VARCHAR(255) NULL DEFAULT NULL,
					business_state VARCHAR(255) NULL DEFAULT NULL,
					business_country VARCHAR(255) NULL DEFAULT NULL,
					business_zip VARCHAR(255) NULL DEFAULT NULL,
					-- Mailing Address
					mailing_street1 VARCHAR(255) NULL DEFAULT NULL,
					mailing_street2 VARCHAR(255) NULL DEFAULT NULL,
					mailing_city VARCHAR(255) NULL DEFAULT NULL,
					mailing_state VARCHAR(255) NULL DEFAULT NULL,
					mailing_country VARCHAR(255) NULL DEFAULT NULL,
					mailing_zip VARCHAR(255) NULL DEFAULT NULL,
					-- Indexes
					INDEX idx_entity_type (entity_type)
				);
			"#,
			// Keep the profiles already pulled instead of waiting for the next full sync
			r#"
				INSERT INTO security_profile (
					security_cik,
					sic,
					ein,
					entity_type,
					website,
					phone,
					description,
					business_street1,
					business_street2,
					business_city,
					business_state,
					business_country,
					business_zip,
					mailing_street1,
					mailing_street2,
					mailing_city,
					mailing_state,
					mailing_country,
					mailing_zip
				)
				SELECT
					cik,
					sic,
					ein,
					entity_type,
					website,
					phone,
					description,
					business_street1,
					business_street2,
					business_city,
					business_state,
					business_country,
					business_zip,
					mailing_street1,
					mailing_street2,
					mailing_city,
					mailing_state,
					mailing_country,
					mailing_zip
				FROM security
				ON DUPLICATE KEY UPDATE security_cik = VALUES(security_cik)
				;
			"#,
			r#"
				ALTER TABLE security
					DROP COLUMN sic,
					DROP COLUMN ein,
					DROP COLUMN entity_type,
					DROP COLUMN website,
					DROP COLUMN phone,
					DROP COLUMN description,
					DROP COLUMN business_street1,
					DROP COLUMN business_street2,
					DROP COLUMN business_city,
					DROP COLUMN business_state,
					DROP COLUMN business_country,
					DROP COLUMN business_zip,
					DROP COLUMN mailing_street1,
					DROP COLUMN mailing_street2,
					DROP COLUMN mailing_city,
					DROP COLUMN mailing_state,
					DROP COLUMN mailing_country,
					DROP COLUMN mailing_zip
				;
			"#,
		],
	),
];

/**
* Runs on every start; keeps sec_filing_info matching this file.
*/
pub static SEED: &[&str] = &[
	// SEC filing info: which SEC tag fills which filing table column
	r#"
		INSERT INTO sec_filing_info (
			table_name,
			column_name,
			taxonomy,
			tag,
			unit
		)
		VALUES
			('filing_assets', 'val', 'us-gaap', 'Assets', 'USD'),
			('filing_liabilities', 'val', 'us-gaap', 'Liabilities', 'USD'),
			('filing_common_stock_shares_outstanding', 'val', 'us-gaap', 'CommonStockSharesOutstanding', 'shares'),
			(
				'filing_entity_common_stock_shares_outstanding',
				'val',
				'dei',
				'EntityCommonStockSharesOutstanding',
				'shares'
			),
			('filing_earnings_per_share_basic', 'earnings_per_share', 'us-gaap', 'EarningsPerShareBasic', 'USD/shares'),
			(
				'filing_revenue_from_contract_with_customer',
				'excluding_assessed_tax',
				'us-gaap',
				'RevenueFromContractWithCustomerExcludingAssessedTax',
				'USD'
			),
			(
				'filing_revenue_from_contract_with_customer',
				'including_assessed_tax',
				'us-gaap',
				'RevenueFromContractWithCustomerIncludingAssessedTax',
				'USD'
			)
		ON DUPLICATE KEY UPDATE
			taxonomy = VALUES(taxonomy),
			tag = VALUES(tag),
			unit = VALUES(unit)
	"#,
];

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
