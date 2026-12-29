use book::{
   debug,
   csv_utils::list_csv,
   err_utils::ErrStr,
   list_utils::tail,
   rest_utils::read_rest,
   string_utils::{ is_are, lines }
};
use crate::{ paths::data_dir, collections::at_risk::AtRisk };

pub async fn fetch_at_risk_assets(root_url: &str, file: &str, debug: bool)
      -> ErrStr<AtRisk> {
   debug!("fetch_at_risk_assets", debug);
   let path = format!("{}/{file}", data_dir(root_url));
   let file = read_rest(&path).await?;
   let lines = lines(&file);
   let assets = tail(&lines);
   log!("There {}", is_are(assets.len(), "at risk asset"));
   let at_risks = AtRisk::from(assets);
   spew!("", &[at_risks.clone()]);
   Ok(at_risks)
}

// ----- TESTS -------------------------------------------------------

#[cfg(test)]
#[cfg(not(tarpaulin_include))]
mod functional_tests {
   use super::*;
   use book::{ create_testing, utils::now };
   use crate::fetchers::test_helpers::test_functions::marshall;
   use paste::paste;

   create_testing!("fetchers::at_risk");

   run!("fetch_at_risk_assets", {
      let (root_url, _aliases) = marshall()?;
      now(fetch_at_risk_assets(&root_url, "at-risk.lsv", true))?
   });
}
