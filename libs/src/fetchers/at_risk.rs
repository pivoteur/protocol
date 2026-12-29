use book::{
   debug,
   csv_utils::list_csv,
   err_utils::ErrStr,
   file_utils::lines_from_file,
   list_utils::tail,
   string_utils::is_are
};
use crate::{ paths::data_dir, collections::at_risk::AtRisk };

pub fn fetch_at_risk_assets(root_url: &str, file: &str, debug: bool)
      -> ErrStr<AtRisk> {
   debug!("fetch_at_risk_assets", debug);
   let path = format!("{}/{file}", data_dir(root_url));
   let lines = lines_from_file(&path)?;
   let assets = tail(&lines);
   let at_risks = AtRisk::from(tail(&lines));
   log!("There {}", is_are(assets.len(), "at risk asset"));
   spew!("", &[at_risks.clone()]);
   Ok(at_risks)
}

// ----- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod functional_tests {
   use super::*;
   use book::create_testing;
   use crate::fetchers::test_helpers::test_functions::marshall;
   use paste::paste;

   create_testing!("fetchers::at_risk");

   run!("fetch_at_risk_assets", {
      let (root_url, _aliases) = marshall()?;
      fetch_at_risk_assets(&root_url, "at-risk.lsv", true)?
   });
}
