/**
* Maps an SEC SIC code to a sector and industry from the reference data seeded by database-initializer.
*
* Exact codes are matched first, then the wider SIC ranges. Anything unknown, missing or unparsable is "Other".
*/
pub fn sector_and_industry_from_sic(sic: &str) -> (&'static str, &'static str)
{
	let code: u16 = match sic.trim().parse::<u16>()
	{
		Ok(code) => code,
		Err(_) => return ("Other", "Other"),
	};

	match code
	{
		// Agriculture, forestry and fishing
		800..=899 => ("Basic Materials", "Paper, Lumber & Forest Products"),
		100..=999 => ("Consumer Defensive", "Agricultural Farm Products"),

		// Mining
		1040 => ("Basic Materials", "Gold"),
		1000..=1099 => ("Basic Materials", "Industrial Materials"),
		1220..=1229 => ("Energy", "Coal"),
		1311 => ("Energy", "Oil & Gas Exploration & Production"),
		1381 => ("Energy", "Oil & Gas Drilling"),
		1382..=1389 => ("Energy", "Oil & Gas Equipment & Services"),
		1300..=1399 => ("Energy", "Oil & Gas Exploration & Production"),
		1400..=1499 => ("Basic Materials", "Industrial Materials"),

		// Construction
		1520..=1531 => ("Consumer Cyclical", "Residential Construction"),
		1600..=1699 => ("Industrials", "Engineering & Construction"),
		1500..=1799 => ("Industrials", "Construction"),

		// Food and beverages
		2060..=2068 => ("Consumer Defensive", "Food Confectioners"),
		2070..=2079 => ("Consumer Defensive", "Agricultural Farm Products"),
		2080..=2085 => ("Consumer Defensive", "Beverages - Alcoholic"),
		2086..=2087 => ("Consumer Defensive", "Beverages - Non-Alcoholic"),
		2000..=2099 => ("Consumer Defensive", "Packaged Foods"),

		// Tobacco
		2100..=2199 => ("Consumer Defensive", "Tobacco"),

		// Textiles and apparel
		2200..=2299 => ("Industrials", "Manufacturing - Textiles"),
		2300..=2399 => ("Consumer Cyclical", "Apparel - Manufacturers"),

		// Lumber, wood and furniture
		2451..=2452 => ("Consumer Cyclical", "Residential Construction"),
		2400..=2499 => ("Basic Materials", "Paper, Lumber & Forest Products"),
		2500..=2599 => ("Consumer Cyclical", "Furnishings, Fixtures & Appliances"),

		// Paper
		2650..=2659 => ("Consumer Cyclical", "Packaging & Containers"),
		2600..=2699 => ("Basic Materials", "Paper, Lumber & Forest Products"),

		// Printing and publishing
		2750..=2799 => ("Industrials", "Specialty Business Services"),
		2700..=2749 => ("Communication Services", "Publishing"),

		// Chemicals and drugs
		2833 => ("Healthcare", "Drug Manufacturers - Specialty & Generic"),
		2834 => ("Healthcare", "Drug Manufacturers - General"),
		2835 => ("Healthcare", "Medical - Diagnostics & Research"),
		2836 => ("Healthcare", "Biotechnology"),
		2840..=2844 => ("Consumer Defensive", "Household & Personal Products"),
		2850..=2859 => ("Basic Materials", "Chemicals - Specialty"),
		2870..=2879 => ("Basic Materials", "Agricultural Inputs"),
		2890..=2899 => ("Basic Materials", "Chemicals - Specialty"),
		2800..=2899 => ("Basic Materials", "Chemicals"),

		// Petroleum refining
		2900..=2999 => ("Energy", "Oil & Gas Refining & Marketing"),

		// Rubber and plastics
		3011 => ("Consumer Cyclical", "Auto - Parts"),
		3021 => ("Consumer Cyclical", "Apparel - Footwear & Accessories"),
		3080..=3089 => ("Consumer Cyclical", "Packaging & Containers"),
		3000..=3099 => ("Industrials", "Industrial - Specialties"),

		// Leather
		3100..=3199 => ("Consumer Cyclical", "Apparel - Footwear & Accessories"),

		// Stone, clay and glass
		3220..=3229 => ("Consumer Cyclical", "Packaging & Containers"),
		3200..=3299 => ("Basic Materials", "Construction Materials"),

		// Primary metals
		3310..=3329 => ("Basic Materials", "Steel"),
		3330..=3339 => ("Basic Materials", "Aluminum"),
		3350..=3351 => ("Basic Materials", "Copper"),
		3357 => ("Industrials", "Electrical Equipment & Parts"),
		3300..=3399 => ("Industrials", "Manufacturing - Metal Fabrication"),

		// Fabricated metal products
		3410..=3412 => ("Consumer Cyclical", "Packaging & Containers"),
		3420..=3429 => ("Industrials", "Manufacturing - Tools & Accessories"),
		3480..=3489 => ("Industrials", "Aerospace & Defense"),
		3400..=3499 => ("Industrials", "Manufacturing - Metal Fabrication"),

		// Industrial machinery and computers
		3523 => ("Industrials", "Agricultural - Machinery"),
		3570..=3574 => ("Technology", "Computer Hardware"),
		3575..=3576 => ("Technology", "Communication Equipment"),
		3577 => ("Technology", "Computer Hardware"),
		3578 => ("Technology", "Hardware, Equipment & Parts"),
		3579 => ("Industrials", "Business Equipment & Supplies"),
		3500..=3599 => ("Industrials", "Industrial - Machinery"),

		// Electronics and electrical equipment
		3630..=3639 => ("Consumer Cyclical", "Furnishings, Fixtures & Appliances"),
		3651 => ("Technology", "Consumer Electronics"),
		3652 => ("Communication Services", "Entertainment"),
		3660..=3669 => ("Technology", "Communication Equipment"),
		3674 => ("Technology", "Semiconductors"),
		3670..=3679 => ("Technology", "Hardware, Equipment & Parts"),
		3695 => ("Technology", "Hardware, Equipment & Parts"),
		3600..=3699 => ("Industrials", "Electrical Equipment & Parts"),

		// Transportation equipment
		3711 => ("Consumer Cyclical", "Auto - Manufacturers"),
		3713..=3714 => ("Consumer Cyclical", "Auto - Parts"),
		3715..=3716 => ("Consumer Cyclical", "Auto - Recreational Vehicles"),
		3720..=3729 => ("Industrials", "Aerospace & Defense"),
		3730..=3732 => ("Industrials", "Aerospace & Defense"),
		3743 => ("Industrials", "Railroads"),
		3760..=3769 => ("Industrials", "Aerospace & Defense"),
		3700..=3799 => ("Consumer Cyclical", "Auto - Recreational Vehicles"),

		// Instruments
		3812 => ("Industrials", "Aerospace & Defense"),
		3826 => ("Healthcare", "Medical - Diagnostics & Research"),
		3821..=3823 => ("Industrials", "Industrial - Machinery"),
		3824..=3829 => ("Technology", "Hardware, Equipment & Parts"),
		3841 => ("Healthcare", "Medical - Instruments & Supplies"),
		3842 => ("Healthcare", "Medical - Devices"),
		3843 => ("Healthcare", "Medical - Instruments & Supplies"),
		3844 => ("Healthcare", "Medical - Equipment & Services"),
		3845 => ("Healthcare", "Medical - Devices"),
		3851 => ("Healthcare", "Medical - Instruments & Supplies"),
		3861 => ("Technology", "Consumer Electronics"),
		3873 => ("Consumer Cyclical", "Luxury Goods"),
		3800..=3899 => ("Technology", "Hardware, Equipment & Parts"),

		// Miscellaneous manufacturing
		3910..=3919 => ("Consumer Cyclical", "Luxury Goods"),
		3940..=3949 => ("Consumer Cyclical", "Leisure"),
		3950..=3959 => ("Industrials", "Business Equipment & Supplies"),
		3900..=3999 => ("Industrials", "Manufacturing - Miscellaneous"),

		// Transportation
		4000..=4099 => ("Industrials", "Railroads"),
		4100..=4199 => ("Industrials", "General Transportation"),
		4210..=4219 => ("Industrials", "Trucking"),
		4220..=4299 => ("Industrials", "Integrated Freight & Logistics"),
		4400..=4499 => ("Industrials", "Marine Shipping"),
		4513 => ("Industrials", "Integrated Freight & Logistics"),
		4500..=4599 => ("Industrials", "Airlines, Airports & Air Services"),
		4600..=4699 => ("Energy", "Oil & Gas Midstream"),
		4731 => ("Industrials", "Integrated Freight & Logistics"),
		4700..=4799 => ("Consumer Cyclical", "Travel Services"),

		// Communications
		4830..=4839 => ("Communication Services", "Broadcasting"),
		4800..=4899 => ("Communication Services", "Telecommunications Services"),

		// Utilities and waste
		4911 => ("Utilities", "Regulated Electric"),
		4922..=4923 => ("Energy", "Oil & Gas Midstream"),
		4924 => ("Utilities", "Regulated Gas"),
		4931..=4932 => ("Utilities", "Diversified Utilities"),
		4941 => ("Utilities", "Regulated Water"),
		4950..=4959 => ("Industrials", "Waste Management"),
		4961 => ("Utilities", "Independent Power Producers"),
		4991 => ("Utilities", "Independent Power Producers"),
		4900..=4999 => ("Utilities", "General Utilities"),

		// Wholesale trade
		5045 => ("Technology", "Technology Distributors"),
		5047 => ("Healthcare", "Medical - Distribution"),
		5065 => ("Technology", "Technology Distributors"),
		5122 => ("Healthcare", "Medical - Distribution"),
		5140..=5149 => ("Consumer Defensive", "Food Distribution"),
		5170..=5172 => ("Energy", "Oil & Gas Refining & Marketing"),
		5180..=5182 => ("Consumer Defensive", "Food Distribution"),
		5000..=5199 => ("Industrials", "Industrial - Distribution"),

		// Retail trade
		5200..=5299 => ("Consumer Cyclical", "Home Improvement"),
		5311 => ("Consumer Cyclical", "Department Stores"),
		5300..=5399 => ("Consumer Defensive", "Discount Stores"),
		5400..=5499 => ("Consumer Defensive", "Grocery Stores"),
		5531 => ("Consumer Cyclical", "Auto - Parts"),
		5500..=5599 => ("Consumer Cyclical", "Auto - Dealerships"),
		5600..=5699 => ("Consumer Cyclical", "Apparel - Retail"),
		5800..=5899 => ("Consumer Cyclical", "Restaurants"),
		5912 => ("Healthcare", "Medical - Pharmaceuticals"),
		5940..=5944 => ("Consumer Cyclical", "Luxury Goods"),
		5200..=5999 => ("Consumer Cyclical", "Specialty Retail"),

		// Banks and credit
		6021 => ("Financial Services", "Banks - Diversified"),
		6022..=6036 => ("Financial Services", "Banks - Regional"),
		6000..=6099 => ("Financial Services", "Financial - Credit Services"),
		6162..=6163 => ("Financial Services", "Financial - Mortgages"),
		6100..=6179 => ("Financial Services", "Financial - Credit Services"),
		6100..=6199 => ("Financial Services", "Financial - Diversified"),

		// Brokers, exchanges and asset managers
		6200..=6231 => ("Financial Services", "Financial - Capital Markets"),
		6282 => ("Financial Services", "Asset Management"),
		6200..=6299 => ("Financial Services", "Financial - Capital Markets"),

		// Insurance
		6311 => ("Financial Services", "Insurance - Life"),
		6321..=6324 => ("Healthcare", "Medical - Healthcare Plans"),
		6331 => ("Financial Services", "Insurance - Property & Casualty"),
		6351..=6361 => ("Financial Services", "Insurance - Specialty"),
		6411 => ("Financial Services", "Insurance - Brokers"),
		6300..=6499 => ("Financial Services", "Insurance - Diversified"),

		// Real estate
		6531 => ("Real Estate", "Real Estate - Services"),
		6552 => ("Real Estate", "Real Estate - Development"),
		6500..=6599 => ("Real Estate", "Real Estate - Diversified"),

		// Holding and investment offices
		6770 => ("Financial Services", "Shell Companies"),
		6792 => ("Energy", "Oil & Gas Exploration & Production"),
		6794 => ("Industrials", "Specialty Business Services"),
		6795 => ("Basic Materials", "Industrial Materials"),
		6798 => ("Real Estate", "REIT - Diversified"),
		6700..=6799 => ("Financial Services", "Asset Management"),

		// Hotels and personal services
		7000..=7099 => ("Consumer Cyclical", "Travel Lodging"),
		7200..=7299 => ("Consumer Cyclical", "Personal Products & Services"),

		// Business services and software
		7310..=7311 => ("Communication Services", "Advertising Agencies"),
		7320..=7323 => ("Industrials", "Consulting Services"),
		7330..=7331 => ("Communication Services", "Advertising Agencies"),
		7350..=7359 => ("Industrials", "Rental & Leasing Services"),
		7360..=7363 => ("Industrials", "Staffing & Employment Services"),
		7370 => ("Communication Services", "Internet Content & Information"),
		7371 => ("Technology", "Information Technology Services"),
		7372 => ("Technology", "Software - Application"),
		7373..=7374 => ("Technology", "Information Technology Services"),
		7377 => ("Industrials", "Rental & Leasing Services"),
		7370..=7379 => ("Technology", "Information Technology Services"),
		7380..=7382 => ("Industrials", "Security & Protection Services"),
		7385 => ("Communication Services", "Telecommunications Services"),
		7300..=7399 => ("Industrials", "Specialty Business Services"),

		// Auto rental and repair
		7500..=7519 => ("Industrials", "Rental & Leasing Services"),
		7500..=7699 => ("Industrials", "Specialty Business Services"),

		// Motion pictures and recreation
		7800..=7899 => ("Communication Services", "Entertainment"),
		7900..=7999 => ("Consumer Cyclical", "Leisure"),

		// Health services
		8071 => ("Healthcare", "Medical - Diagnostics & Research"),
		8000..=8099 => ("Healthcare", "Medical - Care Facilities"),

		// Legal, education and social services
		8100..=8199 => ("Industrials", "Specialty Business Services"),
		8200..=8299 => ("Consumer Defensive", "Education & Training Services"),
		8300..=8399 => ("Consumer Cyclical", "Personal Products & Services"),

		// Engineering, research and management services
		8711 => ("Industrials", "Engineering & Construction"),
		8731 => ("Healthcare", "Biotechnology"),
		8734 => ("Healthcare", "Medical - Diagnostics & Research"),
		8741..=8742 => ("Industrials", "Consulting Services"),
		8700..=8799 => ("Industrials", "Specialty Business Services"),

		// Non-operating establishments
		9995 => ("Financial Services", "Shell Companies"),

		_ => ("Other", "Other"),
	}
}


