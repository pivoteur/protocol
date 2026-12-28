use book::{ err_utils::ErrStr, file_utils::lines_from_file };
use crate::{ paths::data_dir, collections::at_risk::AtRisk };

pub fn fetch_at_risk_assets(root_url: &str, file: &str) -> ErrStr<AtRisk> {
   let path = format!("{}/{file}", data_dir(root_url));
   let lines = lines_from_file(&path)?;
   Ok(AtRisk::from(lines))
}