#[cfg(test)]
mod tests
{
	use super::*;


	/// Sectors seeded by database-initializer (src/yield_sync_v1/initial_data.rs)
	const SEEDED_SECTORS: &[&str] = &[
		"Basic Materials",
		"Cash",
		"Communication Services",
		"Consumer Cyclical",
		"Consumer Defensive",
		"Energy",
		"Financial Services",
		"Healthcare",
		"Industrials",
		"Macro",
		"Other",
		"Real Estate",
		"Technology",
		"Utilities",
	];

	/// Industries seeded by database-initializer (src/yield_sync_v1/initial_data.rs)
	const SEEDED_INDUSTRIES: &[&str] = &[
		"Steel", "Silver", "Other Precious Metals", "Gold", "Copper", "Aluminum", "Paper, Lumber & Forest Products",
		"Industrial Materials", "Construction Materials", "Chemicals - Specialty", "Chemicals", "Agricultural Inputs",
		"Telecommunications Services", "Internet Content & Information", "Publishing", "Broadcasting",
		"Advertising Agencies", "Entertainment", "Travel Lodging", "Travel Services", "Specialty Retail",
		"Luxury Goods", "Home Improvement", "Residential Construction", "Department Stores",
		"Personal Products & Services", "Leisure", "Gambling, Resorts & Casinos", "Furnishings, Fixtures & Appliances",
		"Restaurants", "Auto - Parts", "Auto - Manufacturers", "Auto - Recreational Vehicles", "Auto - Dealerships",
		"Apparel - Retail", "Apparel - Manufacturers", "Apparel - Footwear & Accessories", "Packaging & Containers",
		"Tobacco", "Grocery Stores", "Discount Stores", "Household & Personal Products", "Packaged Foods",
		"Food Distribution", "Food Confectioners", "Agricultural Farm Products", "Education & Training Services",
		"Beverages - Wineries & Distilleries", "Beverages - Non-Alcoholic", "Beverages - Alcoholic", "Uranium", "Solar",
		"Oil & Gas Refining & Marketing", "Oil & Gas Midstream", "Oil & Gas Integrated",
		"Oil & Gas Exploration & Production", "Oil & Gas Equipment & Services", "Oil & Gas Energy", "Oil & Gas Drilling",
		"Coal", "Shell Companies", "Investment - Banking & Investment Services", "Insurance - Specialty",
		"Insurance - Reinsurance", "Insurance - Property & Casualty", "Insurance - Life", "Insurance - Diversified",
		"Insurance - Brokers", "Financial - Mortgages", "Financial - Diversified", "Financial - Data & Stock Exchanges",
		"Financial - Credit Services", "Financial - Conglomerates", "Financial - Capital Markets", "Banks - Regional",
		"Banks - Diversified", "Banks", "Asset Management", "Asset Management - Bonds", "Asset Management - Income",
		"Asset Management - Leveraged", "Asset Management - Cryptocurrency", "Asset Management - Global",
		"Medical - Specialties", "Medical - Pharmaceuticals", "Medical - Instruments & Supplies",
		"Medical - Healthcare Plans", "Medical - Healthcare Information Services", "Medical - Equipment & Services",
		"Medical - Distribution", "Medical - Diagnostics & Research", "Medical - Devices", "Medical - Care Facilities",
		"Drug Manufacturers - Specialty & Generic", "Drug Manufacturers - General", "Biotechnology",
		"Waste Management", "Trucking", "Railroads", "Aerospace & Defense", "Marine Shipping",
		"Integrated Freight & Logistics", "Airlines, Airports & Air Services", "General Transportation",
		"Manufacturing - Tools & Accessories", "Manufacturing - Textiles", "Manufacturing - Miscellaneous",
		"Manufacturing - Metal Fabrication", "Industrial - Distribution", "Industrial - Specialties",
		"Industrial - Pollution & Treatment Controls", "Environmental Services", "Industrial - Machinery",
		"Industrial - Infrastructure Operations", "Industrial - Capital Goods", "Consulting Services",
		"Business Equipment & Supplies", "Staffing & Employment Services", "Rental & Leasing Services",
		"Engineering & Construction", "Security & Protection Services", "Specialty Business Services", "Construction",
		"Conglomerates", "Electrical Equipment & Parts", "Agricultural - Machinery", "Agricultural - Commodities/Milling",
		"REIT - Specialty", "REIT - Retail", "REIT - Residential", "REIT - Office", "REIT - Mortgage",
		"REIT - Industrial", "REIT - Hotel & Motel", "REIT - Healthcare Facilities", "REIT - Diversified",
		"Real Estate - Services", "Real Estate - Diversified", "Real Estate - Development", "Real Estate - General",
		"Information Technology Services", "Hardware, Equipment & Parts", "Computer Hardware",
		"Electronic Gaming & Multimedia", "Software - Services", "Software - Infrastructure", "Software - Application",
		"Semiconductors", "Media & Entertainment", "Communication Equipment", "Technology Distributors",
		"Consumer Electronics", "Renewable Utilities", "Regulated Water", "Regulated Gas", "Regulated Electric",
		"Independent Power Producers", "Diversified Utilities", "General Utilities", "Decentralized Exchange",
		"Decentralized Protocol", "Other", "Stablecoin",
	];


	#[test]
	fn every_sic_code_maps_to_seeded_values()
	{
		for code in 0..=9999
		{
			let (sector, industry) = sector_and_industry_from_sic(&code.to_string());

			assert!(SEEDED_SECTORS.contains(&sector), "SIC {} maps to unseeded sector {}", code, sector);
			assert!(SEEDED_INDUSTRIES.contains(&industry), "SIC {} maps to unseeded industry {}", code, industry);
		}
	}

	#[test]
	fn known_companies_map_to_expected_values()
	{
		// Apple, Microsoft, Nvidia, Exxon, JPMorgan, a state bank, Duke Energy, Amazon, UnitedHealth, a REIT
		assert_eq!(sector_and_industry_from_sic("3571"), ("Technology", "Computer Hardware"));
		assert_eq!(sector_and_industry_from_sic("7372"), ("Technology", "Software - Application"));
		assert_eq!(sector_and_industry_from_sic("3674"), ("Technology", "Semiconductors"));
		assert_eq!(sector_and_industry_from_sic("2911"), ("Energy", "Oil & Gas Refining & Marketing"));
		assert_eq!(sector_and_industry_from_sic("6021"), ("Financial Services", "Banks - Diversified"));
		assert_eq!(sector_and_industry_from_sic("6022"), ("Financial Services", "Banks - Regional"));
		assert_eq!(sector_and_industry_from_sic("4911"), ("Utilities", "Regulated Electric"));
		assert_eq!(sector_and_industry_from_sic("5961"), ("Consumer Cyclical", "Specialty Retail"));
		assert_eq!(sector_and_industry_from_sic("6324"), ("Healthcare", "Medical - Healthcare Plans"));
		assert_eq!(sector_and_industry_from_sic("6798"), ("Real Estate", "REIT - Diversified"));
	}

	#[test]
	fn missing_or_bad_sic_is_other()
	{
		assert_eq!(sector_and_industry_from_sic(""), ("Other", "Other"));
		assert_eq!(sector_and_industry_from_sic("abc"), ("Other", "Other"));
		assert_eq!(sector_and_industry_from_sic("0000"), ("Other", "Other"));
		assert_eq!(sector_and_industry_from_sic(" 3571 "), ("Technology", "Computer Hardware"));
	}
}
